//! Filtering documents by custom metadata: the REST list, searches and timeline, the MCP tools,
//! and the facets the filters are built from.

use std::collections::BTreeSet;

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use chrono::NaiveDate;
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use readur::test_utils::{document_helpers::create_test_document, TestContext, TestUser};

/// The endpoints that take document filters.
const FILTERED: [&str; 4] = [
    "/api/documents",
    "/api/search",
    "/api/search/enhanced",
    "/api/search/timeline",
];

type Ids = BTreeSet<Uuid>;

async fn get(ctx: &TestContext, token: &str, uri: &str) -> (StatusCode, Value) {
    let request = Request::builder()
        .uri(uri)
        .header("authorization", format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let response = ctx.app().clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn login(ctx: &TestContext, user: &TestUser) -> (Uuid, String) {
    let token = ctx
        .auth_helper()
        .login_user(&user.username, &user.password)
        .await;
    (user.user_response.id, token)
}

async fn new_user(ctx: &TestContext) -> (Uuid, String) {
    login(ctx, &ctx.auth_helper().create_test_user().await).await
}

async fn new_admin(ctx: &TestContext) -> (Uuid, String) {
    login(ctx, &ctx.auth_helper().create_admin_user().await).await
}

async fn new_document(ctx: &TestContext, user_id: Uuid) -> Uuid {
    let mut document = create_test_document(user_id);
    document.file_hash = Some(format!("{:064x}", Uuid::new_v4().as_u128()));
    ctx.state().db.create_document(document).await.unwrap().id
}

async fn new_label(ctx: &TestContext, user_id: Uuid, name: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO labels (user_id, name, color) VALUES ($1, $2, '#0969da') RETURNING id",
    )
    .bind(user_id)
    .bind(name)
    .fetch_one(&ctx.state().db.pool)
    .await
    .unwrap()
}

async fn add_label(ctx: &TestContext, document_id: Uuid, label_id: Uuid) {
    sqlx::query("INSERT INTO document_labels (document_id, label_id) VALUES ($1, $2)")
        .bind(document_id)
        .bind(label_id)
        .execute(&ctx.state().db.pool)
        .await
        .unwrap();
}

async fn new_field(
    ctx: &TestContext,
    user_id: Uuid,
    label_id: Option<Uuid>,
    name: &str,
    field_type: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO metadata_fields (user_id, label_id, name, field_type, options) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(user_id)
    .bind(label_id)
    .bind(name)
    .bind(field_type)
    .bind((field_type == "select").then(|| json!(["EUR", "USD"])))
    .fetch_one(&ctx.state().db.pool)
    .await
    .unwrap()
}

/// Stores a value in the column of its field's type, as the API would.
async fn set_value(ctx: &TestContext, document_id: Uuid, field_id: Uuid, value: Value) {
    let pool = &ctx.state().db.pool;
    let field_type: String =
        sqlx::query_scalar("SELECT field_type FROM metadata_fields WHERE id = $1")
            .bind(field_id)
            .fetch_one(pool)
            .await
            .unwrap();
    let is_date = field_type == "date";
    sqlx::query(
        "INSERT INTO document_metadata \
             (document_id, field_id, value_text, value_number, value_date, value_boolean) \
         VALUES ($1, $2, $3, $4::text::numeric, $5, $6)",
    )
    .bind(document_id)
    .bind(field_id)
    .bind(value.as_str().filter(|_| !is_date))
    .bind(value.as_number().map(ToString::to_string))
    .bind(
        value
            .as_str()
            .filter(|_| is_date)
            .map(|date| date.parse::<NaiveDate>().unwrap()),
    )
    .bind(value.as_bool())
    .execute(pool)
    .await
    .unwrap();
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
        let (status, body) = get(ctx, token, &uri).await;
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
    let (user, token) = new_user(&ctx).await;
    let invoice = new_label(&ctx, user, "Invoice").await;
    let supplier = new_field(&ctx, user, None, "Supplier", "text").await;
    let currency = new_field(&ctx, user, None, "Currency", "select").await;
    let amount = new_field(&ctx, user, Some(invoice), "Amount", "number").await;
    let dated = new_field(&ctx, user, Some(invoice), "Dated", "date").await;
    let paid = new_field(&ctx, user, Some(invoice), "Paid", "boolean").await;

    let first = new_document(&ctx, user).await;
    let second = new_document(&ctx, user).await;
    let third = new_document(&ctx, user).await;
    let bare = new_document(&ctx, user).await;
    // Carries no label, so the values of the label's fields are hidden.
    let unlabelled = new_document(&ctx, user).await;
    for document in [first, second, third, bare] {
        add_label(&ctx, document, invoice).await;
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
        set_value(&ctx, document, field, value).await;
    }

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
        // A value of another type equals nothing.
        (json!([is(paid, "eq", "true")]), vec![]),
        (json!([is(amount, "gte", "2026-01-01")]), vec![]),
        (json!([is(amount, "contains", "1")]), vec![]),
        (
            json!([is(paid, "ne", "true")]),
            vec![first, second, third, bare],
        ),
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
    let (_, token) = new_user(&ctx).await;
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
            let (status, body) = get(&ctx, &token, &format!("{path}?{query}")).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{path}?{query}: {body}");
        }
        let longest = query(&json!([is(field, "contains", "x".repeat(255))]));
        let (status, body) = get(&ctx, &token, &format!("{path}?{longest}")).await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
    }
}

