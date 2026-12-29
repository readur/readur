//! Custom document metadata types shared by the REST routes and the database queries, plus the
//! validation every write goes through. Metadata fields are either general (`label_id` null) or
//! particular to one of the user's labels.

use std::collections::HashSet;

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::FromRow;
use ts_rs::TS;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::metadata::MetadataError;
use crate::utils::bounds::check_required;

/// Most metadata fields one user may own.
pub const MAX_METADATA_FIELDS_PER_USER: i64 = 200;
/// Longest name of a metadata field, in characters.
pub const MAX_METADATA_NAME_CHARS: usize = 255;
/// Longest description of a metadata field, in characters.
pub const MAX_METADATA_DESCRIPTION_CHARS: usize = 1000;
/// Longest value of a `text` metadata field, in characters.
pub const MAX_METADATA_TEXT_CHARS: usize = 2000;
/// A `number` value must be smaller than this in magnitude, where a double still holds every integer.
pub const METADATA_NUMBER_LIMIT: f64 = 1e15;
/// Most options a `select` metadata field may have.
pub const MAX_SELECT_OPTIONS: usize = 100;
/// Longest option of a `select` metadata field, in characters.
pub const MAX_OPTION_CHARS: usize = 255;
/// Most values one request may change: a user has no more fields to set.
pub const MAX_METADATA_VALUES_PER_REQUEST: usize = MAX_METADATA_FIELDS_PER_USER as usize;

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
                check_storable_text("text value", text, MAX_METADATA_TEXT_CHARS)
                    .map_err(|reason| MetadataError::invalid_value(field_id, reason))?;
                Ok(NormalizedValue::Text(text.to_string()))
            }
            MetadataFieldType::Number => {
                if !value.is_number() {
                    return Err(MetadataError::invalid_value(field_id, "expected a number"));
                }
                if !value
                    .as_f64()
                    .is_some_and(|number| number.abs() < METADATA_NUMBER_LIMIT)
                {
                    return Err(MetadataError::invalid_value(
                        field_id,
                        "number can have at most 15 digits before the decimal point",
                    ));
                }
                Ok(NormalizedValue::Number(value.to_string()))
            }
            MetadataFieldType::Date => {
                let text = value.as_str().ok_or_else(|| {
                    MetadataError::invalid_value(field_id, "expected a date string YYYY-MM-DD")
                })?;
                parse_iso_date(text)
                    .map(NormalizedValue::Date)
                    .ok_or_else(|| {
                        MetadataError::invalid_value(field_id, "expected a date YYYY-MM-DD")
                    })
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

/// Checks that `text` is not blank, can be stored and has at most `max_chars` characters. The
/// error names it `what`.
pub(super) fn check_storable_text(what: &str, text: &str, max_chars: usize) -> Result<(), String> {
    check_required(what, text, max_chars)?;
    if text.contains('\0') {
        return Err(format!("{what} cannot contain NUL characters"));
    }
    Ok(())
}

impl TryFrom<String> for MetadataFieldType {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value).ok_or_else(|| format!("unknown metadata field type '{value}'"))
    }
}

/// Parses exactly `YYYY-MM-DD` with years 0001-9999: no missing padding, signs or longer years,
/// which chrono accepts and Postgres may not.
pub(crate) fn parse_iso_date(text: &str) -> Option<NaiveDate> {
    let padded =
        text.len() == 10 && text.as_bytes()[0].is_ascii_digit() && !text.starts_with("0000");
    padded
        .then(|| NaiveDate::parse_from_str(text, "%Y-%m-%d").ok())
        .flatten()
        .filter(|date| date.format("%Y-%m-%d").to_string() == text)
}

/// The typed column representation of one metadata value.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum NormalizedValue {
    Text(String),
    Number(String),
    Date(NaiveDate),
    Boolean(bool),
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema, TS)]
#[ts(export)]
pub struct MetadataField {
    pub id: Uuid,
    /// The owner of a personal field; null for a field scoped to a shared label, whose lifetime
    /// does not depend on the account that created it.
    pub user_id: Option<Uuid>,
    /// The label this field belongs to; null for a general field.
    pub label_id: Option<Uuid>,
    pub name: String,
    pub description: Option<String>,
    #[sqlx(try_from = "String")]
    pub field_type: MetadataFieldType,
    #[sqlx(json(nullable))]
    pub options: Option<Vec<String>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema, TS)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
