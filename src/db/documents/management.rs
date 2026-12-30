use anyhow::Result;
use sqlx::{Postgres, QueryBuilder, Row};
use uuid::Uuid;

use super::helpers::{apply_document_visibility, map_row_to_document};
use super::metadata_filter::{push_field_label_join, FIELD_APPLIES};
use crate::db::Database;
use crate::models::label::Label;
use crate::models::{
    Document, DocumentFilters, FacetItem, MetadataFieldFacet, MetadataFieldType, UserRole,
};

impl Database {
    /// Gets labels for multiple documents in batch, as `viewer_id` may see them: all of them for
    /// the documents it owns and for an administrator, otherwise only the shared labels one of its
    /// groups has a grant on. A personal label of a document's owner is never shown to anyone
    /// else.
    pub async fn get_labels_for_documents(
        &self,
        document_ids: &[Uuid],
        viewer_id: Uuid,
        viewer_role: UserRole,
    ) -> Result<Vec<(Uuid, Vec<Label>)>> {
        if document_ids.is_empty() {
            return Ok(Vec::new());
        }

        let rows = sqlx::query(
            r#"
            SELECT dl.document_id, l.id as label_id, l.user_id, l.name, l.color, l.kind, l.created_at, l.updated_at
            FROM labels l
            JOIN document_labels dl ON l.id = dl.label_id
            JOIN documents d ON d.id = dl.document_id
            WHERE dl.document_id = ANY($1)
              AND ($3 OR d.user_id = $2 OR (l.kind = 'shared' AND EXISTS (
                    SELECT 1 FROM label_grants g
                    JOIN group_members m ON m.group_id = g.group_id
                    WHERE g.label_id = l.id AND m.user_id = $2)))
            ORDER BY dl.document_id, l.name
            "#
        )
        .bind(document_ids)
        .bind(viewer_id)
        .bind(viewer_role == UserRole::Admin)
        .fetch_all(&self.pool)
        .await?;

        let mut result = Vec::new();
        let mut current_doc_id: Option<Uuid> = None;
        let mut current_labels = Vec::new();

        for row in rows {
            let doc_id: Uuid = row.get("document_id");
            let label = Label {
                id: row.get("label_id"),
                user_id: row.get("user_id"),
                name: row.get("name"),
                description: None,
                color: row.get("color"),
                background_color: None,
                icon: None,
                created_at: row.get("created_at"),
                updated_at: row.get("updated_at"),
                kind: row
                    .get::<String, _>("kind")
                    .try_into()
                    .unwrap_or(crate::models::label::LabelKind::Personal),
                document_count: 0,
                source_count: 0,
            };

            if Some(doc_id) != current_doc_id {
                if let Some(prev_doc_id) = current_doc_id {
                    result.push((prev_doc_id, std::mem::take(&mut current_labels)));
                }
                current_doc_id = Some(doc_id);
            }

            current_labels.push(label);
        }

        if let Some(doc_id) = current_doc_id {
            result.push((doc_id, current_labels));
        }

        Ok(result)
    }

