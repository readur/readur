//! Conditions on custom metadata values, shared by document lists and searches.

use serde::{de::Error as _, Deserialize, Deserializer, Serialize};
use serde_json::Value;
use ts_rs::TS;
use utoipa::ToSchema;
use uuid::Uuid;

use super::metadata::{check_text, parse_iso_date, NormalizedValue};

/// Most metadata conditions one list or search may combine.
pub const MAX_METADATA_CONDITIONS: usize = 10;
/// Longest text one metadata condition may look for, in characters.
pub const MAX_METADATA_CONDITION_CHARS: usize = 255;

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
    /// How to compare the document's value of the field.
    pub op: MetadataOp,
    /// JSON scalar matching the field type: string for text/select, number, "YYYY-MM-DD" for a
    /// date, true/false for yes/no. Omitted for `empty`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "scalar_schema")]
    pub value: Option<Value>,
}

/// `Value` alone would tell an assistant nothing about the accepted types.
fn scalar_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({ "type": ["string", "number", "boolean"] })
}

impl MetadataCondition {
    /// The value to compare with, as the column type it is stored in; `None` for `empty`.
    /// Text is also a date to `eq` and `ne` if it reads as one: only the field knows which is meant.
    pub(crate) fn operand(&self) -> Result<Option<NormalizedValue>, String> {
        use MetadataOp::{Contains, Empty, Eq, Gte, Lte, Ne};
        let operand = match (self.op, &self.value) {
            (Empty, None) => return Ok(None),
            (Empty, Some(_)) => return Err("empty takes no value".to_string()),
            (_, None) => return Err("a value is required".to_string()),
            (Eq | Ne | Contains, Some(Value::String(text))) => {
                check_text("value", text, MAX_METADATA_CONDITION_CHARS)?;
                NormalizedValue::Text(text.clone())
            }
            (Contains, _) => return Err("contains needs a text value".to_string()),
            (Eq | Ne | Gte | Lte, Some(Value::Number(number))) => {
                NormalizedValue::Number(number.to_string())
            }
            (Eq | Ne, Some(Value::Bool(flag))) => NormalizedValue::Boolean(*flag),
            (Gte | Lte, Some(value)) => value
                .as_str()
                .and_then(parse_iso_date)
                .map(NormalizedValue::Date)
                .ok_or("gte and lte need a number or a YYYY-MM-DD date")?,
            (Eq | Ne, _) => return Err("value must be a string, number or boolean".to_string()),
        };
        Ok(Some(operand))
    }
}

/// Checks the number of conditions and the value of each. Whether a value suits its field is not
/// checked: one of another type equals nothing.
pub(crate) fn validate_metadata_conditions(conditions: &[MetadataCondition]) -> Result<(), String> {
    if conditions.len() > MAX_METADATA_CONDITIONS {
        return Err(format!(
            "metadata accepts at most {MAX_METADATA_CONDITIONS} conditions"
        ));
    }
    for condition in conditions {
        condition.operand().map_err(|reason| {
            format!(
                "metadata condition on field {}: {reason}",
                condition.field_id
            )
        })?;
    }
    Ok(())
}

/// Reads the conditions from one string holding a JSON array, as a query parameter does. Anything
/// else is an error (HTTP 400), so a damaged filter never widens the result.
pub(crate) fn deserialize_metadata_conditions<'de, D>(
    deserializer: D,
) -> Result<Option<Vec<MetadataCondition>>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer)?
        .map(|text| serde_json::from_str(&text))
        .transpose()
        .map_err(|e| D::Error::custom(format!("metadata is not a JSON list of conditions: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn condition(op: &str, value: Value) -> MetadataCondition {
        serde_json::from_value(json!({ "field_id": Uuid::nil(), "op": op, "value": value }))
            .unwrap()
    }

    #[test]
    fn values_must_suit_the_operator() {
        for (op, value) in [
            ("eq", json!("ACME")),
            ("eq", json!(-12.5)),
            ("ne", json!(false)),
            ("contains", json!("%_")),
            ("contains", json!("ñ".repeat(MAX_METADATA_CONDITION_CHARS))),
            ("gte", json!(0)),
            ("lte", json!("2026-09-30")),
            ("empty", Value::Null),
        ] {
            let condition = condition(op, value);
            assert!(condition.operand().is_ok(), "{condition:?}");
        }
        for (op, value) in [
            ("eq", Value::Null),
            ("eq", json!([])),
            ("ne", json!({})),
            ("eq", json!("")),
            ("eq", json!("a\0")),
            (
                "contains",
                json!("x".repeat(MAX_METADATA_CONDITION_CHARS + 1)),
            ),
            ("contains", json!(12)),
            ("contains", json!(true)),
            ("gte", json!("soon")),
            ("gte", json!("2026-9-1")),
            ("lte", json!(true)),
            ("lte", json!([1])),
            ("empty", json!("ACME")),
        ] {
            let condition = condition(op, value);
            assert!(condition.operand().is_err(), "{condition:?}");
        }
    }

    #[test]
    fn at_most_ten_conditions_combine() {
        let many = |n| vec![condition("empty", Value::Null); n];
        assert!(validate_metadata_conditions(&many(MAX_METADATA_CONDITIONS)).is_ok());
        assert!(validate_metadata_conditions(&many(MAX_METADATA_CONDITIONS + 1)).is_err());
    }

    #[test]
    fn unknown_operators_and_keys_are_refused() {
        for body in [
            json!({ "field_id": Uuid::nil(), "op": "like", "value": "a" }),
            json!({ "field_id": Uuid::nil(), "op": "eq", "values": ["a"] }),
            json!({ "field_id": "currency", "op": "empty" }),
        ] {
            assert!(
                serde_json::from_value::<MetadataCondition>(body.clone()).is_err(),
                "{body}"
            );
        }
    }
}
