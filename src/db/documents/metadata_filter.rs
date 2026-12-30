//! SQL for metadata conditions, and the rule for which fields apply to a document.

use sqlx::{Postgres, QueryBuilder};

use crate::models::metadata::{parse_iso_date, NormalizedValue};
use crate::models::{MetadataCondition, MetadataFieldType, MetadataOp};

/// Whether field `mf` applies to the document given to [`push_field_label_join`]: it is general,
/// or the document carries its label.
pub(super) const FIELD_APPLIES: &str = "(mf.label_id IS NULL OR dl.label_id IS NOT NULL)";

/// Joins field `mf`'s label as `dl` if the document `document_id` (a column) carries it.
/// [`FIELD_APPLIES`] reads the result. An `EXISTS` under that `OR` could not be planned as a join;
/// `db::metadata`, which looks at given documents only, states the same rule that way.
pub(super) fn push_field_label_join(query: &mut QueryBuilder<Postgres>, document_id: &'static str) {
    query
        .push(" LEFT JOIN document_labels dl ON dl.label_id = mf.label_id AND dl.document_id = ")
        .push(document_id);
}

/// Appends one `AND documents.id IN (...)` per condition. No subquery refers to `documents`, so
/// Postgres joins them in the order it finds cheapest instead of running each for every document.
pub(super) fn push_metadata_conditions(
    query: &mut QueryBuilder<Postgres>,
    conditions: &[MetadataCondition],
) {
    for condition in conditions {
        match condition.operand() {
            Ok(Some(operand)) if condition.op != MetadataOp::Ne => {
                push_having(query, condition, operand)
            }
            Ok(operand) => push_lacking(query, condition, operand),
            // Callers validate first; one that did not must not get a wider result.
            Err(_) => {
                query.push(" AND FALSE");
            }
        }
    }
}

/// Documents with a visible value that passes the condition.
fn push_having(
    query: &mut QueryBuilder<Postgres>,
    condition: &MetadataCondition,
    operand: NormalizedValue,
) {
    query.push(
        " AND documents.id IN (SELECT dm.document_id FROM document_metadata dm \
         JOIN metadata_fields mf ON mf.id = dm.field_id",
    );
    push_field_label_join(query, "dm.document_id");
    query
        .push(" WHERE dm.field_id = ")
        .push_bind(condition.field_id)
        .push(" AND ")
        .push(FIELD_APPLIES)
        .push(" AND ");
    push_comparison(query, condition.op, operand);
    query.push(")");
}

/// The types of the fields whose values can equal `operand`.
fn comparable_types(operand: &NormalizedValue) -> Vec<&'static str> {
    use MetadataFieldType::{Boolean, Date, Number, Select, Text};
    let types: &[MetadataFieldType] = match operand {
        NormalizedValue::Text(text) if parse_iso_date(text).is_some() => &[Text, Select, Date],
        NormalizedValue::Text(_) => &[Text, Select],
        NormalizedValue::Number(_) => &[Number],
        NormalizedValue::Date(_) => &[Date],
        NormalizedValue::Boolean(_) => &[Boolean],
    };
    types.iter().map(|field_type| field_type.as_str()).collect()
}

/// Documents to which the field applies and that have no value equal to `operand`, or no value
/// at all without one. A field belongs to its owner's documents or to a shared label, whose
/// documents belong to their own users. An operand of another type than the field's is a mistake
/// that would exclude nothing, so it finds no documents instead of all of them.
fn push_lacking(
    query: &mut QueryBuilder<Postgres>,
    condition: &MetadataCondition,
    operand: Option<NormalizedValue>,
) {
    query.push(
        " AND documents.id IN (SELECT d.id FROM metadata_fields mf \
         JOIN documents d ON (d.user_id = mf.user_id OR EXISTS ( \
             SELECT 1 FROM labels l WHERE l.id = mf.label_id AND l.user_id IS NULL))",
    );
    push_field_label_join(query, "d.id");
    query.push(" LEFT JOIN document_metadata dm ON dm.document_id = d.id AND dm.field_id = mf.id");
    let types = operand.as_ref().map(comparable_types);
    if let Some(operand) = operand {
        query.push(" AND ");
        push_comparison(query, MetadataOp::Eq, operand);
    }
    query
        .push(" WHERE mf.id = ")
        .push_bind(condition.field_id)
        .push(" AND ")
        .push(FIELD_APPLIES)
        .push(" AND dm.document_id IS NULL");
    if let Some(types) = types {
        query
            .push(" AND mf.field_type = ANY(")
            .push_bind(types)
            .push(")");
    }
    query.push(")");
}

/// Compares the value `dm`. Only one typed column of a value is set, so an operand of another
/// type than the field's matches nothing.
fn push_comparison(query: &mut QueryBuilder<Postgres>, op: MetadataOp, operand: NormalizedValue) {
    let sign = match op {
        MetadataOp::Gte => " >= ",
        MetadataOp::Lte => " <= ",
        _ => " = ",
    };
    match operand {
        NormalizedValue::Text(text) if op == MetadataOp::Contains => {
            query
                .push("position(lower(")
                .push_bind(text)
                .push(") IN lower(dm.value_text)) > 0");
        }
        NormalizedValue::Text(text) => {
            let date = parse_iso_date(&text);
            query.push("(dm.value_text = ").push_bind(text);
            if let Some(date) = date {
                query.push(" OR dm.value_date = ").push_bind(date);
            }
            query.push(")");
        }
        NormalizedValue::Number(number) => {
            query
                .push("dm.value_number")
                .push(sign)
                .push("CAST(")
                .push_bind(number)
                .push("::text AS NUMERIC)");
        }
        NormalizedValue::Date(date) => {
            query.push("dm.value_date").push(sign).push_bind(date);
        }
        NormalizedValue::Boolean(flag) => {
            query.push("dm.value_boolean = ").push_bind(flag);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use uuid::Uuid;

    fn sql_for(op: &str, value: serde_json::Value) -> String {
        let condition: MetadataCondition =
            serde_json::from_value(json!({ "field_id": Uuid::nil(), "op": op, "value": value }))
                .unwrap();
        let mut query = QueryBuilder::<Postgres>::new("");
        push_metadata_conditions(&mut query, &[condition]);
        query.sql().as_str().to_owned()
    }

    #[test]
    fn text_is_also_a_date_only_when_it_reads_as_one() {
        assert!(sql_for("eq", json!("2026-12-23")).contains("dm.value_date = $3"));
        assert!(!sql_for("eq", json!("2026-12")).contains("value_date"));
    }

    #[test]
    fn an_unchecked_condition_matches_nothing() {
        assert_eq!(sql_for("gte", json!("soon")), " AND FALSE");
        assert_eq!(sql_for("eq", json!(null)), " AND FALSE");
    }
}
