//! Custom metadata queries. Field definitions belong to the user who creates them; label-scoped
//! fields are only available to documents carrying that label. Fields scoped to a shared label are
//! managed by administrators and apply to every document carrying that label, whatever its owner.
//! Document values are changed only by the owner of the document, whatever that user's role.

use std::collections::{HashMap, HashSet};

use sqlx::PgConnection;
use uuid::Uuid;

use crate::db::sanitize::{strip_nul_vec, ToDb};
use crate::db::unique_violation::violates_unique_constraint;
use crate::db::Database;
use crate::errors::metadata::MetadataError;
use crate::models::metadata::{
    validate_value_changes, CreateMetadataField, DocumentMetadataResponse, DocumentMetadataValue,
    DocumentMetadataValueInput, MetadataField, MetadataFieldType, NormalizedValue,
    UpdateMetadataField, MAX_METADATA_FIELDS_PER_USER,
};
use crate::models::UserRole;
use crate::utils::bounds::MAX_BULK_IDS;

/// The partial unique index on general metadata field names.
pub const METADATA_FIELD_GENERAL_UNIQUE_INDEX: &str = "idx_metadata_fields_general_unique_name";
/// The partial unique index on metadata field names inside one label.
pub const METADATA_FIELD_LABEL_UNIQUE_INDEX: &str = "idx_metadata_fields_label_unique_name";
/// The partial unique index on metadata field names inside one shared label.
pub const METADATA_FIELD_SHARED_LABEL_UNIQUE_INDEX: &str =
    "idx_metadata_fields_shared_label_unique_name";

/// Whether a failed metadata field insert/update collided with a field name the user already
/// uses in the same scope (general fields or the same label).
pub fn is_metadata_field_name_taken(error: &sqlx::Error) -> bool {
    violates_unique_constraint(error, METADATA_FIELD_GENERAL_UNIQUE_INDEX)
        || violates_unique_constraint(error, METADATA_FIELD_LABEL_UNIQUE_INDEX)
        || violates_unique_constraint(error, METADATA_FIELD_SHARED_LABEL_UNIQUE_INDEX)
}

fn internal<E: std::fmt::Display>(context: &str, error: E) -> MetadataError {
    tracing::error!("{}: {}", context, error);
    MetadataError::Internal
}

/// The columns of a [`MetadataField`]. A macro so queries can `concat!` it into a static string.
macro_rules! metadata_field_columns {
    () => {
        "id, user_id, label_id, name, description, field_type, options, created_at, updated_at"
    };
}

/// Whether the metadata field `mf` applies to the document with the given id expression: a general
/// field always does, a label's field while the document carries the label.
macro_rules! field_applies_to {
    ($document_id:literal) => {
        concat!(
            "(mf.label_id IS NULL OR EXISTS (SELECT 1 FROM document_labels dl \
              WHERE dl.document_id = ",
            $document_id,
            " AND dl.label_id = mf.label_id))"
        )
    };
}