    /// Finds duplicate documents by file hash for a user. Returns one page of groups (`limit`
    /// groups after skipping `offset`) and the total number of groups.
    pub async fn get_user_duplicates(
        &self,
        user_id: Uuid,
        user_role: UserRole,
        limit: i64,
        offset: i64,
    ) -> Result<(Vec<Vec<Document>>, i64)> {
        let mut query = QueryBuilder::<Postgres>::new(
            r#"
            WITH duplicate_hashes AS (
                SELECT file_hash, COUNT(*) as count
                FROM documents 
                WHERE file_hash IS NOT NULL
            "#,
        );

        if user_role != UserRole::Admin {
            query.push(" AND user_id = ");
            query.push_bind(user_id);
        }

        query.push(
            r#"
                GROUP BY file_hash
                HAVING COUNT(*) > 1
            )
            SELECT d.*
            FROM documents d
            JOIN duplicate_hashes dh ON d.file_hash = dh.file_hash
            WHERE d.file_hash IS NOT NULL
            "#,
        );

        if user_role != UserRole::Admin {
            query.push(" AND d.user_id = ");
            query.push_bind(user_id);
        }

        query.push(" ORDER BY d.file_hash, d.created_at");

        let rows = query.build().fetch_all(&self.pool).await?;
        let documents: Vec<Document> = rows.iter().map(map_row_to_document).collect();

        // Group documents by file hash
        let mut duplicate_groups = Vec::new();
        let mut current_group = Vec::new();
        let mut current_hash: Option<String> = None;

        for document in documents {
            if document.file_hash != current_hash {
                if !current_group.is_empty() {
                    duplicate_groups.push(std::mem::take(&mut current_group));
                }
                current_hash = document.file_hash.clone();
            }
            current_group.push(document);
        }

        if !current_group.is_empty() {
            duplicate_groups.push(current_group);
        }

        // Apply pagination to groups; a negative value reads as 0.
        let total = duplicate_groups.len() as i64;
        let page = duplicate_groups
            .into_iter()
            .skip(usize::try_from(offset).unwrap_or(0))
            .take(usize::try_from(limit).unwrap_or(0))
            .collect();
        Ok((page, total))
    }

    /// Gets MIME type facets (aggregated counts by MIME type)
    pub async fn get_mime_type_facets(
        &self,
        user_id: Uuid,
        user_role: UserRole,
    ) -> Result<Vec<FacetItem>> {
        let mut query = QueryBuilder::<Postgres>::new(
            "SELECT mime_type as value, COUNT(*) as count FROM documents WHERE 1=1",
        );

        apply_document_visibility(&mut query, user_id, user_role);
        query.push(" GROUP BY mime_type ORDER BY count DESC, mime_type");

        let rows = query.build().fetch_all(&self.pool).await?;

        Ok(rows
            .into_iter()
            .map(|row| FacetItem {
                value: row.get("value"),
                count: row.get("count"),
            })
            .collect())
    }

    /// The caller's `select` and `boolean` metadata fields, plus those of shared labels, with the
    /// values in use on documents the caller can see, counting only documents a field applies to.
    /// Free-form fields (text, number, date) are left out: their values are unbounded.
    pub async fn get_metadata_field_facets(
        &self,
        user_id: Uuid,
        role: UserRole,
    ) -> Result<Vec<MetadataFieldFacet>> {
        let mut query = QueryBuilder::<Postgres>::new(
            "SELECT mf.id AS field_id, mf.name AS field_name, mf.field_type AS field_type, \
                    mf.label_id AS label_id, l.name AS label_name, \
                    dm.value_text AS value_text, dm.value_boolean AS value_boolean, \
                    COUNT(*) AS count \
             FROM metadata_fields mf \
             JOIN document_metadata dm ON dm.field_id = mf.id \
             JOIN documents ON documents.id = dm.document_id \
             LEFT JOIN labels l ON l.id = mf.label_id",
        );
        push_field_label_join(&mut query, "dm.document_id");
        apply_document_visibility(&mut query, user_id, role);
        query
            .push(" WHERE (mf.user_id = ")
            .push_bind(user_id)
            .push(" OR l.kind = 'shared') AND mf.field_type IN ('select', 'boolean') AND ")
            .push(FIELD_APPLIES);
        query.push(
            " GROUP BY mf.id, mf.name, mf.field_type, mf.label_id, l.name, \
                       dm.value_text, dm.value_boolean \
              ORDER BY mf.name, mf.id, COUNT(*) DESC, dm.value_text, dm.value_boolean",
        );

        let rows = query.build().fetch_all(&self.pool).await?;
        let mut fields: Vec<MetadataFieldFacet> = Vec::new();
        for row in rows {
            let field_id: Uuid = row.get("field_id");
            let field_type_text: String = row.get("field_type");
            let field_type = MetadataFieldType::parse(&field_type_text).ok_or_else(|| {
                anyhow::anyhow!("unknown metadata field type '{field_type_text}'")
            })?;
            let value = if field_type == MetadataFieldType::Boolean {
                row.get::<Option<bool>, _>("value_boolean")
                    .map(|value| value.to_string())
                    .ok_or_else(|| anyhow::anyhow!("boolean metadata value is missing"))?
            } else {
                row.get::<Option<String>, _>("value_text")
                    .ok_or_else(|| anyhow::anyhow!("text metadata value is missing"))?
            };
            let item = FacetItem {
                value,
                count: row.get("count"),
            };
            match fields.last_mut() {
                Some(current) if current.field_id == field_id => current.values.push(item),
                _ => fields.push(MetadataFieldFacet {
                    field_id,
                    field_name: row.get("field_name"),
                    field_type,
                    label_id: row.get("label_id"),
                    label_name: row.get("label_name"),
                    values: vec![item],
                }),
            }
        }
        Ok(fields)
    }