#[ts(export, optional_fields)]
pub struct UpdateMetadataField {
    pub name: Option<String>,
    pub description: Option<String>,
    /// Replacement option list for a `select` field. Omit to keep the current options.
    pub options: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, TS, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct DocumentMetadataValueInput {
    /// Metadata field ID.
    pub field_id: Uuid,
    /// JSON scalar matching the field type: string for text/select, number for number,
    /// "YYYY-MM-DD" string for date, true/false for boolean. Null clears the value.
    #[schemars(schema_with = "nullable_scalar_schema")]
    pub value: Value,
}

/// The accepted JSON types of a value; `Value` alone would tell an assistant nothing about them.
pub(super) fn scalar_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({ "type": ["string", "number", "boolean"] })
}

fn nullable_scalar_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let mut schema = scalar_schema(generator);
    if let Some(Value::Array(types)) = schema.get_mut("type") {
        types.push("null".into());
    }
    schema
}

/// Changes to one document's metadata: listed fields are set, a null value clears its field, and
/// fields not listed keep their values.
#[derive(Debug, Deserialize, ToSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct UpdateDocumentMetadataRequest {
    pub values: Vec<DocumentMetadataValueInput>,
}

/// The same changes for several of the caller's documents, all or nothing.
#[derive(Debug, Deserialize, ToSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct BulkUpdateDocumentMetadataRequest {
    pub document_ids: Vec<Uuid>,
    pub values: Vec<DocumentMetadataValueInput>,
}

#[derive(Debug, Serialize, ToSchema, TS)]
#[ts(export)]
pub struct BulkUpdateDocumentMetadataResponse {
    /// How many distinct documents the values were applied to.
    pub documents_updated: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema, TS)]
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

