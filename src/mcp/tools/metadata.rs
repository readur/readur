//! Metadata tools: the caller's metadata fields (general and label-scoped) and reading or changing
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
    models::{label::Label, DocumentMetadataResponse, DocumentMetadataValueInput, MetadataField},
};

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetDocumentMetadataParams {
    /// Document ID (UUID).
    pub document_id: Uuid,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SetDocumentMetadataParams {
    /// Document ID (UUID). Only the owner of the document can change its metadata.
    pub document_id: Uuid,
    /// The values to change; fields not listed keep theirs. Field IDs come from
    /// list_metadata_schema. A label's field can only be set while the document carries the label.
    pub values: Vec<DocumentMetadataValueInput>,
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
            field.field_type.as_str(),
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

/// Every applicable field with its value, so the model also sees which ones are missing.
fn describe_metadata(metadata: &DocumentMetadataResponse) -> String {
    let values: HashMap<Uuid, &serde_json::Value> = metadata
        .values
        .iter()
        .map(|value| (value.field_id, &value.value))
        .collect();
    let mut lines = vec![format!("Metadata for document {}:", metadata.document_id)];
    if metadata.fields.is_empty() {
        lines.push("  (no metadata fields apply to this document)".to_string());
    }
    for field in &metadata.fields {
        let value = match values.get(&field.id) {
            Some(value) => value.to_string(),
            None => "(no value)".to_string(),
        };
        lines.push(format!(
            "  - {} [{}] (field {}): {value}",
            field.name,
            field.field_type.as_str(),
            field.id
        ));
    }
    lines.join("\n")
}

#[tool_router(router = metadata_router, vis = "pub(crate)")]
impl ReadurMcp {
    #[tool(
        description = "List your labels and metadata fields: IDs, field types, which label each \
field applies to (all documents or one label), select options and document counts. Use the IDs with \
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
        description = "Change metadata values of one of your documents. Only the fields you list \
change: a value sets the field, null clears it, and fields not listed keep their values. If any \
value is refused, nothing changes. A label's field can only be set while the document carries the \
label; add it with add_document_label first. Use list_metadata_schema for field IDs, types and \
select options.",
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
        if let Err(error) = self
            .state
            .db
            .update_document_metadata_for_user(&[p.document_id], user.id, &p.values)
            .await
        {
            return metadata_failure("set document metadata", error);
        }
        let metadata = match self
            .state
            .db
            .get_document_metadata_for_owner(user.id, p.document_id)
            .await
        {
            Ok(metadata) => metadata,
            Err(error) => return metadata_failure("get document metadata", error),
        };
        let text = format!(
            "Document metadata updated.\n\n{}",
            describe_metadata(&metadata)
        );
        format::text_and_json(text, &metadata)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{DocumentMetadataValue, MetadataFieldType};
    use serde_json::json;

    #[test]
    fn set_document_metadata_explains_its_value_list() {
        let router = ReadurMcp::metadata_router();
        let tool = router.get("set_document_metadata").expect("tool exists");
        let required = tool.input_schema["required"].as_array().unwrap();
        assert!(required.contains(&json!("values")), "{required:?}");

        let change = &tool.input_schema["$defs"]["DocumentMetadataValueInput"];
        assert_eq!(
            change["properties"]["value"]["type"],
            json!(["string", "number", "boolean", "null"])
        );
        let required = change["required"].as_array().unwrap();
        assert!(required.contains(&json!("value")), "{required:?}");
    }

    #[test]
    fn applicable_fields_without_a_value_are_named() {
        let field = |name: &str, field_type| MetadataField {
            id: Uuid::new_v4(),
            user_id: Uuid::nil(),
            label_id: None,
            name: name.to_string(),
            description: None,
            field_type,
            options: None,
            created_at: Default::default(),
            updated_at: Default::default(),
        };
        let supplier = field("Proveedor", MetadataFieldType::Text);
        let paid = field("Pagada", MetadataFieldType::Boolean);
        let mut metadata = DocumentMetadataResponse {
            document_id: Uuid::nil(),
            values: vec![DocumentMetadataValue {
                field_id: supplier.id,
                value: json!("ACME"),
            }],
            fields: vec![supplier, paid],
        };
        let text = describe_metadata(&metadata);
        assert!(text.contains("Proveedor [text]"), "{text}");
        assert!(text.contains(": \"ACME\""), "{text}");
        assert!(text.contains("Pagada [boolean]"), "{text}");
        assert!(text.contains(": (no value)"), "{text}");

        metadata.fields.clear();
        metadata.values.clear();
        assert!(describe_metadata(&metadata).contains("no metadata fields apply"));
    }
}