impl Database {
    /// The user's metadata fields: general fields first, then label-specific fields, by name.
    /// Fields scoped to a shared label the user may see are included too, since they apply to
    /// every document carrying that label, whoever defined them.
    pub async fn list_metadata_fields(
        &self,
        user_id: Uuid,
        role: UserRole,
    ) -> Result<Vec<MetadataField>, MetadataError> {
        sqlx::query_as(concat!(
            "SELECT ",
            metadata_field_columns!(),
            " FROM metadata_fields mf \
              WHERE mf.user_id = $1 \
                 OR EXISTS (SELECT 1 FROM labels l \
                            WHERE l.id = mf.label_id AND l.kind = 'shared' \
                              AND ($2 OR EXISTS ( \
                                  SELECT 1 FROM label_grants g \
                                  JOIN group_members m ON m.group_id = g.group_id \
                                  WHERE g.label_id = l.id AND m.user_id = $1))) \
              ORDER BY (mf.label_id IS NOT NULL), mf.name, mf.id"
        ))
        .bind(user_id)
        .bind(role == UserRole::Admin)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| internal("listing metadata fields", e))
    }

    /// One metadata field the user may manage: its own, or (for an administrator) one scoped to
    /// a shared label.
    pub async fn get_metadata_field_for_user(
        &self,
        field_id: Uuid,
        user_id: Uuid,
        role: UserRole,
    ) -> Result<Option<MetadataField>, MetadataError> {
        sqlx::query_as(concat!(
            "SELECT ",
            metadata_field_columns!(),
            " FROM metadata_fields mf \
              WHERE mf.id = $1 \
                AND (mf.user_id = $2 \
                     OR ($3 AND EXISTS (SELECT 1 FROM labels l \
                                        WHERE l.id = mf.label_id AND l.kind = 'shared')))"
        ))
        .bind(field_id)
        .bind(user_id)
        .bind(role == UserRole::Admin)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| internal("fetching metadata field", e))
    }

    /// Inserts a metadata field for the user. Call [`CreateMetadataField::validate`] first.
    /// Returns `None` when the requested label is not the user's personal label (or does not
    /// exist), or is a shared label and the user is not an administrator.
    /// The user row is locked while checking the limit and inserting, so concurrent creates
    /// cannot exceed [`MAX_METADATA_FIELDS_PER_USER`].
    pub async fn create_metadata_field(
        &self,
        user_id: Uuid,
        role: UserRole,
        field: &CreateMetadataField,
    ) -> Result<Option<MetadataField>, MetadataError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| internal("starting metadata field creation", e))?;
        // NO KEY: uploads and other inserts referencing the user need not wait for this.
        let _: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE id = $1 FOR NO KEY UPDATE")
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| internal("locking user for metadata field creation", e))?;
        let owned: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM metadata_fields WHERE user_id = $1")
                .bind(user_id)
                .fetch_one(&mut *tx)
                .await
                .map_err(|e| internal("counting metadata fields", e))?;
        if owned >= MAX_METADATA_FIELDS_PER_USER {
            return Err(MetadataError::MaxMetadataFieldsReached {
                max: MAX_METADATA_FIELDS_PER_USER,
            });
        }

        let options_json = field
            .options
            .as_ref()
            .map(|options| serde_json::json!(options));
        let result = sqlx::query_as::<_, MetadataField>(concat!(
            r#"
            WITH scoped_label AS (
                SELECT id, kind FROM labels
                WHERE id = $2
                  AND (user_id = $1 OR (kind = 'shared' AND $7))
                FOR KEY SHARE
            ),
            target AS (
                SELECT $1::uuid AS owner, NULL::uuid AS creator
                WHERE $2::uuid IS NULL
                UNION ALL
                SELECT CASE WHEN kind = 'shared' THEN NULL ELSE $1::uuid END,
                       CASE WHEN kind = 'shared' THEN $1::uuid ELSE NULL END
                FROM scoped_label
            )
            INSERT INTO metadata_fields
                (user_id, created_by, label_id, name, description, field_type, options)
            SELECT owner, creator, $2, $3, $4, $5, $6 FROM target
            RETURNING "#,
            metadata_field_columns!()
        ))
        .bind(user_id)
        .bind(field.label_id)
        .bind(field.name.for_db())
        .bind(field.description.for_db())
        .bind(field.field_type.as_str().for_db())
        .bind(options_json.for_db())
        .bind(role == UserRole::Admin)
        .fetch_optional(&mut *tx)
        .await;

        let field = match result {
            Ok(field) => field,
            Err(e) if is_metadata_field_name_taken(&e) => {
                return Err(MetadataError::duplicate_field_name(field.name.clone()));
            }
            Err(e) => return Err(internal("creating metadata field", e)),
        };
        tx.commit()
            .await
            .map_err(|e| internal("committing metadata field creation", e))?;
        Ok(field)
    }

    /// Updates name, description and (for `select` fields) options of one of the user's fields,
    /// or of a shared-label field when the user is an administrator.
    /// Call [`UpdateMetadataField::validate`] first. The field type and scope are immutable;
    /// removing an option still in use is refused.
    pub async fn update_metadata_field(
        &self,
        field_id: Uuid,
        user_id: Uuid,
        role: UserRole,
        changes: &UpdateMetadataField,
    ) -> Result<MetadataField, MetadataError> {
        let is_admin = role == UserRole::Admin;
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| internal("starting metadata field update", e))?;

        let current: MetadataField = sqlx::query_as(concat!(
            "SELECT ",
            metadata_field_columns!(),
            " FROM metadata_fields mf \
              WHERE mf.id = $1 \
                AND (mf.user_id = $2 \
                     OR ($3 AND EXISTS (SELECT 1 FROM labels l \
                                        WHERE l.id = mf.label_id AND l.kind = 'shared'))) \
              FOR UPDATE"
        ))
        .bind(field_id)
        .bind(user_id)
        .bind(is_admin)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| internal("locking metadata field", e))?
        .ok_or(MetadataError::FieldNotFound)?;

        if let Some(options) = changes.options.as_ref() {
            if current.field_type != MetadataFieldType::Select {
                return Err(MetadataError::invalid_options(
                    "only select fields can have options",
                ));
            }
            let (documents, without_label): (i64, i64) = sqlx::query_as(concat!(
                "SELECT COUNT(*), COUNT(*) FILTER (WHERE NOT ",
                field_applies_to!("dm.document_id"),
                ") FROM document_metadata dm JOIN metadata_fields mf ON mf.id = dm.field_id \
                 WHERE dm.field_id = $1 AND NOT (dm.value_text = ANY($2))"
            ))
            .bind(field_id)
            .bind(strip_nul_vec(options))
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| internal("checking options in use", e))?;
            if documents > 0 {
                return Err(MetadataError::OptionInUse {
                    documents,
                    without_label,
                });
            }
        }

        let options_json = changes
            .options
            .as_ref()
            .map(|options| serde_json::json!(options));
        let result = sqlx::query_as(concat!(
            "UPDATE metadata_fields AS mf \
             SET name = COALESCE($4, name), \
                 description = COALESCE($5, description), \
                 options = COALESCE($6, options), \
                 updated_at = NOW() \
             WHERE mf.id = $1 \
               AND (mf.user_id = $2 \
                    OR ($3 AND EXISTS (SELECT 1 FROM labels l \
                                       WHERE l.id = mf.label_id AND l.kind = 'shared'))) \
             RETURNING ",
            metadata_field_columns!()
        ))
        .bind(field_id)
        .bind(user_id)
        .bind(is_admin)
        .bind(changes.name.for_db())
        .bind(changes.description.for_db())
        .bind(options_json.for_db())
        .fetch_one(&mut *tx)
        .await;

        let updated = match result {
            Ok(field) => field,
            Err(e) if is_metadata_field_name_taken(&e) => {
                return Err(MetadataError::duplicate_field_name(
                    changes.name.clone().unwrap_or_default(),
                ));
            }
            Err(e) => return Err(internal("updating metadata field", e)),
        };
        tx.commit()
            .await
            .map_err(|e| internal("committing metadata field update", e))?;
        Ok(updated)
    }

    /// Deletes one of the user's metadata fields, or a shared-label field when the user is an
    /// administrator; its document values go with it by cascade.
    pub async fn delete_metadata_field_for_user(
        &self,
        field_id: Uuid,
        user_id: Uuid,
        role: UserRole,
    ) -> Result<bool, MetadataError> {
        let is_admin = role == UserRole::Admin;
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| internal("starting metadata field deletion", e))?;
        lock_documents_using(&mut tx, user_id, role, field_id)
            .await
            .map_err(|e| internal("locking documents for metadata field deletion", e))?;
        let result = sqlx::query(
            "DELETE FROM metadata_fields AS mf \
             WHERE mf.id = $1 \
               AND (mf.user_id = $2 \
                    OR ($3 AND EXISTS (SELECT 1 FROM labels l \
                                       WHERE l.id = mf.label_id AND l.kind = 'shared')))",
        )
        .bind(field_id)
        .bind(user_id)
        .bind(is_admin)
        .execute(&mut *tx)
        .await
        .map_err(|e| internal("deleting metadata field", e))?;
        tx.commit()
            .await
            .map_err(|e| internal("committing metadata field deletion", e))?;
        Ok(result.rows_affected() > 0)
    }

    /// The metadata of one document: its owner's fields that apply plus any shared-label fields
    /// of labels it carries. The caller checks that the document exists and the viewer may see it.
    pub async fn get_document_metadata_for_owner(
        &self,
        owner_id: Uuid,
        document_id: Uuid,
    ) -> Result<DocumentMetadataResponse, MetadataError> {
        let mut conn = self
            .pool
            .acquire()
            .await
            .map_err(|e| internal("acquiring metadata connection", e))?;
        read_document_metadata(&mut conn, owner_id, document_id).await
    }

    /// Changes values of one of the user's documents, or of a shared document the user
    /// contributes to (see [`change_values`]), and returns its metadata afterwards.
    pub async fn update_document_metadata_for_user(
        &self,
        document_id: Uuid,
        user_id: Uuid,
        role: UserRole,
        values: &[DocumentMetadataValueInput],
    ) -> Result<DocumentMetadataResponse, MetadataError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| internal("starting document metadata update", e))?;
        let documents = change_values(&mut tx, &[document_id], user_id, role, values).await?;
        let owner_id = documents
            .first()
            .map(|(_, owner_id)| *owner_id)
            .ok_or(MetadataError::DocumentNotFound)?;
        // Read before the commit: a failure must not report a saved change as failed.
        let metadata = read_document_metadata(&mut tx, owner_id, document_id).await?;
        tx.commit()
            .await
            .map_err(|e| internal("committing document metadata update", e))?;
        Ok(metadata)
    }

    /// Makes the same changes on several documents the user owns or contributes to (see
    /// [`change_values`]). Returns how many documents the values were applied to.
    pub async fn bulk_update_document_metadata_for_user(
        &self,
        document_ids: &[Uuid],
        user_id: Uuid,
        role: UserRole,
        values: &[DocumentMetadataValueInput],
    ) -> Result<usize, MetadataError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| internal("starting bulk metadata update", e))?;
        let documents = change_values(&mut tx, document_ids, user_id, role, values).await?;
        tx.commit()
            .await
            .map_err(|e| internal("committing bulk metadata update", e))?;
        // An empty change list validates the documents but updates none of them.
        Ok(if values.is_empty() {
            0
        } else {
            documents.len()
        })
    }
}

