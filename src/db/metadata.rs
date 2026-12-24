//! Custom metadata queries. Field definitions belong to the user who creates them; label-scoped
//! fields are only available to documents carrying that label. Document values are changed only
//! by the owner of the document, whatever that user's role.

use std::collections::HashMap;

use chrono::NaiveDate;
use serde_json::Value;
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use crate::db::sanitize::{strip_nul_vec, ToDb};
use crate::db::unique_violation::violates_unique_constraint;
use crate::db::Database;
use crate::errors::metadata::MetadataError;
use crate::models::metadata::{
    CreateMetadataField, DocumentMetadataResponse, DocumentMetadataValue,
    DocumentMetadataValueInput, MetadataField, MetadataFieldType, NormalizedValue,
    SetDocumentMetadataRequest, UpdateMetadataField, MAX_METADATA_FIELDS_PER_USER,
};

/// The partial unique index on general metadata field names.
pub const METADATA_FIELD_GENERAL_UNIQUE_INDEX: &str = "idx_metadata_fields_general_unique_name";
/// The partial unique index on metadata field names inside one label.
pub const METADATA_FIELD_LABEL_UNIQUE_INDEX: &str = "idx_metadata_fields_label_unique_name";

/// Whether a failed metadata field insert/update collided with a field name the user already
/// uses in the same scope (general fields or the same label).
pub fn is_metadata_field_name_taken(error: &sqlx::Error) -> bool {
    violates_unique_constraint(error, METADATA_FIELD_GENERAL_UNIQUE_INDEX)
        || violates_unique_constraint(error, METADATA_FIELD_LABEL_UNIQUE_INDEX)
}

/// Outcome of updating one of the user's metadata fields.
#[derive(Debug)]
pub enum MetadataFieldUpdateOutcome {
    Updated(MetadataField),
    NotFound,
    OptionsNotAllowed,
    OptionInUse,
}

fn internal<E: std::fmt::Display>(context: &str, error: E) -> MetadataError {
    tracing::error!("{}: {}", context, error);
    MetadataError::Internal
}

macro_rules! field_column {
    ($row:expr, $name:literal) => {
        $row.try_get($name)
            .map_err(|e| internal(concat!("mapping metadata field ", $name), e))?
    };
}

fn map_metadata_field(row: &PgRow) -> Result<MetadataField, MetadataError> {
    let field_type_text: String = field_column!(row, "field_type");
    let field_type = MetadataFieldType::parse(&field_type_text).ok_or_else(|| {
        internal(
            "decoding metadata field type",
            format!("unknown field type '{field_type_text}'"),
        )
    })?;
    let raw_options: Option<Value> = field_column!(row, "options");
    let options = raw_options
        .map(|value| {
            serde_json::from_value::<Vec<String>>(value)
                .map_err(|e| internal("decoding metadata field options", e))
        })
        .transpose()?;

    Ok(MetadataField {
        id: field_column!(row, "id"),
        user_id: field_column!(row, "user_id"),
        label_id: field_column!(row, "label_id"),
        name: field_column!(row, "name"),
        description: field_column!(row, "description"),
        field_type,
        options,
        created_at: field_column!(row, "created_at"),
        updated_at: field_column!(row, "updated_at"),
    })
}

impl Database {
    /// The user's metadata fields: general fields first, then label-specific fields, by name.
    pub async fn list_metadata_fields(
        &self,
        user_id: Uuid,
    ) -> Result<Vec<MetadataField>, MetadataError> {
        let rows = sqlx::query(
            "SELECT id, user_id, label_id, name, description, field_type, options, \
                    created_at, updated_at \
             FROM metadata_fields \
             WHERE user_id = $1 \
             ORDER BY (label_id IS NOT NULL), name, id",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| internal("listing metadata fields", e))?;

        rows.iter().map(map_metadata_field).collect()
    }

    /// One of the user's metadata fields.
    pub async fn get_metadata_field_for_user(
        &self,
        field_id: Uuid,
        user_id: Uuid,
    ) -> Result<Option<MetadataField>, MetadataError> {
        let row = sqlx::query(
            "SELECT id, user_id, label_id, name, description, field_type, options, \
                    created_at, updated_at \
             FROM metadata_fields WHERE id = $1 AND user_id = $2",
        )
        .bind(field_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| internal("fetching metadata field", e))?;

        row.as_ref().map(map_metadata_field).transpose()
    }

