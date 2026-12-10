//! Shared links: a password-protected link reveals nothing about its document
//! until the password is checked, and degenerate links cannot be created.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{json, Value};
use tower::ServiceExt;

use readur::models::Document;
use readur::test_utils::TestContext;

const PASSWORD: &str = "open-sesame";

async fn send(
    ctx: &TestContext,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        builder = builder.header("Authorization", format!("Bearer {t}"));
    }
    let body = match body {
        Some(v) => {
            builder = builder.header("Content-Type", "application/json");
            Body::from(serde_json::to_vec(&v).unwrap())
        }
        None => Body::empty(),
    };
    let response = ctx
        .app()
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

/// A logged-in user with one document whose file exists on disk.
async fn user_with_document(ctx: &TestContext, dir: &tempfile::TempDir) -> (String, Document) {
    let helper = ctx.auth_helper();
    let mut user = helper.create_test_user().await;
    let token = user.login(&helper).await.unwrap().to_string();
    let user_id = uuid::Uuid::parse_str(&user.id()).unwrap();

    let file_path = dir.path().join("contract.pdf");
    std::fs::write(&file_path, b"%PDF-1.4 test").unwrap();
    let mut document = readur::test_utils::document_helpers::create_test_document(user_id);
    document.file_path = file_path.to_string_lossy().into_owned();
    document.original_filename = "contract.pdf".to_string();
    document.mime_type = "application/pdf".to_string();
    let document = ctx.state().db.create_document(document).await.unwrap();
    (token, document)
}

async fn create_link(ctx: &TestContext, jwt: &str, body: Value) -> (StatusCode, Value) {
    send(ctx, "POST", "/api/shared/links", Some(jwt), Some(body)).await
}

async fn link_token(ctx: &TestContext, jwt: &str, body: Value) -> String {
    let (status, link) = create_link(ctx, jwt, body).await;
    assert_eq!(status, StatusCode::CREATED, "{link}");
    link["token"].as_str().unwrap().to_string()
}

const DOCUMENT_FIELDS: [&str; 5] = [
    "filename",
    "original_filename",
    "file_size",
    "mime_type",
    "created_at",
];

#[tokio::test]
async fn protected_link_metadata_hides_document_fields() {
    let ctx = TestContext::new().await;
    let dir = tempfile::tempdir().unwrap();
    let (jwt, document) = user_with_document(&ctx, &dir).await;
    let token = link_token(
        &ctx,
        &jwt,
        json!({"document_id": document.id, "password": PASSWORD}),
    )
    .await;

    let (status, body) = send(
        &ctx,
        "GET",
        &format!("/api/public/shared/{token}"),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["requires_password"], json!(true));
    for field in DOCUMENT_FIELDS {
        assert!(
            body.get(field).is_none(),
            "{field} leaked before unlock: {body}"
        );
    }
    let _ = ctx.cleanup_and_close().await;
}

#[tokio::test]
async fn protected_link_verify_returns_metadata() {
    let ctx = TestContext::new().await;
    let dir = tempfile::tempdir().unwrap();
    let (jwt, document) = user_with_document(&ctx, &dir).await;
    let token = link_token(
        &ctx,
        &jwt,
        json!({"document_id": document.id, "password": PASSWORD}),
    )
    .await;
    let verify = format!("/api/public/shared/{token}/verify");

    let (status, body) = send(
        &ctx,
        "POST",
        &verify,
        None,
        Some(json!({"password": "wrong"})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["code"], json!("SHARED_LINK_INVALID_PASSWORD"));
    assert!(body.get("filename").is_none(), "{body}");

    let (status, body) = send(
        &ctx,
        "POST",
        &verify,
        None,
        Some(json!({"password": PASSWORD})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["original_filename"], json!("contract.pdf"));
    assert_eq!(body["mime_type"], json!("application/pdf"));
    assert_eq!(body["requires_password"], json!(true));
    for field in DOCUMENT_FIELDS {
        assert!(
            body.get(field).is_some(),
            "{field} missing after unlock: {body}"
        );
    }
    // Only the document's details: nothing about the link itself.
    for internal in [
        "password_hash",
        "token",
        "max_views",
        "view_count",
        "expires_at",
        "document_id",
        "created_by",
        "file_path",
        "id",
    ] {
        assert!(body.get(internal).is_none(), "{internal} leaked: {body}");
    }
    let keys: Vec<&String> = body.as_object().unwrap().keys().collect();
    assert_eq!(keys.len(), DOCUMENT_FIELDS.len() + 1, "{body}");

    // The page then views the file with the same password.
    let (status, _) = send(
        &ctx,
        "POST",
        &format!("/api/public/shared/{token}/view"),
        None,
        Some(json!({"password": PASSWORD})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send(
        &ctx,
        "POST",
        &format!("/api/public/shared/{token}/download"),
        None,
        Some(json!({"password": null})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let _ = ctx.cleanup_and_close().await;
}

#[tokio::test]
async fn unprotected_link_metadata_unchanged() {
    let ctx = TestContext::new().await;
    let dir = tempfile::tempdir().unwrap();
    let (jwt, document) = user_with_document(&ctx, &dir).await;
    let token = link_token(&ctx, &jwt, json!({"document_id": document.id})).await;

    let (status, body) = send(
        &ctx,
        "GET",
        &format!("/api/public/shared/{token}"),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["requires_password"], json!(false));
    assert_eq!(body["original_filename"], json!("contract.pdf"));
    for field in DOCUMENT_FIELDS {
        assert!(body.get(field).is_some(), "{field} missing: {body}");
    }
    let _ = ctx.cleanup_and_close().await;
}

#[tokio::test]
async fn create_link_rejects_degenerate_values() {
    let ctx = TestContext::new().await;
    let dir = tempfile::tempdir().unwrap();
    let (jwt, document) = user_with_document(&ctx, &dir).await;
    let an_hour_ago = (chrono::Utc::now() - chrono::Duration::hours(1)).to_rfc3339();

    for body in [
        json!({"document_id": document.id, "password": ""}),
        json!({"document_id": document.id, "password": "   "}),
        json!({"document_id": document.id, "max_views": 0}),
        json!({"document_id": document.id, "max_views": -1}),
        json!({"document_id": document.id, "expires_at": an_hour_ago}),
    ] {
        let (status, response) = create_link(&ctx, &jwt, body.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body} -> {response}");
        assert_eq!(
            response["code"],
            json!("SHARED_LINK_INVALID_REQUEST"),
            "{response}"
        );
    }

    let in_a_day = (chrono::Utc::now() + chrono::Duration::days(1)).to_rfc3339();
    let (status, response) = create_link(
        &ctx,
        &jwt,
        json!({"document_id": document.id, "password": PASSWORD, "max_views": 1, "expires_at": in_a_day}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{response}");
    let _ = ctx.cleanup_and_close().await;
}