/// The fields of the document's owner that apply to it, plus those of its shared labels, and
/// their values in the same order.
async fn read_document_metadata(
    conn: &mut PgConnection,
    owner_id: Uuid,
    document_id: Uuid,
) -> Result<DocumentMetadataResponse, MetadataError> {
    let fields: Vec<MetadataField> = sqlx::query_as(concat!(
        "SELECT ",
        metadata_field_columns!(),
        " FROM metadata_fields mf \
          WHERE (mf.user_id = $1 \
                 OR EXISTS (SELECT 1 FROM labels l \
                            WHERE l.id = mf.label_id AND l.kind = 'shared')) \
            AND ",
        field_applies_to!("$2"),
        " ORDER BY (mf.label_id IS NOT NULL), mf.name, mf.id"
    ))
    .bind(owner_id)
    .bind(document_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|e| internal("fetching applicable metadata fields", e))?;
    let field_ids: Vec<Uuid> = fields.iter().map(|field| field.id).collect();

    // Exactly one value column is set, and to_jsonb of a null is null.
    let values: Vec<DocumentMetadataValue> = sqlx::query_as(
        "SELECT field_id, \
                COALESCE(to_jsonb(value_text), to_jsonb(value_number), \
                         to_jsonb(value_date), to_jsonb(value_boolean)) AS value \
         FROM document_metadata \
         WHERE document_id = $1 AND field_id = ANY($2) \
         ORDER BY array_position($2, field_id)",
    )
    .bind(document_id)
    .bind(&field_ids)
    .fetch_all(&mut *conn)
    .await
    .map_err(|e| internal("fetching document metadata values", e))?;

    Ok(DocumentMetadataResponse {
        document_id,
        fields,
        values,
    })
}

