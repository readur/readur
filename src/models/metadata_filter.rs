//! Conditions on custom metadata values, shared by document lists and searches.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use utoipa::ToSchema;
use uuid::Uuid;

/// How a condition compares a document's value of one metadata field.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, TS, schemars::JsonSchema,
)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MetadataOp {
    /// The value equals `value`.
    Eq,
    /// The field applies to the document and its value is missing or differs from `value`.
    Ne,
    /// The text contains `value`, ignoring case.
    Contains,
    /// The number or date is `value` or later/larger.
    Gte,
    /// The number or date is `value` or earlier/smaller.
    Lte,
    /// The field applies to the document and has no value. Takes no `value`.
    Empty,
}

/// One condition on one metadata field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[ts(export, optional_fields)]
pub struct MetadataCondition {
    /// Metadata field ID.
    pub field_id: Uuid,
    pub op: MetadataOp,
    /// JSON scalar matching the field type: string for text/select, number, "YYYY-MM-DD" for a
    /// date, true/false for yes/no. Omitted for `empty`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Value>,
}