    /// Gets tag facets (aggregated counts by label)
    pub async fn get_tag_facets(
        &self,
        user_id: Uuid,
        _user_role: UserRole,
    ) -> Result<Vec<FacetItem>> {
        let query = sqlx::query_as::<_, (String, i64)>(
            r#"
            SELECT l.name as value, COUNT(DISTINCT dl.document_id) as count
            FROM labels l
            LEFT JOIN document_labels dl ON l.id = dl.label_id
            WHERE l.user_id = $1
            GROUP BY l.id, l.name
            ORDER BY count DESC, l.name
            "#,
        )
        .bind(user_id);

        let rows = query.fetch_all(&self.pool).await?;

        Ok(rows
            .into_iter()
            .map(|(value, count)| FacetItem { value, count })
            .collect())
    }

    /// Counts documents for a specific source
    pub async fn count_documents_for_source(
        &self,
        user_id: Uuid,
        source_id: Uuid,
    ) -> Result<(i64, i64)> {
        let row = sqlx::query(
            r#"
            SELECT 
                COUNT(*) as total_documents,
                COUNT(CASE WHEN ocr_text IS NOT NULL THEN 1 END) as total_documents_ocr
            FROM documents 
            WHERE user_id = $1 AND source_id = $2
            "#,
        )
        .bind(user_id)
        .bind(source_id)
        .fetch_one(&self.pool)
        .await?;

        Ok((row.get("total_documents"), row.get("total_documents_ocr")))
    }

    /// Counts documents for multiple sources in batch
    pub async fn count_documents_for_sources(
        &self,
        user_id: Uuid,
        source_ids: &[Uuid],
    ) -> Result<Vec<(Uuid, i64, i64)>> {
        if source_ids.is_empty() {
            return Ok(Vec::new());
        }

        let rows = sqlx::query(
            r#"
            SELECT 
                source_id,
                COUNT(*) as total_documents,
                COUNT(CASE WHEN ocr_text IS NOT NULL THEN 1 END) as total_documents_ocr
            FROM documents 
            WHERE user_id = $1 AND source_id = ANY($2)
            GROUP BY source_id
            "#,
        )
        .bind(user_id)
        .bind(source_ids)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| {
                let source_id: Uuid = row.get("source_id");
                let total_documents: i64 = row.get("total_documents");
                let total_documents_ocr: i64 = row.get("total_documents_ocr");
                (source_id, total_documents, total_documents_ocr)
            })
            .collect())
    }

    /// Gets documents by user with role-based access and OCR status filtering
    pub async fn get_documents_by_user_with_role_and_filter(
        &self,
        user_id: Uuid,
        user_role: UserRole,
        ocr_status: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Document>> {
        let filters = DocumentFilters {
            ocr_status: ocr_status.map(str::to_string),
            ..Default::default()
        };
        Ok(self
            .list_documents_filtered(user_id, user_role, &filters, None, None, limit, offset)
            .await?
            .into_iter()
            .map(|d| d.document)
            .collect())
    }

    /// Counts documents with role-based access and OCR status filtering
    pub async fn get_documents_count_with_role_and_filter(
        &self,
        user_id: Uuid,
        user_role: UserRole,
        ocr_status: Option<&str>,
    ) -> Result<i64> {
        self.count_documents_by_user_with_role_and_filter(user_id, user_role, ocr_status)
            .await
    }
}
