//! Custom document metadata types shared by the REST routes and the database queries, plus the
//! validation every write goes through. Metadata fields are either general (`label_id` null) or
//! particular to one of the user's labels.

use std::collections::HashSet;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::metadata::MetadataError;

/// Most metadata fields one user may own.
pub const MAX_METADATA_FIELDS_PER_USER: i64 = 200;
/// Longest name of a metadata field, in characters.
pub const MAX_METADATA_NAME_CHARS: usize = 255;
/// Longest description of a metadata field, in characters.
pub const MAX_METADATA_DESCRIPTION_CHARS: usize = 1000;
/// Longest value of a `text` metadata field, in characters.
pub const MAX_METADATA_TEXT_CHARS: usize = 2000;
/// Most options a `select` metadata field may have.
pub const MAX_SELECT_OPTIONS: usize = 100;
/// Longest option of a `select` metadata field, in characters.
pub const MAX_OPTION_CHARS: usize = 255;
/// Most values one document metadata update may hold.
pub const MAX_METADATA_VALUES_PER_DOCUMENT: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum MetadataFieldType {
    Text,
    Number,
    Date,
    Boolean,
    Select,
}

impl MetadataFieldType {
    pub fn as_str(self) -> &'static str {
        match self {
            MetadataFieldType::Text => "text",
            MetadataFieldType::Number => "number",
            MetadataFieldType::Date => "date",
            MetadataFieldType::Boolean => "boolean",
            MetadataFieldType::Select => "select",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "text" => Some(MetadataFieldType::Text),
            "number" => Some(MetadataFieldType::Number),
            "date" => Some(MetadataFieldType::Date),
            "boolean" => Some(MetadataFieldType::Boolean),
            "select" => Some(MetadataFieldType::Select),
            _ => None,
        }
    }

    /// Checks `value` against this field type and returns its typed column
    /// representation. `field_id` is only used to report a useful error.
    pub(crate) fn validate_value(
        self,
        field_id: Uuid,
        options: Option<&[String]>,
        value: &Value,
    ) -> Result<NormalizedValue, MetadataError> {
        match self {
            MetadataFieldType::Text => {
                let text = value
                    .as_str()
                    .ok_or_else(|| MetadataError::invalid_value(field_id, "expected a string"))?;
                if text.trim().is_empty() {
                    return Err(MetadataError::invalid_value(
                        field_id,
                        "text value cannot be empty",
                    ));
                }
                if text.contains('\0') {
                    return Err(MetadataError::invalid_value(
                        field_id,
                        "text value cannot contain NUL characters",
                    ));
                }
                if text.chars().count() > MAX_METADATA_TEXT_CHARS {
                    return Err(MetadataError::invalid_value(
                        field_id,
                        format!(
                            "text value cannot be longer than {} characters",
                            MAX_METADATA_TEXT_CHARS
                        ),
                    ));
                }
                Ok(NormalizedValue::Text(text.to_string()))
            }
            MetadataFieldType::Number => {
                if !value.is_number() {
                    return Err(MetadataError::invalid_value(field_id, "expected a number"));
                }
                let Some(number) = value.as_f64() else {
                    return Err(MetadataError::invalid_value(
                        field_id,
                        "number is out of range",
                    ));
                };
                if !number.is_finite() {
                    return Err(MetadataError::invalid_value(
                        field_id,
                        "number must be finite",
                    ));
                }
                Ok(NormalizedValue::Number(value.to_string()))
            }
            MetadataFieldType::Date => {
                let text = value.as_str().ok_or_else(|| {
                    MetadataError::invalid_value(field_id, "expected a date string YYYY-MM-DD")
                })?;
                let date = NaiveDate::parse_from_str(text, "%Y-%m-%d").map_err(|_| {
                    MetadataError::invalid_value(field_id, "expected a date YYYY-MM-DD")
                })?;
                if date.format("%Y-%m-%d").to_string() != text {
                    return Err(MetadataError::invalid_value(
                        field_id,
                        "expected a date YYYY-MM-DD",
                    ));
                }
                Ok(NormalizedValue::Date(date))
            }
            MetadataFieldType::Boolean => value
                .as_bool()
                .map(NormalizedValue::Boolean)
                .ok_or_else(|| MetadataError::invalid_value(field_id, "expected true or false")),
            MetadataFieldType::Select => {
                let text = value.as_str().ok_or_else(|| {
                    MetadataError::invalid_value(field_id, "expected one of the field options")
                })?;
                let options = options.ok_or_else(|| {
                    MetadataError::invalid_value(field_id, "select field has no options")
                })?;
                if !options.iter().any(|option| option == text) {
                    return Err(MetadataError::invalid_value(
                        field_id,
                        format!("'{text}' is not one of the field options"),
                    ));
                }
                Ok(NormalizedValue::Text(text.to_string()))
            }
        }
    }
}

/// The typed column representation of one metadata value.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum NormalizedValue {
    Text(String),
    Number(String),
    Date(NaiveDate),
    Boolean(bool),
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct MetadataField {
    pub id: Uuid,
    pub user_id: Uuid,
    /// The label this field belongs to; null for a general field.
    pub label_id: Option<Uuid>,
    pub name: String,
    pub description: Option<String>,
    pub field_type: MetadataFieldType,
    pub options: Option<Vec<String>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export, optional_fields)]