/// Sets the listed fields on every listed document the user owns or contributes to through a
/// shared label; the caller's transaction makes it all or nothing. A null value clears its field,
/// applicable or not; fields not listed keep their values. Repeated document ids count once.
/// Returns the locked documents with their owners, in id order.
///
/// Fields may belong to the document's owner or to a shared label; other field ids are refused.
/// Locks the documents, then the labels of the listed fields, then the fields, each in id order.
/// The labels come first because deleting a label locks it and then its fields in any order, which
/// would deadlock with a session already holding one of those fields.
async fn change_values(
    conn: &mut PgConnection,
    document_ids: &[Uuid],
    user_id: Uuid,
    role: UserRole,
    values: &[DocumentMetadataValueInput],
) -> Result<Vec<(Uuid, Uuid)>, MetadataError> {
    validate_value_changes(values)?;
    if document_ids.len() > MAX_BULK_IDS {
        return Err(MetadataError::TooManyDocuments { max: MAX_BULK_IDS });
    }
    if document_ids.is_empty() {
        return Ok(Vec::new());
    }

    let requested = document_ids.iter().collect::<HashSet<_>>().len();
    // SQL interpolates no user data; values are binds. Administrators contribute to every shared
    // label, so they may edit metadata of any document carrying a shared label.
    let documents: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT d.id, d.user_id FROM documents d \
         WHERE d.id = ANY($1) \
           AND (d.user_id = $2 \
                OR EXISTS (SELECT 1 FROM document_labels dl \
                           JOIN labels l ON l.id = dl.label_id AND l.kind = 'shared' \
                           JOIN label_grants g ON g.label_id = l.id AND g.role = 'contributor' \
                           JOIN group_members m ON m.group_id = g.group_id AND m.user_id = $2 \
                           WHERE dl.document_id = d.id) \
                OR ($3 AND EXISTS (SELECT 1 FROM document_labels dl \
                                   JOIN labels l ON l.id = dl.label_id AND l.kind = 'shared' \
                                   WHERE dl.document_id = d.id))) \
         ORDER BY d.id FOR UPDATE",
    )
    .bind(document_ids)
    .bind(user_id)
    .bind(role == UserRole::Admin)
    .fetch_all(&mut *conn)
    .await
    .map_err(|e| internal("locking documents for metadata", e))?;
    if documents.len() != requested {
        return Err(MetadataError::DocumentNotFound);
    }
    if values.is_empty() {
        return Ok(documents);
    }

    let field_ids: Vec<Uuid> = values.iter().map(|input| input.field_id).collect();
    let fields = lock_fields(conn, &field_ids).await?;
    let label_ids: Vec<Uuid> = fields.values().filter_map(|field| field.label_id).collect();
    let shared_labels: HashSet<Uuid> = if label_ids.is_empty() {
        HashSet::new()
    } else {
        sqlx::query_scalar("SELECT id FROM labels WHERE id = ANY($1) AND kind = 'shared'")
            .bind(&label_ids)
            .fetch_all(&mut *conn)
            .await
            .map_err(|e| internal("checking shared metadata labels", e))?
            .into_iter()
            .collect()
    };

    let mut cleared: Vec<Uuid> = Vec::new();
    let mut changed: Vec<(Uuid, NormalizedValue)> = Vec::new();
    for input in values {
        let field = fields
            .get(&input.field_id)
            .ok_or(MetadataError::FieldNotFound)?;
        let allowed = documents.iter().all(|(_, owner_id)| {
            field.user_id == Some(*owner_id)
                || field
                    .label_id
                    .is_some_and(|label_id| shared_labels.contains(&label_id))
        });
        if !allowed {
            return Err(MetadataError::FieldNotFound);
        }
        if input.value.is_null() {
            cleared.push(field.id);
        } else {
            let value = field.field_type.validate_value(
                field.id,
                field.options.as_deref(),
                &input.value,
            )?;
            changed.push((field.id, value));
        }
    }

    let changed_ids: Vec<Uuid> = changed.iter().map(|(field_id, _)| *field_id).collect();
    let target_ids: Vec<Uuid> = documents.iter().map(|(id, _)| *id).collect();
    check_fields_apply(conn, &target_ids, &changed_ids).await?;

    sqlx::query("DELETE FROM document_metadata WHERE document_id = ANY($1) AND field_id = ANY($2)")
        .bind(&target_ids)
        .bind(&cleared)
        .execute(&mut *conn)
        .await
        .map_err(|e| internal("clearing document metadata", e))?;

    for (field_id, value) in &changed {
        save_value(conn, &target_ids, *field_id, value).await?;
    }
    Ok(documents)
}