    /// Inserts a metadata field for the user. Call [`CreateMetadataField::validate`] first.
    /// Returns `None` when the requested label is not the user's (or does not exist).
    /// The user row is locked while checking the limit and inserting, so concurrent creates
    /// cannot exceed [`MAX_METADATA_FIELDS_PER_USER`].
    pub async fn create_metadata_field(
        &self,
        user_id: Uuid,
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
        let result = sqlx::query(
            r#"
            WITH owned_label AS (
                SELECT id FROM labels
                WHERE id = $2 AND user_id = $1
                FOR KEY SHARE
            )
            INSERT INTO metadata_fields
                (user_id, label_id, name, description, field_type, options)
            SELECT $1, $2, $3, $4, $5, $6
            WHERE $2::uuid IS NULL OR EXISTS (SELECT 1 FROM owned_label)
            RETURNING id, user_id, label_id, name, description, field_type, options,
                      created_at, updated_at
            "#,
        )
        .bind(user_id)
        .bind(field.label_id)
        .bind(field.name.for_db())
        .bind(field.description.for_db())
        .bind(field.field_type.as_str().for_db())
        .bind(options_json.for_db())
        .fetch_optional(&mut *tx)
        .await;

        let field = match result {
            Ok(Some(row)) => map_metadata_field(&row).map(Some)?,
            Ok(None) => None,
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

    /// Updates name, description and (for `select` fields) options of one of the user's fields.
    /// The field type and scope are immutable; removing an option still in use is refused.
    pub async fn update_metadata_field(
        &self,
        field_id: Uuid,
        user_id: Uuid,
        changes: &UpdateMetadataField,
    ) -> Result<MetadataFieldUpdateOutcome, MetadataError> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| internal("starting metadata field update", e))?;

        let row = sqlx::query(
            "SELECT id, user_id, label_id, name, description, field_type, options, \
                    created_at, updated_at \
             FROM metadata_fields WHERE id = $1 AND user_id = $2 FOR UPDATE",
        )
        .bind(field_id)
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| internal("locking metadata field", e))?;

        let Some(row) = row else {
            return Ok(MetadataFieldUpdateOutcome::NotFound);
        };
        let current = map_metadata_field(&row)?;

