use std::collections::HashMap;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
};
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use readur::test_utils::{document_helpers::create_test_document, TestContext};

async fn call(
    ctx: &TestContext,
    method: &str,
    uri: &str,
    body: Option<Value>,
    token: Option<&str>,
) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .method(Method::from_bytes(method.as_bytes()).unwrap())
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let body = body.map_or_else(Body::empty, |body| Body::from(body.to_string()));
    let response = ctx
        .app()
        .clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn create_user_and_token(ctx: &TestContext) -> (Uuid, String) {
    let auth = ctx.auth_helper();
    let user = auth.create_test_user().await;
    (
        user.user_response.id,
        auth.login_user(&user.username, &user.password).await,
    )
}

async fn create_document(ctx: &TestContext, user_id: Uuid) -> Uuid {
    let mut document = create_test_document(user_id);
    document.file_hash = Some(format!("{:064x}", Uuid::new_v4().as_u128()));
    ctx.state().db.create_document(document).await.unwrap().id
}

async fn create_label(ctx: &TestContext, token: &str, name: &str) -> Uuid {
    let (status, body) = call(
        ctx,
        "POST",
        "/api/labels",
        Some(json!({ "name": name, "color": "#0969da" })),
        Some(token),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    body["id"].as_str().unwrap().parse().unwrap()
}

async fn set_labels(ctx: &TestContext, token: &str, document_id: Uuid, label_ids: &[Uuid]) {
    let (status, body) = call(
        ctx,
        "PUT",
        &format!("/api/labels/documents/{document_id}"),
        Some(json!({ "label_ids": label_ids })),
        Some(token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

async fn create_field(
    ctx: &TestContext,
    token: &str,
    label_id: Option<Uuid>,
    name: &str,
    field_type: &str,
    options: Option<Vec<&str>>,
) -> Uuid {
    let mut body = json!({ "name": name, "field_type": field_type });
    if let Some(label_id) = label_id {
        body["label_id"] = json!(label_id);
    }
    if let Some(options) = options {
        body["options"] = json!(options);
    }
    let (status, response) =
        call(ctx, "POST", "/api/metadata/fields", Some(body), Some(token)).await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    response["id"].as_str().unwrap().parse().unwrap()
}

async fn set_metadata(
    ctx: &TestContext,
    token: &str,
    document_id: Uuid,
    values: Value,
) -> (StatusCode, Value) {
    call(
        ctx,
        "PUT",
        &format!("/api/metadata/documents/{document_id}"),
        Some(json!({ "values": values })),
        Some(token),
    )
    .await
}

async fn document_metadata(ctx: &TestContext, token: &str, document_id: Uuid) -> Value {
    let (status, metadata) = call(
        ctx,
        "GET",
        &format!("/api/metadata/documents/{document_id}"),
        None,
        Some(token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{metadata}");
    metadata
}

fn values_by_field(metadata: &Value) -> HashMap<String, Value> {
    metadata["values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| {
            (
                value["field_id"].as_str().unwrap().to_string(),
                value["value"].clone(),
            )
        })
        .collect()
}

fn document_ids(body: &Value) -> Vec<String> {
    let mut ids: Vec<String> = body["documents"]
        .as_array()
        .expect("no documents array")
        .iter()
        .map(|document| document["id"].as_str().unwrap().to_string())
        .collect();
    ids.sort();
    ids
}

fn sorted(ids: &[Uuid]) -> Vec<String> {
    let mut ids: Vec<String> = ids.iter().map(Uuid::to_string).collect();
    ids.sort();
    ids
}

#[tokio::test]
async fn label_metadata_roundtrip_lists_updates_and_cascades() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;

    let invoice_label = create_label(&ctx, &token, "Factura").await;
    let supplier = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let invoice_date = create_field(&ctx, &token, None, "Fecha factura", "date", None).await;
    let currency = create_field(
        &ctx,
        &token,
        None,
        "Moneda",
        "select",
        Some(vec!["EUR", "USD"]),
    )
    .await;
    let invoice_number = create_field(
        &ctx,
        &token,
        Some(invoice_label),
        "Nº factura",
        "text",
        None,
    )
    .await;
    let amount = create_field(&ctx, &token, Some(invoice_label), "Importe", "number", None).await;
    let nif = create_field(&ctx, &token, Some(invoice_label), "NIF", "text", None).await;

    let (status, fields) = call(&ctx, "GET", "/api/metadata/fields", None, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    let fields = fields.as_array().unwrap();
    assert_eq!(fields.len(), 6);
    assert_eq!(fields[0]["label_id"], Value::Null);
    assert_eq!(fields[3]["label_id"], json!(invoice_label));

    let metadata = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(metadata["fields"].as_array().unwrap().len(), 3);
    assert!(metadata.get("document_type").is_none());

    set_labels(&ctx, &token, document_id, &[invoice_label]).await;
    let metadata = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(metadata["fields"].as_array().unwrap().len(), 6);
    assert_eq!(metadata["values"].as_array().unwrap().len(), 0);

    let (status, saved) = set_metadata(
        &ctx,
        &token,
        document_id,
        json!([
            { "field_id": supplier, "value": "ACME" },
            { "field_id": invoice_date, "value": "2026-12-23" },
            { "field_id": currency, "value": "EUR" },
            { "field_id": invoice_number, "value": "F-2026-001" },
            { "field_id": amount, "value": 12.5 },
            { "field_id": nif, "value": "B12345678" }
        ]),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let values = values_by_field(&saved);
    assert_eq!(values.get(&supplier.to_string()), Some(&json!("ACME")));
    assert_eq!(values.get(&amount.to_string()), Some(&json!(12.5)));
    assert_eq!(values.get(&nif.to_string()), Some(&json!("B12345678")));

    let (status, document) = call(
        &ctx,
        "GET",
        &format!("/api/documents/{document_id}"),
        None,
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{document}");
    assert!(document.get("document_type").is_none());
    assert!(document["labels"]
        .as_array()
        .unwrap()
        .iter()
        .any(|label| label["id"] == json!(invoice_label)));

    let (status, error) = set_metadata(
        &ctx,
        &token,
        document_id,
        json!([{ "field_id": amount, "value": "12.5" }]),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(error["code"], "METADATA_INVALID_VALUE");
    let (status, error) = set_metadata(
        &ctx,
        &token,
        document_id,
        json!([{ "field_id": currency, "value": "GBP" }]),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(error["code"], "METADATA_INVALID_VALUE");

    let other_document = create_document(&ctx, user_id).await;
    let (status, error) = set_metadata(
        &ctx,
        &token,
        other_document,
        json!([{ "field_id": amount, "value": 12.5 }]),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(error["code"], "METADATA_FIELD_NOT_APPLICABLE");
    let (status, error) = set_metadata(
        &ctx,
        &token,
        other_document,
        json!([{ "field_id": supplier, "value": "A" }, { "field_id": supplier, "value": "B" }]),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(error["code"], "METADATA_DUPLICATE_FIELD_VALUE");

    // Removing the label hides its fields and values; reattaching restores the stored values.
    set_labels(&ctx, &token, document_id, &[]).await;
    let hidden = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(hidden["fields"].as_array().unwrap().len(), 3);
    assert_eq!(hidden["values"].as_array().unwrap().len(), 3);
    assert!(!values_by_field(&hidden).contains_key(&amount.to_string()));
    set_labels(&ctx, &token, document_id, &[invoice_label]).await;
    let visible = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(visible["fields"].as_array().unwrap().len(), 6);
    assert_eq!(visible["values"].as_array().unwrap().len(), 6);

    // A save replaces the complete set and clears values not listed.
    let (status, cleared) = set_metadata(
        &ctx,
        &token,
        document_id,
        json!([{ "field_id": supplier, "value": "ACME SL" }]),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{cleared}");
    assert_eq!(cleared["values"].as_array().unwrap().len(), 1);

    // Other users cannot read or change these fields, nor attach a field to a foreign label.
    let (_, other_token) = create_user_and_token(&ctx).await;
    for (method, uri, body) in [
        ("GET", format!("/api/metadata/fields/{supplier}"), None),
        (
            "PUT",
            format!("/api/metadata/fields/{supplier}"),
            Some(json!({ "name": "Robado" })),
        ),
        ("DELETE", format!("/api/metadata/fields/{supplier}"), None),
    ] {
        let (status, error) = call(&ctx, method, &uri, body, Some(&other_token)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}: {error}");
        assert_eq!(error["code"], "METADATA_FIELD_NOT_FOUND");
    }
    let (status, error) = call(
        &ctx,
        "POST",
        "/api/metadata/fields",
        Some(json!({ "label_id": invoice_label, "name": "Robado", "field_type": "text" })),
        Some(&other_token),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{error}");
    assert_eq!(error["code"], "METADATA_LABEL_NOT_FOUND");
    let (status, error) = set_metadata(
        &ctx,
        &other_token,
        document_id,
        json!([{ "field_id": supplier, "value": "Robado" }]),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{error}");
    assert_eq!(error["code"], "METADATA_DOCUMENT_NOT_FOUND");

    // Administrators read the metadata but cannot edit it.
    let admin = ctx.auth_helper().create_admin_user().await;
    let admin_token = ctx
        .auth_helper()
        .login_user(&admin.username, &admin.password)
        .await;
    let (status, metadata) = call(
        &ctx,
        "GET",
        &format!("/api/metadata/documents/{document_id}"),
        None,
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{metadata}");
    let (status, error) = set_metadata(&ctx, &admin_token, document_id, json!([])).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{error}");
    assert_eq!(error["code"], "METADATA_DOCUMENT_NOT_FOUND");

    // Public shared links expose no custom metadata values.
    let (status, link) = call(
        &ctx,
        "POST",
        "/api/shared/links",
        Some(json!({ "document_id": document_id })),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{link}");
    let share_token = link["token"].as_str().unwrap();
    let (status, shared) = call(
        &ctx,
        "GET",
        &format!("/api/public/shared/{share_token}"),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{shared}");
    let text = shared.to_string();
    assert!(!text.contains("document_type"));
    assert!(!text.contains("B12345678"));
    assert!(!text.contains("ACME"));

    // Deleting the label cascades its fields and values; deleting a field removes its values.
    let (status, _) = call(
        &ctx,
        "DELETE",
        &format!("/api/labels/{invoice_label}"),
        None,
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let metadata = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(metadata["fields"].as_array().unwrap().len(), 3);
    assert_eq!(metadata["values"].as_array().unwrap().len(), 1);
    assert_eq!(metadata["values"][0]["field_id"], json!(supplier));
    let label_fields: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM metadata_fields WHERE label_id = $1")
            .bind(invoice_label)
            .fetch_one(&ctx.state().db.pool)
            .await
            .unwrap();
    assert_eq!(label_fields, 0);

    let (status, _) = call(
        &ctx,
        "DELETE",
        &format!("/api/metadata/fields/{supplier}"),
        None,
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let metadata = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(metadata["fields"].as_array().unwrap().len(), 2);
    assert_eq!(metadata["values"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn duplicate_field_names_and_user_limits_are_enforced() {
    let ctx = TestContext::new().await;
    let (_, token) = create_user_and_token(&ctx).await;
    let label = create_label(&ctx, &token, "Factura").await;

    let general = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let (status, error) = call(
        &ctx,
        "POST",
        "/api/metadata/fields",
        Some(json!({ "name": "Proveedor", "field_type": "text" })),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["code"], "METADATA_DUPLICATE_FIELD_NAME");

    // The same name is allowed in a label's scope, but not twice in that scope.
    let label_field = create_field(&ctx, &token, Some(label), "Proveedor", "text", None).await;
    let (status, error) = call(
        &ctx,
        "POST",
        "/api/metadata/fields",
        Some(json!({ "label_id": label, "name": "Proveedor", "field_type": "text" })),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["code"], "METADATA_DUPLICATE_FIELD_NAME");

    // Renaming within a scope into an existing name conflicts.
    let (status, response) = call(
        &ctx,
        "PUT",
        &format!("/api/metadata/fields/{general}"),
        Some(json!({ "name": "NIF" })),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    let (status, response) = call(
        &ctx,
        "PUT",
        &format!("/api/metadata/fields/{label_field}"),
        Some(json!({ "name": "NIF" })),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    let importer = create_field(&ctx, &token, Some(label), "Importe", "number", None).await;
    let (status, error) = call(
        &ctx,
        "PUT",
        &format!("/api/metadata/fields/{importer}"),
        Some(json!({ "name": "NIF" })),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["code"], "METADATA_DUPLICATE_FIELD_NAME");

    // Concurrent creates at one below the limit only let one through, then the next is refused.
    let (limit_user_id, limit_token) = create_user_and_token(&ctx).await;
    sqlx::query(
        "INSERT INTO metadata_fields (user_id, name, field_type) \
         SELECT $1, 'Campo ' || g, 'text' FROM generate_series(1, 199) g",
    )
    .bind(limit_user_id)
    .execute(&ctx.state().db.pool)
    .await
    .unwrap();
    let ((first_status, first_body), (second_status, second_body)) = tokio::join!(
        call(
            &ctx,
            "POST",
            "/api/metadata/fields",
            Some(json!({ "name": "Uno", "field_type": "text" })),
            Some(&limit_token),
        ),
        call(
            &ctx,
            "POST",
            "/api/metadata/fields",
            Some(json!({ "name": "Dos", "field_type": "text" })),
            Some(&limit_token),
        )
    );
    let (created_status, conflict_status, conflict_body) = if first_status == StatusCode::CREATED {
        (first_status, second_status, &second_body)
    } else {
        (second_status, first_status, &first_body)
    };
    assert_eq!(
        created_status,
        StatusCode::CREATED,
        "{first_body} {second_body}"
    );
    assert_eq!(conflict_status, StatusCode::CONFLICT, "{conflict_body}");
    assert_eq!(conflict_body["code"], "METADATA_MAX_FIELDS_REACHED");
    let limit_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM metadata_fields WHERE user_id = $1")
            .bind(limit_user_id)
            .fetch_one(&ctx.state().db.pool)
            .await
            .unwrap();
    assert_eq!(limit_count, 200);

    let (status, error) = call(
        &ctx,
        "POST",
        "/api/metadata/fields",
        Some(json!({ "name": "Uno más", "field_type": "text" })),
        Some(&limit_token),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["code"], "METADATA_MAX_FIELDS_REACHED");
}

#[tokio::test]
async fn metadata_filters_narrow_lists_searches_and_facets() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let first = create_document(&ctx, user_id).await;
    let second = create_document(&ctx, user_id).await;
    let third = create_document(&ctx, user_id).await;

    let invoice = create_label(&ctx, &token, "Factura").await;
    let currency = create_field(
        &ctx,
        &token,
        None,
        "Moneda",
        "select",
        Some(vec!["EUR", "USD"]),
    )
    .await;
    let paid = create_field(&ctx, &token, Some(invoice), "Pagada", "boolean", None).await;
    set_labels(&ctx, &token, first, &[invoice]).await;
    set_labels(&ctx, &token, second, &[invoice]).await;

    for (document, values) in [
        (
            first,
            json!([{ "field_id": currency, "value": "EUR" }, { "field_id": paid, "value": true }]),
        ),
        (
            second,
            json!([{ "field_id": currency, "value": "USD" }, { "field_id": paid, "value": false }]),
        ),
        (third, json!([{ "field_id": currency, "value": "EUR" }])),
    ] {
        let (status, response) = set_metadata(&ctx, &token, document, values).await;
        assert_eq!(status, StatusCode::OK, "{response}");
    }

    let (status, body) = call(
        &ctx,
        "GET",
        &format!("/api/documents?label_ids={invoice}"),
        None,
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(document_ids(&body), sorted(&[first, second]));

    for path in [
        format!("/api/documents?metadata_field_id={currency}&metadata_value=EUR"),
        format!("/api/search?metadata_field_id={currency}&metadata_value=EUR"),
    ] {
        let (status, body) = call(&ctx, "GET", &path, None, Some(&token)).await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        assert_eq!(document_ids(&body), sorted(&[first, third]), "{path}");
    }

    let (status, body) = call(
        &ctx,
        "GET",
        &format!("/api/search?metadata_field_id={paid}&metadata_value=true"),
        None,
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(document_ids(&body), sorted(&[first]));

    // A mismatched type value finds nothing; both metadata parameters are required together.
    let (status, body) = call(
        &ctx,
        "GET",
        &format!("/api/documents?metadata_field_id={paid}&metadata_value=notabool"),
        None,
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(document_ids(&body).is_empty());
    for path in [
        format!("/api/documents?metadata_field_id={currency}"),
        "/api/documents?metadata_value=EUR".to_string(),
        format!("/api/search?metadata_field_id={currency}"),
    ] {
        let (status, body) = call(&ctx, "GET", &path, None, Some(&token)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}: {body}");
    }

    let facet_values = |facets: &Value, field_id: Uuid| -> (Value, Value, HashMap<String, i64>) {
        let facet = facets["metadata_fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|field| field["field_id"] == json!(field_id))
            .expect("facet missing");
        let values = facet["values"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| {
                (
                    item["value"].as_str().unwrap().to_string(),
                    item["count"].as_i64().unwrap(),
                )
            })
            .collect();
        (
            facet["label_id"].clone(),
            facet["label_name"].clone(),
            values,
        )
    };

    let (status, facets) = call(&ctx, "GET", "/api/search/facets", None, Some(&token)).await;
    assert_eq!(status, StatusCode::OK, "{facets}");
    assert!(facets.get("document_types").is_none());
    let (label_id, label_name, values) = facet_values(&facets, currency);
    assert_eq!((label_id, label_name), (Value::Null, Value::Null));
    assert_eq!(values.get("EUR"), Some(&2));
    assert_eq!(values.get("USD"), Some(&1));
    let (label_id, label_name, values) = facet_values(&facets, paid);
    assert_eq!(label_id, json!(invoice));
    assert_eq!(label_name, json!("Factura"));
    assert_eq!(values.get("true"), Some(&1));
    assert_eq!(values.get("false"), Some(&1));

    // Removing the label hides its field values from lists, searches and facets as well.
    set_labels(&ctx, &token, first, &[]).await;
    for path in [
        format!("/api/documents?metadata_field_id={paid}&metadata_value=true"),
        format!("/api/search?metadata_field_id={paid}&metadata_value=true"),
    ] {
        let (status, body) = call(&ctx, "GET", &path, None, Some(&token)).await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        assert!(document_ids(&body).is_empty(), "{path}: {body}");
    }
    let (status, body) = call(
        &ctx,
        "GET",
        &format!("/api/documents?metadata_field_id={paid}&metadata_value=false"),
        None,
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(document_ids(&body), sorted(&[second]));

    let (status, facets) = call(&ctx, "GET", "/api/search/facets", None, Some(&token)).await;
    assert_eq!(status, StatusCode::OK, "{facets}");
    let (_, _, values) = facet_values(&facets, paid);
    assert_eq!(values.get("true"), None);
    assert_eq!(values.get("false"), Some(&1));
}

#[tokio::test]
async fn mcp_metadata_tools_list_read_and_replace_values() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let label = create_label(&ctx, &token, "Factura").await;
    let currency = create_field(
        &ctx,
        &token,
        None,
        "Moneda",
        "select",
        Some(vec!["EUR", "USD"]),
    )
    .await;
    let paid = create_field(&ctx, &token, Some(label), "Pagada", "boolean", None).await;
    set_labels(&ctx, &token, document_id, &[label]).await;

    let schema = ctx
        .mcp_call_tool(&token, "list_metadata_schema", json!({}))
        .await;
    assert_eq!(schema["isError"], json!(false), "{schema}");
    let text = schema["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("Factura"), "{schema}");
    assert!(text.contains("applies to label Factura"), "{schema}");
    assert!(text.contains("applies to all documents"), "{schema}");

    let set = ctx
        .mcp_call_tool(
            &token,
            "set_document_metadata",
            json!({
                "document_id": document_id,
                "values": [
                    { "field_id": currency, "value": "EUR" },
                    { "field_id": paid, "value": true }
                ]
            }),
        )
        .await;
    assert_eq!(set["isError"], json!(false), "{set}");
    assert_eq!(
        set["structuredContent"]["values"].as_array().unwrap().len(),
        2
    );

    let get = ctx
        .mcp_call_tool(
            &token,
            "get_document_metadata",
            json!({ "document_id": document_id }),
        )
        .await;
    assert_eq!(get["isError"], json!(false), "{get}");
    assert!(get["structuredContent"].get("document_type").is_none());

    // Invalid value and inapplicable label field are tool errors.
    let bad_value = ctx
        .mcp_call_tool(
            &token,
            "set_document_metadata",
            json!({ "document_id": document_id, "values": [{ "field_id": currency, "value": "GBP" }] }),
        )
        .await;
    assert_eq!(bad_value["isError"], json!(true), "{bad_value}");
    set_labels(&ctx, &token, document_id, &[]).await;
    let not_applicable = ctx
        .mcp_call_tool(
            &token,
            "set_document_metadata",
            json!({ "document_id": document_id, "values": [{ "field_id": paid, "value": true }] }),
        )
        .await;
    assert_eq!(not_applicable["isError"], json!(true), "{not_applicable}");
    set_labels(&ctx, &token, document_id, &[label]).await;

    // MCP list and search accept metadata filters.
    for (tool, args) in [
        (
            "list_documents",
            json!({ "metadata_field_id": currency, "metadata_value": "EUR" }),
        ),
        (
            "search_documents",
            json!({ "query": "", "metadata_field_id": currency, "metadata_value": "EUR" }),
        ),
    ] {
        let result = ctx.mcp_call_tool(&token, tool, args).await;
        assert_eq!(result["isError"], json!(false), "{tool}: {result}");
        assert_eq!(
            document_ids(&result["structuredContent"]),
            vec![document_id.to_string()],
            "{tool}: {result}"
        );
    }

    let (_, other_token) = create_user_and_token(&ctx).await;
    let foreign = ctx
        .mcp_call_tool(
            &other_token,
            "set_document_metadata",
            json!({ "document_id": document_id, "values": [] }),
        )
        .await;
    assert_eq!(foreign["isError"], json!(true), "{foreign}");

    let admin = ctx.auth_helper().create_admin_user().await;
    let admin_token = ctx
        .auth_helper()
        .login_user(&admin.username, &admin.password)
        .await;
    let admin_read = ctx
        .mcp_call_tool(
            &admin_token,
            "get_document_metadata",
            json!({ "document_id": document_id }),
        )
        .await;
    assert_eq!(admin_read["isError"], json!(false), "{admin_read}");
}

#[tokio::test]
async fn saving_metadata_keeps_values_hidden_by_a_removed_label() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let invoice = create_label(&ctx, &token, "Factura").await;
    let supplier = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let amount = create_field(&ctx, &token, Some(invoice), "Importe", "number", None).await;

    set_labels(&ctx, &token, document_id, &[invoice]).await;
    let both = json!([
        { "field_id": supplier, "value": "ACME" },
        { "field_id": amount, "value": 12.5 }
    ]);
    let (status, saved) = set_metadata(&ctx, &token, document_id, both).await;
    assert_eq!(status, StatusCode::OK, "{saved}");

    // While the label is off the caller cannot see the amount, so a save must not drop it.
    set_labels(&ctx, &token, document_id, &[]).await;
    let visible = json!([{ "field_id": supplier, "value": "ACME SL" }]);
    let (status, saved) = set_metadata(&ctx, &token, document_id, visible).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["values"].as_array().unwrap().len(), 1);

    set_labels(&ctx, &token, document_id, &[invoice]).await;
    let restored = values_by_field(&document_metadata(&ctx, &token, document_id).await);
    assert_eq!(restored.get(&supplier.to_string()), Some(&json!("ACME SL")));
    assert_eq!(restored.get(&amount.to_string()), Some(&json!(12.5)));

    // With the label back on, leaving the amount out clears it as documented.
    let (status, saved) = set_metadata(&ctx, &token, document_id, json!([])).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["values"], json!([]));
}

#[tokio::test]
async fn the_longest_text_value_is_stored_and_filterable_in_any_script() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let notes = create_field(&ctx, &token, None, "Notas", "text", None).await;

    // 2000 varied three-byte characters: 6000 bytes that barely compress.
    let mut state = 7u32;
    let text: String = (0..2000)
        .map(|_| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            char::from_u32(0x4E00 + (state >> 16) % 20_000).unwrap()
        })
        .collect();
    let values = json!([{ "field_id": notes, "value": text }]);
    let (status, saved) = set_metadata(&ctx, &token, document_id, values).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["values"][0]["value"], json!(text));

    let filters = readur::models::DocumentFilters {
        metadata_field_id: Some(notes),
        metadata_value: Some(text),
        ..Default::default()
    };
    assert!(filters.validate().is_ok());
    let found = ctx
        .state()
        .db
        .count_documents_filtered(user_id, readur::models::UserRole::User, &filters)
        .await
        .unwrap();
    assert_eq!(found, 1);
}

#[tokio::test]
async fn setting_metadata_leaves_the_document_timestamp_alone() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let supplier = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let updated_at = || async {
        sqlx::query_scalar::<_, chrono::DateTime<chrono::Utc>>(
            "SELECT updated_at FROM documents WHERE id = $1",
        )
        .bind(document_id)
        .fetch_one(&ctx.state().db.pool)
        .await
        .unwrap()
    };

    // OCR monitoring reads documents.updated_at, so like label edits this must not move it.
    let before = updated_at().await;
    let values = json!([{ "field_id": supplier, "value": "ACME" }]);
    let (status, saved) = set_metadata(&ctx, &token, document_id, values).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(updated_at().await, before);
}

#[tokio::test]
async fn options_the_settings_dialog_cannot_round_trip_are_rejected() {
    let ctx = TestContext::new().await;
    let (_, token) = create_user_and_token(&ctx).await;
    for option in [" EUR", "EUR ", "EUR\nUSD", "EUR\rUSD"] {
        let (status, error) = call(
            &ctx,
            "POST",
            "/api/metadata/fields",
            Some(json!({ "name": "Moneda", "field_type": "select", "options": [option] })),
            Some(&token),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{option:?}: {error}");
        assert_eq!(error["code"], "METADATA_INVALID_OPTIONS");
    }
}