/// Locks, in id order, the user's documents whose rows go when a label or metadata field with this
/// id is deleted: those carrying the label or holding a value of the field or of the label's
/// fields. Call it before that deletion. Deleting the documents cascades to the same rows in
/// another order, so without a common first lock the two could deadlock.
///
/// `KEY SHARE` conflicts with deleting a document and with the `FOR UPDATE` of label and metadata
/// edits, but not with reads, other updates or foreign-key checks.
pub(crate) async fn lock_documents_using(
    conn: &mut PgConnection,
    user_id: Uuid,
    role: UserRole,
    label_or_field_id: Uuid,
) -> sqlx::Result<()> {
    sqlx::query(
        "SELECT id FROM documents \
         WHERE ($3 OR user_id = $1) AND id IN ( \
             SELECT document_id FROM document_labels WHERE label_id = $2 \
             UNION ALL \
             SELECT dm.document_id FROM document_metadata dm \
             JOIN metadata_fields mf ON mf.id = dm.field_id \
             WHERE mf.id = $2 OR mf.label_id = $2) \
         ORDER BY id FOR KEY SHARE",
    )
    .bind(user_id)
    .bind(label_or_field_id)
    .bind(role == UserRole::Admin)
    .execute(conn)
    .await?;
    Ok(())
}