        if let Some(options) = changes.options.as_ref() {
            if current.field_type != MetadataFieldType::Select {
                return Ok(MetadataFieldUpdateOutcome::OptionsNotAllowed);
            }
            let used_outside: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM document_metadata \
                 WHERE field_id = $1 AND NOT (value_text = ANY($2))",
            )
            .bind(field_id)
            .bind(strip_nul_vec(options))
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| internal("checking options in use", e))?;
            if used_outside > 0 {
                return Ok(MetadataFieldUpdateOutcome::OptionInUse);
            }
        }

        let options_json = changes
            .options
            .as_ref()
            .map(|options| serde_json::json!(options));
        let result = sqlx::query(
            "UPDATE metadata_fields \
             SET name = COALESCE($3, name), \
                 description = COALESCE($4, description), \
                 options = COALESCE($5, options), \
                 updated_at = NOW() \
             WHERE id = $1 AND user_id = $2 \
             RETURNING id, user_id, label_id, name, description, field_type, options, \
                       created_at, updated_at",
        )
        .bind(field_id)
        .bind(user_id)
        .bind(changes.name.for_db())
        .bind(changes.description.for_db())
        .bind(options_json.for_db())
        .fetch_one(&mut *tx)
        .await;

        let row = match result {
            Ok(row) => row,
            Err(e) if is_metadata_field_name_taken(&e) => {
                return Err(MetadataError::duplicate_field_name(
                    changes.name.clone().unwrap_or_default(),
                ));
            }
            Err(e) => return Err(internal("updating metadata field", e)),
        };
        let updated = map_metadata_field(&row)?;
        tx.commit()
            .await
            .map_err(|e| internal("committing metadata field update", e))?;
        Ok(MetadataFieldUpdateOutcome::Updated(updated))
    }

    /// Deletes one of the user's metadata fields; its document values go with it by cascade.
    pub async fn delete_metadata_field_for_user(
        &self,
        field_id: Uuid,
        user_id: Uuid,
    ) -> Result<bool, MetadataError> {
        let result = sqlx::query("DELETE FROM metadata_fields WHERE id = $1 AND user_id = $2")
            .bind(field_id)
            .bind(user_id)
            .execute(&self.pool)
            .await
            .map_err(|e| internal("deleting metadata field", e))?;
        Ok(result.rows_affected() > 0)
    }

    /// The metadata of one document: applicable fields and values, owned by the document's user.
    /// The caller checks that the viewer may see the document.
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

    /// Replaces one of the user's document's metadata values, all or nothing.
    ///
    /// The document row is locked `FOR UPDATE`, the requested fields `FOR SHARE` and the document's
    /// labels are read in the same transaction, so concurrent replacements serialize and no
    /// definition can be deleted before the commit. Applicable values not listed are removed. Values
    /// of fields whose label the document no longer carries are kept: the caller cannot see them, and
    /// they come back with the label.
    pub async fn replace_document_metadata_for_user(
        &self,
        document_id: Uuid,
        user_id: Uuid,
        request: &SetDocumentMetadataRequest,
    ) -> Result<DocumentMetadataResponse, MetadataError> {
        request.validate_shape()?;

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| internal("starting document metadata update", e))?;

        let owned_document =
            sqlx::query("SELECT id FROM documents WHERE id = $1 AND user_id = $2 FOR UPDATE")
                .bind(document_id)
                .bind(user_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|e| internal("locking document for metadata", e))?;
        if owned_document.is_none() {
            return Err(MetadataError::DocumentNotFound);
        }

        let active: Vec<&DocumentMetadataValueInput> = request
            .values
            .iter()
            .filter(|input| !input.value.is_null())
            .collect();
        let field_ids: Vec<Uuid> = active.iter().map(|input| input.field_id).collect();

        let fields: HashMap<Uuid, MetadataField> = if field_ids.is_empty() {
            HashMap::new()
        } else {
            let rows = sqlx::query(
                "SELECT id, user_id, label_id, name, description, field_type, options, \
                        created_at, updated_at \
                 FROM metadata_fields \
                 WHERE id = ANY($1) AND user_id = $2 ORDER BY id FOR SHARE",
            )
            .bind(&field_ids)
            .bind(user_id)
            .fetch_all(&mut *tx)
            .await
            .map_err(|e| internal("loading metadata fields for document", e))?;
            let mut map = HashMap::with_capacity(rows.len());
            for row in &rows {
                let field = map_metadata_field(row)?;
                map.insert(field.id, field);
            }
            map
        };
        if fields.len() != field_ids.len() {
            return Err(MetadataError::FieldNotFound);
        }

        let document_label_ids: Vec<Uuid> =
            sqlx::query_scalar("SELECT label_id FROM document_labels WHERE document_id = $1")
                .bind(document_id)
                .fetch_all(&mut *tx)
                .await
                .map_err(|e| internal("loading document labels for metadata", e))?;

        let mut normalized: Vec<(Uuid, NormalizedValue)> = Vec::with_capacity(active.len());
        for input in active {
            let field = fields
                .get(&input.field_id)
                .ok_or(MetadataError::FieldNotFound)?;
            if let Some(label_id) = field.label_id {
                if !document_label_ids.contains(&label_id) {
                    return Err(MetadataError::FieldNotApplicable {
                        field_id: input.field_id,
                    });
                }
            }
            let value = field.field_type.validate_value(
                field.id,
                field.options.as_deref(),
                &input.value,
            )?;
            normalized.push((field.id, value));
        }

        sqlx::query(
            "DELETE FROM document_metadata dm USING metadata_fields mf \
             WHERE dm.document_id = $1 AND mf.id = dm.field_id \
               AND (mf.label_id IS NULL OR mf.label_id = ANY($2))",
        )
        .bind(document_id)
        .bind(&document_label_ids)
        .execute(&mut *tx)
        .await
        .map_err(|e| internal("clearing document metadata", e))?;

        for (field_id, value) in normalized {
            let result = match value {
                NormalizedValue::Text(text) => {
                    sqlx::query(
                        "INSERT INTO document_metadata (document_id, field_id, value_text) \
                         VALUES ($1, $2, $3)",
                    )
                    .bind(document_id)
                    .bind(field_id)
                    .bind(text.for_db())
                    .execute(&mut *tx)
                    .await
                }
                NormalizedValue::Number(number) => {
                    sqlx::query(
                        "INSERT INTO document_metadata (document_id, field_id, value_number) \
                         VALUES ($1, $2, CAST($3::text AS NUMERIC))",
                    )
                    .bind(document_id)
                    .bind(field_id)
                    .bind(number.for_db())
                    .execute(&mut *tx)
                    .await
                }
                NormalizedValue::Date(date) => {
                    sqlx::query(
                        "INSERT INTO document_metadata (document_id, field_id, value_date) \
                         VALUES ($1, $2, $3)",
                    )
                    .bind(document_id)
                    .bind(field_id)
                    .bind(date)
                    .execute(&mut *tx)
                    .await
                }
                NormalizedValue::Boolean(boolean) => {
                    sqlx::query(
                        "INSERT INTO document_metadata (document_id, field_id, value_boolean) \
                         VALUES ($1, $2, $3)",
                    )
                    .bind(document_id)
                    .bind(field_id)
                    .bind(boolean)
                    .execute(&mut *tx)
                    .await
                }
            };
            result.map_err(|e| internal("saving document metadata value", e))?;
        }

        let response = read_document_metadata(&mut tx, user_id, document_id).await?;
        tx.commit()
            .await
            .map_err(|e| internal("committing document metadata update", e))?;
        Ok(response)
    }
}