#[tokio::test]
async fn a_field_only_applies_to_documents_of_its_owner() {
    let ctx = TestContext::new().await;
    let (owner, owner_token) = new_user(&ctx).await;
    let (other, other_token) = new_user(&ctx).await;
    let (admin, admin_token) = new_admin(&ctx).await;
    let currency = new_field(&ctx, owner, None, "Currency", "select").await;
    let priced = new_document(&ctx, owner).await;
    let unpriced = new_document(&ctx, owner).await;
    new_document(&ctx, other).await;
    new_document(&ctx, admin).await;
    set_value(&ctx, priced, currency, json!("EUR")).await;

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
    let (user, token) = new_user(&ctx).await;
    let (_, other_token) = new_user(&ctx).await;
    let (admin, admin_token) = new_admin(&ctx).await;
    let invoice = new_label(&ctx, user, "Invoice").await;
    let currency = new_field(&ctx, user, None, "Currency", "select").await;
    let paid = new_field(&ctx, user, Some(invoice), "Paid", "boolean").await;
    let supplier = new_field(&ctx, user, None, "Supplier", "text").await;

    let first = new_document(&ctx, user).await;
    let second = new_document(&ctx, user).await;
    let unlabelled = new_document(&ctx, user).await;
    add_label(&ctx, first, invoice).await;
    add_label(&ctx, second, invoice).await;
    for (document, field, value) in [
        (first, currency, json!("EUR")),
        (first, paid, json!(true)),
        (first, supplier, json!("ACME")),
        (second, currency, json!("USD")),
        (second, paid, json!(false)),
        (unlabelled, currency, json!("EUR")),
        (unlabelled, paid, json!(true)),
    ] {
        set_value(&ctx, document, field, value).await;
    }
    let status_field = new_field(&ctx, admin, None, "Reviewed", "boolean").await;
    let reviewed = new_document(&ctx, admin).await;
    set_value(&ctx, reviewed, status_field, json!(true)).await;

    let fields = |token: String| {
        let ctx = &ctx;
        async move {
            let (status, body) = get(ctx, &token, "/api/search/facets").await;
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
    let (user, token) = new_user(&ctx).await;
    let invoice = new_label(&ctx, user, "Invoice").await;
    let amount = new_field(&ctx, user, None, "Amount", "number").await;
    let paid = new_field(&ctx, user, None, "Paid", "boolean").await;
    let small = new_document(&ctx, user).await;
    let large = new_document(&ctx, user).await;
    set_value(&ctx, small, amount, json!(12.5)).await;
    set_value(&ctx, large, amount, json!(1200)).await;
    add_label(&ctx, large, invoice).await;

    let found = json!([is(amount, "gte", 1000), is(paid, "ne", true)]);
    for tool in ["list_documents", "search_documents", "enhanced_search"] {
        // `limit` and the numbers inside the conditions share one flattened object.
        let args = json!({ "query": "", "limit": 5, "metadata": found });
        let result = ctx.mcp_call_tool(&token, tool, args).await;
        assert_eq!(result["isError"], json!(false), "{tool}: {result}");
        assert_eq!(
            document_ids(&result["structuredContent"]),
            Ids::from([large]),
            "{tool}"
        );

        let args = json!({ "query": "", "metadata": [is(amount, "contains", 12)] });
        let result = ctx.mcp_call_tool(&token, tool, args).await;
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