pub struct CreateMetadataField {
    /// The label this field belongs to; null or omitted for a general field.
    pub label_id: Option<Uuid>,
    pub name: String,
    pub description: Option<String>,
    pub field_type: MetadataFieldType,
    /// Required for `select` fields: at least one option; must be absent for other types.
    pub options: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export, optional_fields)]
pub struct UpdateMetadataField {
    pub name: Option<String>,
    pub description: Option<String>,
    /// Replacement option list for a `select` field. Omit to keep the current options.
    pub options: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct DocumentMetadataValueInput {
    pub field_id: Uuid,
    pub value: Value,
}

#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export, optional_fields)]
pub struct SetDocumentMetadataRequest {
    /// The complete set of values; fields not listed are cleared.
    #[serde(default)]
    pub values: Vec<DocumentMetadataValueInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct DocumentMetadataValue {
    pub field_id: Uuid,
    pub value: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct DocumentMetadataResponse {
    pub document_id: Uuid,
    /// Applicable fields: the user's general fields plus those of the document's labels.
    pub fields: Vec<MetadataField>,
    pub values: Vec<DocumentMetadataValue>,
}

fn validate_name(name: &str, invalid: fn(String) -> MetadataError) -> Result<(), MetadataError> {
    if name.trim().is_empty() {
        return Err(invalid("Name cannot be empty".to_string()));
    }
    if name.contains('\0') {
        return Err(invalid("Name cannot contain NUL characters".to_string()));
    }
    if name.chars().count() > MAX_METADATA_NAME_CHARS {
        return Err(invalid(format!(
            "Name cannot be longer than {} characters",
            MAX_METADATA_NAME_CHARS
        )));
    }
    Ok(())
}

fn validate_description(description: Option<&str>) -> Result<(), MetadataError> {
    if let Some(description) = description {
        let length = description.chars().count();
        if length > MAX_METADATA_DESCRIPTION_CHARS {
            return Err(MetadataError::DescriptionTooLong {
                length,
                max_length: MAX_METADATA_DESCRIPTION_CHARS,
            });
        }
    }
    Ok(())
}

fn validate_option_list(options: &[String]) -> Result<(), MetadataError> {
    if options.is_empty() {
        return Err(MetadataError::invalid_options(
            "select fields need at least one option",
        ));
    }
    if options.len() > MAX_SELECT_OPTIONS {
        return Err(MetadataError::invalid_options(format!(
            "a select field can have at most {} options",
            MAX_SELECT_OPTIONS
        )));
    }
    let mut seen = HashSet::new();
    for option in options {
        if option.trim().is_empty() {
            return Err(MetadataError::invalid_options("options cannot be empty"));
        }
        if option.contains('\0') {
            return Err(MetadataError::invalid_options(
                "options cannot contain NUL characters",
            ));
        }
        if option.chars().count() > MAX_OPTION_CHARS {
            return Err(MetadataError::invalid_options(format!(
                "options cannot be longer than {} characters",
                MAX_OPTION_CHARS
            )));
        }
        if !seen.insert(option.as_str()) {
            return Err(MetadataError::invalid_options("options must be unique"));
        }
    }
    Ok(())
}

impl CreateMetadataField {
    pub fn validate(&self) -> Result<(), MetadataError> {
        validate_name(&self.name, MetadataError::invalid_field_name)?;
        validate_description(self.description.as_deref())?;
        match self.field_type {
            MetadataFieldType::Select => {
                let options = self.options.as_deref().ok_or_else(|| {
                    MetadataError::invalid_options("select fields need an option list")
                })?;
                validate_option_list(options)
            }
            _ => {
                if self.options.is_some() {
                    return Err(MetadataError::invalid_options(
                        "only select fields can have options",
                    ));
                }
                Ok(())
            }
        }
    }
}

impl UpdateMetadataField {
    pub fn validate(&self) -> Result<(), MetadataError> {
        if let Some(name) = self.name.as_deref() {
            validate_name(name, MetadataError::invalid_field_name)?;
        }
        validate_description(self.description.as_deref())?;
        if let Some(options) = self.options.as_deref() {
            validate_option_list(options)?;
        }
        Ok(())
    }
}

impl SetDocumentMetadataRequest {
    /// Checks request-level rules that do not need the field definitions.
    pub fn validate_shape(&self) -> Result<(), MetadataError> {
        let mut seen = HashSet::new();
        let mut active = 0usize;
        for input in &self.values {
            if input.value.is_null() {
                continue;
            }
            if !seen.insert(input.field_id) {
                return Err(MetadataError::DuplicateFieldValue {
                    field_id: input.field_id,
                });
            }
            active += 1;
        }
        if active > MAX_METADATA_VALUES_PER_DOCUMENT {
            return Err(MetadataError::TooManyValues {
                max: MAX_METADATA_VALUES_PER_DOCUMENT,
            });
        }
        Ok(())
    }
}