async fn fetch_applicable_fields(
    conn: &mut PgConnection,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<Vec<MetadataField>, MetadataError> {
    let rows = sqlx::query(
        r#"
        SELECT id, user_id, label_id, name, description, field_type, options,
               created_at, updated_at
        FROM metadata_fields
        WHERE user_id = $1
          AND (
              label_id IS NULL
              OR label_id IN (
                  SELECT dl.label_id
                  FROM document_labels dl
                  JOIN labels l ON l.id = dl.label_id AND l.user_id = $1
                  WHERE dl.document_id = $2
              )
          )
        ORDER BY (label_id IS NOT NULL), name, id
        "#,
    )
    .bind(user_id)
    .bind(document_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|e| internal("fetching applicable metadata fields", e))?;
    rows.iter().map(map_metadata_field).collect()
}

async fn fetch_document_values(
    conn: &mut PgConnection,
    user_id: Uuid,
    document_id: Uuid,
) -> Result<Vec<DocumentMetadataValue>, MetadataError> {
    let rows = sqlx::query(
        r#"
        SELECT
            dm.field_id,
            mf.field_type,
            dm.value_text,
            dm.value_number::text AS value_number_text,
            dm.value_date,
            dm.value_boolean
        FROM document_metadata dm
        JOIN metadata_fields mf ON mf.id = dm.field_id
        WHERE dm.document_id = $1
          AND mf.user_id = $2
          AND (
              mf.label_id IS NULL
              OR EXISTS (
                  SELECT 1
                  FROM document_labels dl
                  JOIN labels l ON l.id = dl.label_id AND l.user_id = $2
                  WHERE dl.document_id = dm.document_id AND dl.label_id = mf.label_id
              )
          )
        ORDER BY mf.name, mf.id
        "#,
    )
    .bind(document_id)
    .bind(user_id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|e| internal("fetching document metadata values", e))?;

    let mut values = Vec::with_capacity(rows.len());
    for row in &rows {
        let field_id: Uuid = row
            .try_get("field_id")
            .map_err(|e| internal("mapping metadata value field id", e))?;
        let field_type_text: String = row
            .try_get("field_type")
            .map_err(|e| internal("mapping metadata value field type", e))?;
        let field_type = MetadataFieldType::parse(&field_type_text).ok_or_else(|| {
            internal(
                "decoding metadata value field type",
                format!("unknown field type '{field_type_text}'"),
            )
        })?;
        let value = match field_type {
            MetadataFieldType::Text | MetadataFieldType::Select => {
                let text: Option<String> = row
                    .try_get("value_text")
                    .map_err(|e| internal("mapping text metadata value", e))?;
                Value::String(text.ok_or_else(|| {
                    internal("mapping text metadata value", "empty value_text column")
                })?)
            }
            MetadataFieldType::Number => {
                let text: Option<String> = row
                    .try_get("value_number_text")
                    .map_err(|e| internal("mapping number metadata value", e))?;
                let text = text.ok_or_else(|| {
                    internal("mapping number metadata value", "empty value_number column")
                })?;
                serde_json::from_str::<Value>(&text)
                    .map_err(|e| internal("decoding number metadata value", e))?
            }
            MetadataFieldType::Date => {
                let date: Option<NaiveDate> = row
                    .try_get("value_date")
                    .map_err(|e| internal("mapping date metadata value", e))?;
                let date = date.ok_or_else(|| {
                    internal("mapping date metadata value", "empty value_date column")
                })?;
                serde_json::to_value(date)
                    .map_err(|e| internal("encoding date metadata value", e))?
            }
            MetadataFieldType::Boolean => {
                let boolean: Option<bool> = row
                    .try_get("value_boolean")
                    .map_err(|e| internal("mapping boolean metadata value", e))?;
                Value::Bool(boolean.ok_or_else(|| {
                    internal(
                        "mapping boolean metadata value",
                        "empty value_boolean column",
                    )
                })?)
            }
        };
        values.push(DocumentMetadataValue { field_id, value });
    }
    Ok(values)
}

async fn read_document_metadata(
    conn: &mut PgConnection,
    owner_id: Uuid,
    document_id: Uuid,
) -> Result<DocumentMetadataResponse, MetadataError> {
    let exists =
        sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT 1 FROM documents WHERE id = $1)")
            .bind(document_id)
            .fetch_one(&mut *conn)
            .await
            .map_err(|e| internal("fetching document for metadata", e))?;
    if !exists {
        return Err(MetadataError::DocumentNotFound);
    }

    let fields = fetch_applicable_fields(conn, owner_id, document_id).await?;
    let values = fetch_document_values(conn, owner_id, document_id).await?;

    Ok(DocumentMetadataResponse {
        document_id,
        fields,
        values,
    })
}