fn validate_name(name: &str) -> Result<(), MetadataError> {
    check_storable_text("Name", name, MAX_METADATA_NAME_CHARS)
        .map_err(MetadataError::invalid_field_name)?;
    // Two names that differ only in this look the same, and the settings dialog trims names.
    if name.trim() != name {
        return Err(MetadataError::invalid_field_name(
            "Name cannot start or end with whitespace",
        ));
    }
    if name.contains(char::is_control) {
        return Err(MetadataError::invalid_field_name(
            "Name cannot contain line breaks or other control characters",
        ));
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
        // The settings dialog edits options as trimmed lines.
        if option.trim() != option {
            return Err(MetadataError::invalid_options(
                "options cannot start or end with whitespace",
            ));
        }
        if option.contains(['\0', '\n', '\r']) {
            return Err(MetadataError::invalid_options(
                "options cannot contain line breaks or NUL characters",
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
        validate_name(&self.name)?;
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
            validate_name(name)?;
        }
        validate_description(self.description.as_deref())?;
        if let Some(options) = self.options.as_deref() {
            validate_option_list(options)?;
        }
        Ok(())
    }
}

/// Checks the rules of a list of value changes that do not need the field definitions.
pub(crate) fn validate_value_changes(
    values: &[DocumentMetadataValueInput],
) -> Result<(), MetadataError> {
    if values.len() > MAX_METADATA_VALUES_PER_REQUEST {
        return Err(MetadataError::TooManyValues {
            max: MAX_METADATA_VALUES_PER_REQUEST,
        });
    }
    let mut seen = HashSet::new();
    match values.iter().find(|input| !seen.insert(input.field_id)) {
        Some(repeated) => Err(MetadataError::DuplicateFieldValue {
            field_id: repeated.field_id,
        }),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn dates_must_be_padded_four_digit_iso_dates() {
        assert_eq!(
            parse_iso_date("2026-02-28"),
            NaiveDate::from_ymd_opt(2026, 2, 28)
        );
        for text in [
            "2026-2-28",
            "2026-02-30",
            "28/02/2026",
            "+10000-01-01",
            "-0001-01-01",
            "0000-01-01",
            "+2026-1-01",
            " 2026-02-28",
            "2026-02-28 ",
            "",
        ] {
            assert_eq!(parse_iso_date(text), None, "{text:?}");
        }
    }

    #[test]
    fn options_must_survive_a_line_based_editor() {
        let check = |option: &str| validate_option_list(&[option.to_string()]);
        assert!(check("Pagada en parte").is_ok());
        for option in ["", "  ", " EUR", "EUR ", "EUR\nUSD", "EUR\rUSD", "EUR\0"] {
            assert!(check(option).is_err(), "{option:?}");
        }
    }

    fn check_value(field_type: MetadataFieldType, value: Value) -> Option<NormalizedValue> {
        let options = ["EUR".to_string(), "USD".to_string()];
        let options = (field_type == MetadataFieldType::Select).then_some(options.as_slice());
        field_type.validate_value(Uuid::nil(), options, &value).ok()
    }

    #[test]
    fn values_must_match_the_field_type() {
        use MetadataFieldType::*;
        let text = |text: &str| Some(NormalizedValue::Text(text.to_string()));
        let number = |text: &str| Some(NormalizedValue::Number(text.to_string()));
        let longest = "é".repeat(MAX_METADATA_TEXT_CHARS);

        for (field_type, value, expected) in [
            (Text, json!("ACME"), text("ACME")),
            (Text, json!(longest), text(&longest)),
            (Text, json!(format!("{longest}é")), None),
            (Text, json!(""), None),
            (Text, json!(" \n"), None),
            (Text, json!("a\0b"), None),
            (Text, json!(5), None),
            (Text, json!(null), None),
            (Number, json!(12.5), number("12.5")),
            (Number, json!(-3), number("-3")),
            (Number, json!(0), number("0")),
            (
                Number,
                json!(999_999_999_999_999_i64),
                number("999999999999999"),
            ),
            (Number, json!(1e15), None),
            (Number, json!(-1e15), None),
            (Number, json!(u64::MAX), None),
            (Number, json!(1e300), None),
            (Number, json!("12.5"), None),
            (Number, json!(true), None),
            (
                Date,
                json!("2026-02-28"),
                NaiveDate::from_ymd_opt(2026, 2, 28).map(NormalizedValue::Date),
            ),
            (Date, json!("2026-02-30"), None),
            (Date, json!(20_260_228), None),
            (Boolean, json!(false), Some(NormalizedValue::Boolean(false))),
            (Boolean, json!("true"), None),
            (Boolean, json!(1), None),
            (Select, json!("EUR"), text("EUR")),
            (Select, json!("eur"), None),
            (Select, json!("GBP"), None),
            (Select, json!(["EUR"]), None),
        ] {
            assert_eq!(
                check_value(field_type, value.clone()),
                expected,
                "{field_type:?} {value}"
            );
        }
    }

    #[test]
    fn field_definitions_are_checked_on_create_and_update() {
        let name = |chars: usize| "é".repeat(chars);
        for (field_name, description, valid) in [
            (name(1), None, true),
            (name(MAX_METADATA_NAME_CHARS), None, true),
            (name(MAX_METADATA_NAME_CHARS + 1), None, false),
            (" ".to_string(), None, false),
            ("Amount ".to_string(), None, false),
            ("Amount\nTotal".to_string(), None, false),
            ("Invoice no.".to_string(), None, true),
            ("a\0b".to_string(), None, false),
            (
                name(1),
                Some("é".repeat(MAX_METADATA_DESCRIPTION_CHARS)),
                true,
            ),
            (
                name(1),
                Some("é".repeat(MAX_METADATA_DESCRIPTION_CHARS + 1)),
                false,
            ),
        ] {
            let create = CreateMetadataField {
                label_id: None,
                name: field_name.clone(),
                description: description.clone(),
                field_type: MetadataFieldType::Text,
                options: None,
            };
            let update = UpdateMetadataField {
                name: Some(field_name.clone()),
                description: description.clone(),
                options: None,
            };
            assert_eq!(create.validate().is_ok(), valid, "create {field_name:?}");
            assert_eq!(update.validate().is_ok(), valid, "update {field_name:?}");
        }
    }

    #[test]
    fn only_select_fields_have_options_and_they_need_a_valid_list() {
        let options =
            |count: usize| Some((0..count).map(|i| i.to_string()).collect::<Vec<String>>());
        let twice = Some(vec!["EUR".to_string(), "EUR".to_string()]);
        let long = |chars: usize| Some(vec!["é".repeat(chars)]);
        for (field_type, options, valid) in [
            (MetadataFieldType::Text, None, true),
            (MetadataFieldType::Text, options(1), false),
            (MetadataFieldType::Select, None, false),
            (MetadataFieldType::Select, options(0), false),
            (MetadataFieldType::Select, options(1), true),
            (MetadataFieldType::Select, options(MAX_SELECT_OPTIONS), true),
            (
                MetadataFieldType::Select,
                options(MAX_SELECT_OPTIONS + 1),
                false,
            ),
            (MetadataFieldType::Select, twice, false),
            (MetadataFieldType::Select, long(MAX_OPTION_CHARS), true),
            (MetadataFieldType::Select, long(MAX_OPTION_CHARS + 1), false),
        ] {
            let create = CreateMetadataField {
                label_id: None,
                name: "Moneda".to_string(),
                description: None,
                field_type,
                options: options.clone(),
            };
            assert_eq!(
                create.validate().is_ok(),
                valid,
                "{field_type:?} {options:?}"
            );
            if field_type == MetadataFieldType::Select && options.is_some() {
                let update = UpdateMetadataField {
                    name: None,
                    description: None,
                    options,
                };
                assert_eq!(update.validate().is_ok(), valid);
            }
        }
    }

    #[test]
    fn a_change_list_names_each_field_once_and_is_bounded() {
        let change = |field_id, value| DocumentMetadataValueInput { field_id, value };
        let field = Uuid::new_v4();
        assert!(validate_value_changes(&[]).is_ok());
        assert!(matches!(
            validate_value_changes(&[change(field, json!("a")), change(field, Value::Null)]),
            Err(MetadataError::DuplicateFieldValue { field_id }) if field_id == field
        ));
        let mut changes: Vec<_> = (0..MAX_METADATA_VALUES_PER_REQUEST)
            .map(|_| change(Uuid::new_v4(), Value::Null))
            .collect();
        assert!(validate_value_changes(&changes).is_ok());
        changes.push(change(Uuid::new_v4(), Value::Null));
        assert!(matches!(
            validate_value_changes(&changes),
            Err(MetadataError::TooManyValues { .. })
        ));
    }

    #[test]
    fn the_frontend_checks_the_same_limits() {
        use crate::models::metadata_filter::{
            MAX_METADATA_CONDITIONS, MAX_METADATA_CONDITION_CHARS,
        };
        use std::collections::BTreeMap;

        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/frontend/src/features/metadata/limits.ts"
        );
        let source = std::fs::read_to_string(path).expect("limits.ts is readable");
        let frontend: BTreeMap<&str, usize> = source
            .lines()
            .filter_map(|line| line.strip_prefix("export const "))
            .map(|limit| {
                let (name, value) = limit
                    .strip_suffix(';')
                    .and_then(|limit| limit.split_once(" = "))
                    .unwrap_or_else(|| panic!("not a plain limit: {limit}"));
                (name, value.parse().expect("a plain number"))
            })
            .collect();
        let server = BTreeMap::from([
            ("MAX_METADATA_TEXT_CHARS", MAX_METADATA_TEXT_CHARS),
            ("MAX_METADATA_NAME_CHARS", MAX_METADATA_NAME_CHARS),
            (
                "MAX_METADATA_DESCRIPTION_CHARS",
                MAX_METADATA_DESCRIPTION_CHARS,
            ),
            ("MAX_SELECT_OPTIONS", MAX_SELECT_OPTIONS),
            ("MAX_OPTION_CHARS", MAX_OPTION_CHARS),
            ("MAX_METADATA_CONDITIONS", MAX_METADATA_CONDITIONS),
            ("MAX_METADATA_CONDITION_CHARS", MAX_METADATA_CONDITION_CHARS),
        ]);
        assert_eq!(frontend, server);
    }
}
