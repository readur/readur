//! Filtering documents by custom metadata: the REST list, searches and timeline, the MCP tools,
//! and the facets the filters are built from.

use std::collections::BTreeSet;

use axum::http::StatusCode;
use serde_json::{json, Value};
use uuid::Uuid;

use readur::test_utils::TestContext;

#[path = "support/metadata.rs"]
mod support;
use support::*;

/// The endpoints that take document filters.
const FILTERED: [&str; 4] = [
    "/api/documents",
    "/api/search",
    "/api/search/enhanced",
    "/api/search/timeline",
];

type Ids = BTreeSet<Uuid>;

fn currencies() -> Option<Vec<&'static str>> {
    Some(vec!["EUR", "USD"])
}

async fn set_value(
    ctx: &TestContext,
    token: &str,
    document_id: Uuid,
    field_id: Uuid,
    value: Value,
) {
    let values = json!([{ "field_id": field_id, "value": value }]);
    let (status, body) = set_metadata(ctx, token, document_id, values).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

fn is(field_id: Uuid, op: &str, value: impl Into<Value>) -> Value {
    json!({ "field_id": field_id, "op": op, "value": value.into() })
}

fn is_empty(field_id: Uuid) -> Value {
    json!({ "field_id": field_id, "op": "empty" })
}

fn query(conditions: &Value) -> String {
    format!("metadata={}", urlencoding::encode(&conditions.to_string()))
}

fn document_ids(body: &Value) -> Ids {
    body["documents"]
        .as_array()
        .unwrap_or_else(|| panic!("no documents in {body}"))
        .iter()
        .map(|document| document["id"].as_str().unwrap().parse().unwrap())
        .collect()
}

/// The documents that meet `conditions`, after checking that every endpoint finds the same ones
/// and counts them alike.
async fn matching(ctx: &TestContext, token: &str, conditions: Value) -> Ids {
    let mut found: Option<Ids> = None;
    for path in FILTERED {
        let uri = format!("{path}?{}", query(&conditions));
        let (status, body) = call(ctx, "GET", &uri, None, Some(token)).await;
        assert_eq!(status, StatusCode::OK, "{path} {conditions}: {body}");
        let total = match path {
            "/api/documents" => body["pagination"]["total"].as_u64(),
            "/api/search/timeline" => body
                .as_array()
                .unwrap()
                .iter()
                .map(|month| month["count"].as_u64())
                .sum(),
            _ => body["total"].as_u64(),
        };
        if path != "/api/search/timeline" {
            let ids = document_ids(&body);
            let first = found.get_or_insert_with(|| ids.clone());
            assert_eq!(first, &ids, "{path} {conditions}");
        }
        let expected = found.as_ref().unwrap().len() as u64;
        assert_eq!(total, Some(expected), "{path} {conditions}");
    }
    found.unwrap()
}

#[tokio::test]
async fn conditions_match_by_type_and_combine_on_every_endpoint() {
    let ctx = TestContext::new().await;
    let (user, token) = create_user_and_token(&ctx).await;
    let invoice = create_label(&ctx, &token, "Invoice").await;
    let supplier = create_field(&ctx, &token, None, "Supplier", "text", None).await;
    let currency = create_field(&ctx, &token, None, "Currency", "select", currencies()).await;
    let amount = create_field(&ctx, &token, Some(invoice), "Amount", "number", None).await;
    let dated = create_field(&ctx, &token, Some(invoice), "Dated", "date", None).await;
    let paid = create_field(&ctx, &token, Some(invoice), "Paid", "boolean", None).await;

    let first = create_document(&ctx, user).await;
    let second = create_document(&ctx, user).await;
    let third = create_document(&ctx, user).await;
    let bare = create_document(&ctx, user).await;
    let unlabelled = create_document(&ctx, user).await;
    for document in [first, second, third, bare, unlabelled] {
        set_labels(&ctx, &token, document, &[invoice]).await;
    }
    for (document, field, value) in [
        (first, supplier, json!("ACME Corp")),
        (first, currency, json!("EUR")),
        (first, amount, json!(1000)),
        (first, dated, json!("2026-07-01")),
        (first, paid, json!(true)),
        (second, supplier, json!("acme gmbh")),
        (second, currency, json!("USD")),
        (second, amount, json!(1500.5)),
        (second, dated, json!("2026-09-30")),
        (second, paid, json!(false)),
        (third, supplier, json!("100%_off Ltd")),
        (third, currency, json!("EUR")),
        (third, amount, json!(999.99)),
        (third, dated, json!("2026-10-01")),
        (unlabelled, supplier, json!("2026-07-01")),
        (unlabelled, amount, json!(5000)),
        (unlabelled, dated, json!("2026-08-01")),
        (unlabelled, paid, json!(true)),
    ] {
        set_value(&ctx, &token, document, field, value).await;
    }
    // Hides the values of the label's fields.
    set_labels(&ctx, &token, unlabelled, &[]).await;

    for (conditions, expected) in [
        // Text: any case, and no character is a wildcard.
        (
            json!([is(supplier, "contains", "aCMe")]),
            vec![first, second],
        ),
        (json!([is(supplier, "contains", "%")]), vec![third]),
        (json!([is(supplier, "contains", "_")]), vec![third]),
        (json!([is(supplier, "contains", "a%e")]), vec![]),
        // Equality in all five types.
        (json!([is(supplier, "eq", "ACME Corp")]), vec![first]),
        (json!([is(supplier, "eq", "acme corp")]), vec![]),
        (json!([is(supplier, "eq", "2026-07-01")]), vec![unlabelled]),
        (json!([is(currency, "eq", "EUR")]), vec![first, third]),
        (json!([is(amount, "eq", 1500.5)]), vec![second]),
        (json!([is(dated, "eq", "2026-07-01")]), vec![first]),
        (json!([is(paid, "eq", true)]), vec![first]),
        (json!([is(paid, "eq", false)]), vec![second]),
        // Ranges include both ends.
        (json!([is(amount, "gte", 1000)]), vec![first, second]),
        (json!([is(amount, "lte", 1000)]), vec![first, third]),
        (
            json!([is(amount, "gte", 1000), is(amount, "lte", 1500.5)]),
            vec![first, second],
        ),
        (
            json!([
                is(dated, "gte", "2026-07-01"),
                is(dated, "lte", "2026-09-30")
            ]),
            vec![first, second],
        ),
        // Missing values: only where the field applies.
        (json!([is_empty(paid)]), vec![third, bare]),
        (json!([is_empty(currency)]), vec![bare, unlabelled]),
        (json!([is(paid, "ne", true)]), vec![second, third, bare]),
        (
            json!([is(currency, "ne", "EUR")]),
            vec![second, bare, unlabelled],
        ),
        (
            json!([is(dated, "ne", "2026-07-01")]),
            vec![second, third, bare],
        ),
        // Unpaid ACME invoices of the third quarter over 1000.
        (
            json!([
                is(supplier, "contains", "acme"),
                is(dated, "gte", "2026-07-01"),
                is(dated, "lte", "2026-09-30"),
                is(amount, "gte", 1000),
                is(paid, "ne", true)
            ]),
            vec![second],
        ),
        // A value of another type finds nothing; `ne` must not then find everything.
        (json!([is(paid, "eq", "true")]), vec![]),
        (json!([is(amount, "gte", "2026-01-01")]), vec![]),
        (json!([is(amount, "contains", "1")]), vec![]),
        (json!([is(paid, "ne", "true")]), vec![]),
        (json!([is(amount, "ne", "1000")]), vec![]),
        (json!([is(currency, "ne", 1)]), vec![]),
        (json!([is(dated, "ne", "July")]), vec![]),
        // A field that does not exist (any more) applies to nothing.
        (json!([is(Uuid::new_v4(), "eq", "EUR")]), vec![]),
        (json!([is(Uuid::new_v4(), "ne", "EUR")]), vec![]),
        (json!([is_empty(Uuid::new_v4())]), vec![]),
    ] {
        let found = matching(&ctx, &token, conditions.clone()).await;
        assert_eq!(found, Ids::from_iter(expected), "{conditions}");
    }
}

#[tokio::test]
async fn malformed_and_oversized_conditions_are_bad_requests() {
    let ctx = TestContext::new().await;
    let (_, token) = create_user_and_token(&ctx).await;
    let field = Uuid::new_v4();

    let mut bad: Vec<String> = [
        json!([is(field, "contains", 12)]),
        json!([is(field, "gte", "soon")]),
        json!([is(field, "lte", true)]),
        json!([is(field, "eq", Value::Null)]),
        json!([is(field, "eq", json!(["EUR"]))]),
        json!([is(field, "eq", json!({ "a": 1 }))]),
        json!([is(field, "eq", "")]),
        json!([is(field, "contains", "x".repeat(256))]),
        json!([is(field, "empty", "EUR")]),
        json!([is(field, "like", "EUR")]),
        json!(vec![is_empty(field); 11]),
        json!(is_empty(field)),
    ]
    .iter()
    .map(query)
    .collect();
    bad.extend(["metadata=", "metadata=nope", "metadata=null"].map(String::from));

    for path in FILTERED {
        for query in &bad {
            let (status, body) =
                call(&ctx, "GET", &format!("{path}?{query}"), None, Some(&token)).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{path}?{query}: {body}");
        }
        let longest = query(&json!([is(field, "contains", "x".repeat(255))]));
        let (status, body) = call(
            &ctx,
            "GET",
            &format!("{path}?{longest}"),
            None,
            Some(&token),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
    }
}

#[tokio::test]
async fn every_search_says_what_is_wrong_with_a_filter() {
    let ctx = TestContext::new().await;
    let (_, token) = create_user_and_token(&ctx).await;
    let field = Uuid::new_v4();
    let types = vec!["a/b"; 201].join(",");

    for (filter, code, message) in [
        (
            query(&json!(vec![is_empty(field); 11])),
            "SEARCH_INVALID_SYNTAX",
            "metadata accepts at most 10 conditions".to_string(),
        ),
        (
            query(&json!([is(field, "contains", 12)])),
            "SEARCH_INVALID_SYNTAX",
            format!("metadata condition on field {field}: contains needs a text value"),
        ),
        (
            "ocr_status=done".to_string(),
            "SEARCH_INVALID_SYNTAX",
            "Invalid ocr_status filter; expected one of: pending, processing, completed, failed"
                .to_string(),
        ),
        (
            format!("mime_types={types}"),
            "BAD_REQUEST",
            "mime_types accepts at most 200 values".to_string(),
        ),
        (
            "query=a".to_string(),
            "SEARCH_QUERY_TOO_SHORT",
            "Search query must be at least 2 characters".to_string(),
        ),
    ] {
        for path in &FILTERED[1..] {
            let uri = format!("{path}?{filter}");
            let (status, body) = call(&ctx, "GET", &uri, None, Some(&token)).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}: {body}");
            assert_eq!(body["code"], code, "{uri}: {body}");
            assert_eq!(body["status"], 400, "{uri}: {body}");
            let error = body["error"].as_str().unwrap();
            assert!(error.ends_with(&message), "{uri}: {error}");
        }
    }
}

#[tokio::test]
async fn a_field_only_applies_to_documents_of_its_owner() {
    let ctx = TestContext::new().await;
    let (owner, owner_token) = create_user_and_token(&ctx).await;
    let (other, other_token) = create_user_and_token(&ctx).await;
    let (admin, admin_token) = create_admin_and_token(&ctx).await;
    let currency = create_field(&ctx, &owner_token, None, "Currency", "select", currencies()).await;
    let priced = create_document(&ctx, owner).await;
    let unpriced = create_document(&ctx, owner).await;
    create_document(&ctx, other).await;
    create_document(&ctx, admin).await;
    set_value(&ctx, &owner_token, priced, currency, json!("EUR")).await;

    for (condition, expected) in [
        (is(currency, "eq", "EUR"), vec![priced]),
        (is(currency, "ne", "EUR"), vec![unpriced]),
        (is_empty(currency), vec![unpriced]),
    ] {
        for token in [&owner_token, &admin_token] {
            let found = matching(&ctx, token, json!([condition])).await;
            assert_eq!(found, Ids::from_iter(expected.clone()), "{condition}");
        }
        let found = matching(&ctx, &other_token, json!([condition])).await;
        assert_eq!(found, Ids::new(), "{condition}");
    }
}

#[tokio::test]
async fn facets_list_the_callers_visible_values_only() {
    let ctx = TestContext::new().await;
    let (user, token) = create_user_and_token(&ctx).await;
    let (_, other_token) = create_user_and_token(&ctx).await;
    let (admin, admin_token) = create_admin_and_token(&ctx).await;
    let invoice = create_label(&ctx, &token, "Invoice").await;
    let currency = create_field(&ctx, &token, None, "Currency", "select", currencies()).await;
    let paid = create_field(&ctx, &token, Some(invoice), "Paid", "boolean", None).await;
    let supplier = create_field(&ctx, &token, None, "Supplier", "text", None).await;

    let first = create_document(&ctx, user).await;
    let second = create_document(&ctx, user).await;
    let unlabelled = create_document(&ctx, user).await;
    for document in [first, second, unlabelled] {
        set_labels(&ctx, &token, document, &[invoice]).await;
    }
    for (document, field, value) in [
        (first, currency, json!("EUR")),
        (first, paid, json!(true)),
        (first, supplier, json!("ACME")),
        (second, currency, json!("USD")),
        (second, paid, json!(false)),
        (unlabelled, currency, json!("EUR")),
        (unlabelled, paid, json!(true)),
    ] {
        set_value(&ctx, &token, document, field, value).await;
    }
    // Hides the values of the label's fields.
    set_labels(&ctx, &token, unlabelled, &[]).await;
    let status_field = create_field(&ctx, &admin_token, None, "Reviewed", "boolean", None).await;
    let reviewed = create_document(&ctx, admin).await;
    set_value(&ctx, &admin_token, reviewed, status_field, json!(true)).await;

    let fields = |token: String| {
        let ctx = &ctx;
        async move {
            let (status, body) = call(ctx, "GET", "/api/search/facets", None, Some(&token)).await;
            assert_eq!(status, StatusCode::OK, "{body}");
            body["metadata_fields"].clone()
        }
    };
    let facet = |value: &str, count: i64| json!({ "value": value, "count": count });
    assert_eq!(
        fields(token).await,
        json!([
            {
                "field_id": currency,
                "field_name": "Currency",
                "field_type": "select",
                "label_id": null,
                "label_name": null,
                "values": [facet("EUR", 2), facet("USD", 1)],
            },
            {
                "field_id": paid,
                "field_name": "Paid",
                "field_type": "boolean",
                "label_id": invoice,
                "label_name": "Invoice",
                "values": [facet("false", 1), facet("true", 1)],
            }
        ])
    );
    assert_eq!(fields(other_token).await, json!([]));
    assert_eq!(
        fields(admin_token).await,
        json!([{
            "field_id": status_field,
            "field_name": "Reviewed",
            "field_type": "boolean",
            "label_id": null,
            "label_name": null,
            "values": [facet("true", 1)],
        }])
    );
}

#[tokio::test]
async fn mcp_tools_take_the_same_conditions() {
    let ctx = TestContext::new().await;
    let (user, token) = create_user_and_token(&ctx).await;
    let invoice = create_label(&ctx, &token, "Invoice").await;
    let amount = create_field(&ctx, &token, None, "Amount", "number", None).await;
    let paid = create_field(&ctx, &token, None, "Paid", "boolean", None).await;
    let small = create_document(&ctx, user).await;
    let large = create_document(&ctx, user).await;
    set_value(&ctx, &token, small, amount, json!(12.5)).await;
    set_value(&ctx, &token, large, amount, json!(1200)).await;
    set_labels(&ctx, &token, large, &[invoice]).await;

    // Only the search tools have a `query`, and they require it.
    let call = |tool: &'static str, mut args: Value| {
        if tool != "list_documents" {
            args["query"] = json!("");
        }
        ctx.mcp_call_tool(&token, tool, args)
    };
    let found = json!([is(amount, "gte", 1000), is(paid, "ne", true)]);
    for tool in ["list_documents", "search_documents", "enhanced_search"] {
        // `limit` and the numbers inside the conditions share one flattened object.
        let result = call(tool, json!({ "limit": 5, "metadata": found })).await;
        assert_eq!(result["isError"], json!(false), "{tool}: {result}");
        assert_eq!(
            document_ids(&result["structuredContent"]),
            Ids::from([large]),
            "{tool}"
        );

        let result = call(tool, json!({ "metadata": [is(amount, "contains", 12)] })).await;
        assert_eq!(result["isError"], json!(true), "{tool}: {result}");
        let message = result["content"][0]["text"].as_str().unwrap();
        assert!(message.contains("contains needs a text value"), "{message}");
        assert!(message.contains(&amount.to_string()), "{message}");
    }

    // The list tool shares the search tools' filters and keeps its own `mime_type`.
    for (args, expected) in [
        (json!({ "label_ids": [invoice] }), vec![large]),
        (json!({ "tags": [], "mime_types": [] }), vec![small, large]),
        (
            json!({ "mime_type": "application/pdf" }),
            vec![small, large],
        ),
        (json!({ "mime_type": "image/png" }), vec![]),
    ] {
        let result = ctx
            .mcp_call_tool(&token, "list_documents", args.clone())
            .await;
        assert_eq!(result["isError"], json!(false), "{args}: {result}");
        assert_eq!(
            document_ids(&result["structuredContent"]),
            Ids::from_iter(expected),
            "{args}"
        );
    }
}
