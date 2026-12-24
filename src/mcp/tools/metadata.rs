//! Metadata tools: the caller's metadata fields (general and label-scoped) and reading or replacing
//! one document's values. They go through the same database functions as the REST `/api/metadata`
//! routes, so ownership and validation rules match.

use std::collections::HashMap;

use http::request::Parts;
use rmcp::{
    handler::server::{tool::Extension, wrapper::Parameters},
    model::CallToolResult,
    tool, tool_router, ErrorData as McpError,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    errors::{metadata::MetadataError, AppError},
    mcp::{format, ReadurMcp},
    models::{
        label::Label, DocumentMetadataResponse, DocumentMetadataValueInput, MetadataField,
        MetadataFieldType, SetDocumentMetadataRequest,
    },
};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetDocumentMetadataParams {
    /// Document ID (UUID).
    pub document_id: Uuid,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct MetadataValueParam {
    /// Metadata field ID (from list_metadata_schema).
    pub field_id: Uuid,
    /// JSON scalar matching the field type: string for text/select, number for number,
    /// "YYYY-MM-DD" string for date, true/false for boolean.
    pub value: serde_json::Value,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SetDocumentMetadataParams {
    /// Document ID (UUID). Only the owner of the document can change its metadata.
    pub document_id: Uuid,
    /// Complete set of metadata values: fields not listed are cleared. Label-scoped fields are
    /// only accepted when the document carries their label.
    #[serde(default)]
    pub values: Vec<MetadataValueParam>,
}

#[derive(Serialize)]
struct MetadataSchema<'a> {
    labels: &'a [Label],
    fields: &'a [MetadataField],
}

fn metadata_failure(context: &str, error: MetadataError) -> Result<CallToolResult, McpError> {
    if error.status_code().is_client_error() {
        Ok(format::tool_error(error.to_string()))
    } else {
        Err(format::internal(context, error))
    }
}

fn field_type_label(field_type: MetadataFieldType) -> &'static str {
    field_type.as_str()
}

fn describe_schema(labels: &[Label], fields: &[MetadataField]) -> String {
    let mut lines = vec![format!("Your labels ({} total):", labels.len())];
    if labels.is_empty() {
        lines.push("  (none)".to_string());
    }
    for label in labels {
        lines.push(format!(
            "- {} (ID: {}, {} documents)",
            label.name, label.id, label.document_count
        ));
        if let Some(description) = label
            .description
            .as_deref()
            .filter(|description| !description.is_empty())
        {
            lines.push(format!("  Description: {description}"));
        }
    }

    lines.push(format!("Metadata fields ({} total):", fields.len()));
    if fields.is_empty() {
        lines.push("  (none)".to_string());
    }
    for field in fields {
        let scope = match field.label_id {
            Some(label_id) => labels
                .iter()
                .find(|label| label.id == label_id)
                .map(|label| format!("label {}", label.name))
                .unwrap_or_else(|| "a label".to_string()),
            None => "all documents".to_string(),
        };
        lines.push(format!(
            "- {} [{}] (ID: {}, applies to {})",
            field.name,
            field_type_label(field.field_type),
            field.id,
            scope
        ));
        if let Some(description) = field
            .description
            .as_deref()
            .filter(|description| !description.is_empty())
        {
            lines.push(format!("  Description: {description}"));
        }
        if let Some(options) = &field.options {
            lines.push(format!("  Options: {}", options.join(", ")));
        }
    }
    lines.join("\n")
}

fn describe_metadata(metadata: &DocumentMetadataResponse) -> String {
    let fields: HashMap<Uuid, &MetadataField> = metadata
        .fields
        .iter()
        .map(|field| (field.id, field))
        .collect();
    let mut lines = vec![format!("Metadata for document {}:", metadata.document_id)];
    if metadata.values.is_empty() {
        lines.push("  Values: (none)".to_string());
    } else {
        for value in &metadata.values {
            let name = fields
                .get(&value.field_id)
                .map(|field| field.name.as_str())
                .unwrap_or("Unknown field");
            let rendered =
                serde_json::to_string(&value.value).unwrap_or_else(|_| "null".to_string());
            lines.push(format!("  - {name} (field {}): {rendered}", value.field_id));
        }
    }
    lines.join("\n")
}

#[tool_router(router = metadata_router, vis = "pub(crate)")]
impl ReadurMcp {
    #[tool(
        description = "List your labels and metadata fields: IDs, field types, which label each \
field applies to (all documents or one label), select options and field counts. Use the IDs with \
get_document_metadata, set_document_metadata, list_documents and search filters.",
        annotations(
            title = "List Metadata Schema",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn list_metadata_schema(
        &self,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        let user = Self::caller(&parts)?;
        let labels = self
            .state
            .db
            .list_labels(user.id, true)
            .await
            .map_err(|e| format::internal("list labels for metadata", e))?;
        let fields = self
            .state
            .db
            .list_metadata_fields(user.id)
            .await
            .map_err(|e| format::internal("list metadata fields", e))?;
        let text = describe_schema(&labels, &fields);
        format::text_and_json(
            text,
            &MetadataSchema {
                labels: &labels,
                fields: &fields,
            },
        )
    }

    #[tool(
        description = "Get one document's custom metadata: the metadata fields that apply to its \
labels (plus general fields) and its stored values. Administrators can read any document's \
metadata.",
        annotations(
            title = "Get Document Metadata",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn get_document_metadata(
        &self,
        Parameters(p): Parameters<GetDocumentMetadataParams>,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        let user = Self::caller(&parts)?;
        let Some(document) = self
            .state
            .db
            .get_document_by_id(p.document_id, user.id, user.role)
            .await
            .map_err(|e| format::internal("get document for metadata", e))?
        else {
            return Ok(format::tool_error(format!(
                "Document {} was not found or you do not have access to it.",
                p.document_id
            )));
        };
        let metadata = match self
            .state
            .db
            .get_document_metadata_for_owner(document.user_id, p.document_id)
            .await
        {
            Ok(metadata) => metadata,
            Err(error) => return metadata_failure("get document metadata", error),
        };
        format::text_and_json(describe_metadata(&metadata), &metadata)
    }

    #[tool(
        description = "Replace one of your document's metadata values. This is a full replacement: \
pass every value the document should keep (fields not listed are cleared). Label-scoped fields \
are only accepted when the document carries their label; use document label tools to change the \
document's labels. Use list_metadata_schema for field IDs, types and select options, and \
get_document_metadata first if you only want to change one value.",
        annotations(
            title = "Set Document Metadata",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn set_document_metadata(
        &self,
        Parameters(p): Parameters<SetDocumentMetadataParams>,
        Extension(parts): Extension<Parts>,
    ) -> Result<CallToolResult, McpError> {
        let user = Self::caller(&parts)?;
        let request = SetDocumentMetadataRequest {
            values: p
                .values
                .into_iter()
                .map(|value| DocumentMetadataValueInput {
                    field_id: value.field_id,
                    value: value.value,
                })
                .collect(),
        };
        let metadata = match self
            .state
            .db
            .replace_document_metadata_for_user(p.document_id, user.id, &request)
            .await
        {
            Ok(metadata) => metadata,
            Err(error) => return metadata_failure("set document metadata", error),
        };
        let text = format!(
            "Document metadata updated.\n\n{}",
            describe_metadata(&metadata)
        );
        format::text_and_json(text, &metadata)
    }
}