/// Locks the labels of the given fields, then the fields themselves, and returns those by id.
/// Ownership is checked by [`change_values`] once the documents are known. See [`change_values`]
/// for the order.
async fn lock_fields(
    conn: &mut PgConnection,
    field_ids: &[Uuid],
) -> Result<HashMap<Uuid, MetadataField>, MetadataError> {
    sqlx::query(
        "SELECT id FROM labels \
         WHERE id IN (SELECT label_id FROM metadata_fields WHERE id = ANY($1)) \
         ORDER BY id FOR KEY SHARE",
    )
    .bind(field_ids)
    .execute(&mut *conn)
    .await
    .map_err(|e| internal("locking labels for metadata", e))?;

    let fields: Vec<MetadataField> = sqlx::query_as(concat!(
        "SELECT ",
        metadata_field_columns!(),
        " FROM metadata_fields mf WHERE mf.id = ANY($1) ORDER BY mf.id FOR SHARE"
    ))
    .bind(field_ids)
    .fetch_all(&mut *conn)
    .await
    .map_err(|e| internal("locking metadata fields", e))?;
    Ok(fields.into_iter().map(|field| (field.id, field)).collect())
}

/// Refuses fields that do not apply to every one of the documents.
async fn check_fields_apply(
    conn: &mut PgConnection,
    document_ids: &[Uuid],
    field_ids: &[Uuid],
) -> Result<(), MetadataError> {
    let not_applicable: Option<(Uuid, String, i64)> = sqlx::query_as(concat!(
        "SELECT mf.id, mf.name, COUNT(*) \
         FROM metadata_fields mf CROSS JOIN unnest($1) AS document(id) \
         WHERE mf.id = ANY($2) AND NOT ",
        field_applies_to!("document.id"),
        " GROUP BY mf.id ORDER BY mf.name, mf.id LIMIT 1"
    ))
    .bind(document_ids)
    .bind(field_ids)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|e| internal("checking metadata field labels", e))?;
    match not_applicable {
        Some((field_id, name, documents)) => Err(MetadataError::FieldNotApplicable {
            field_id,
            name,
            documents,
        }),
        None => Ok(()),
    }
}

/// Sets one field to `value` on all the documents.
async fn save_value(
    conn: &mut PgConnection,
    document_ids: &[Uuid],
    field_id: Uuid,
    value: &NormalizedValue,
) -> Result<(), MetadataError> {
    let (mut text, mut number, mut date, mut boolean) = (None, None, None, None);
    match value {
        NormalizedValue::Text(value) => text = Some(value.for_db()),
        NormalizedValue::Number(value) => number = Some(value.for_db()),
        NormalizedValue::Date(value) => date = Some(*value),
        NormalizedValue::Boolean(value) => boolean = Some(*value),
    }
    sqlx::query(
        "INSERT INTO document_metadata \
             (document_id, field_id, value_text, value_number, value_date, value_boolean) \
         SELECT document_id, $2, $3, CAST($4::text AS NUMERIC), $5, $6 \
         FROM unnest($1) AS document_id \
         ON CONFLICT (document_id, field_id) DO UPDATE \
         SET value_text = EXCLUDED.value_text, \
             value_number = EXCLUDED.value_number, \
             value_date = EXCLUDED.value_date, \
             value_boolean = EXCLUDED.value_boolean",
    )
    .bind(document_ids)
    .bind(field_id)
    .bind(text)
    .bind(number)
    .bind(date)
    .bind(boolean)
    .execute(&mut *conn)
    .await
    .map_err(|e| internal("saving document metadata value", e))?;
    Ok(())
}
