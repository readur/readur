//! Request helpers shared by the custom metadata tests.
//!
//! Included with `#[path = "support/metadata.rs"] mod support;`.

#![allow(dead_code)]

use std::collections::HashMap;

use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
};
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use readur::test_utils::{document_helpers::create_test_document, TestContext, TestUser};

pub async fn call(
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

async fn login(ctx: &TestContext, user: TestUser) -> (Uuid, String) {
    let token = ctx
        .auth_helper()
        .login_user(&user.username, &user.password)
        .await;
    (user.user_response.id, token)
}

pub async fn create_user_and_token(ctx: &TestContext) -> (Uuid, String) {
    login(ctx, ctx.auth_helper().create_test_user().await).await
}

pub async fn create_admin_and_token(ctx: &TestContext) -> (Uuid, String) {
    login(ctx, ctx.auth_helper().create_admin_user().await).await
}

pub async fn create_document(ctx: &TestContext, user_id: Uuid) -> Uuid {
    let mut document = create_test_document(user_id);
    document.file_hash = Some(format!("{:064x}", Uuid::new_v4().as_u128()));
    ctx.state().db.create_document(document).await.unwrap().id
}

pub async fn create_label(ctx: &TestContext, token: &str, name: &str) -> Uuid {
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

pub async fn set_labels(ctx: &TestContext, token: &str, document_id: Uuid, label_ids: &[Uuid]) {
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

pub async fn create_field(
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

/// Changes the listed values of one document.
pub async fn set_metadata(
    ctx: &TestContext,
    token: &str,
    document_id: Uuid,
    values: Value,
) -> (StatusCode, Value) {
    call(
        ctx,
        "PATCH",
        &format!("/api/metadata/documents/{document_id}"),
        Some(json!({ "values": values })),
        Some(token),
    )
    .await
}

pub async fn document_metadata(ctx: &TestContext, token: &str, document_id: Uuid) -> Value {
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

pub fn values_by_field(metadata: &Value) -> HashMap<String, Value> {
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
