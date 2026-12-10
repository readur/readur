//! `POST /api/documents/ocr/retry/bulk` bounds its input and never wipes a
//! document's OCR text unless the document was actually enqueued.

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use readur::models::Document;
use readur::test_utils::{document_helpers, TestContext};

async fn insert(ctx: &TestContext, user_id: Uuid) -> Document {
    let mut document = document_helpers::create_document_with_ocr_error(user_id);
    document.file_hash = Some(Uuid::new_v4().simple().to_string());
    ctx.state()
        .db
        .create_document(document)
        .await
        .expect("failed to insert document")
}

async fn post_bulk(ctx: &TestContext, token: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method("POST")
        .uri("/api/documents/ocr/retry/bulk")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Bearer {token}"))
        .body(Body::from(serde_json::to_vec(&body).unwrap()))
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

async fn set_text(ctx: &TestContext, id: Uuid, text: &str) {
    sqlx::query("UPDATE documents SET ocr_text = $2 WHERE id = $1")
        .bind(id)
        .bind(text)
        .execute(&ctx.state().db.pool)
        .await
        .unwrap();
}

async fn ocr_text(ctx: &TestContext, id: Uuid) -> Option<String> {
    sqlx::query_scalar("SELECT ocr_text FROM documents WHERE id = $1")
        .bind(id)
        .fetch_one(&ctx.state().db.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn bulk_retry_rejects_more_than_1000_ids() {
    let ctx = TestContext::new().await;
    let auth = ctx.auth_helper();
    let user = auth.create_test_user().await;
    let token = auth.login_user(&user.username, &user.password).await;

    let ids: Vec<Uuid> = (0..1001).map(|_| Uuid::new_v4()).collect();
    let (status, _) = post_bulk(
        &ctx,
        &token,
        json!({"mode": "specific", "document_ids": ids}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let ids: Vec<Uuid> = (0..1000).map(|_| Uuid::new_v4()).collect();
    let (status, body) = post_bulk(
        &ctx,
        &token,
        json!({"mode": "specific", "document_ids": ids}),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "exactly 1000 ids is allowed: {body}"
    );
}

#[tokio::test]
async fn bulk_retry_filter_limit_is_clamped() {
    let ctx = TestContext::new().await;
    let auth = ctx.auth_helper();
    let user = auth.create_test_user().await;
    let token = auth.login_user(&user.username, &user.password).await;
    for _ in 0..3 {
        insert(&ctx, user.user_response.id).await;
    }

    for limit in [-1, 0, 100_000] {
        let (status, body) = post_bulk(
            &ctx,
            &token,
            json!({"mode": "filter", "filter": {"limit": limit}, "preview_only": true}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "limit {limit}: {body}");
        let matched = body["matched_count"].as_u64().unwrap();
        assert!((1..=1000).contains(&matched), "limit {limit}: {body}");
    }
}

#[tokio::test]
async fn bulk_retry_filter_defaults_to_1000() {
    let ctx = TestContext::new().await;
    let auth = ctx.auth_helper();
    let user = auth.create_test_user().await;
    let token = auth.login_user(&user.username, &user.password).await;
    for _ in 0..3 {
        insert(&ctx, user.user_response.id).await;
    }

    let (status, body) = post_bulk(
        &ctx,
        &token,
        json!({"mode": "filter", "filter": {}, "preview_only": true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["matched_count"], json!(3), "{body}");
}

#[tokio::test]
async fn bulk_retry_does_not_wipe_text_when_not_enqueued() {
    let ctx = TestContext::new().await;
    let auth = ctx.auth_helper();
    let user = auth.create_test_user().await;
    let token = auth.login_user(&user.username, &user.password).await;
    let doc = insert(&ctx, user.user_response.id).await;
    set_text(&ctx, doc.id, "previously extracted text").await;
    let _ = ctx
        .state()
        .queue_service
        .enqueue_document(doc.id, 5, 1)
        .await
        .unwrap();

    let (status, body) = post_bulk(
        &ctx,
        &token,
        json!({"mode": "specific", "document_ids": [doc.id]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["queued_count"], json!(0), "{body}");
    assert_eq!(
        ocr_text(&ctx, doc.id).await.as_deref(),
        Some("previously extracted text")
    );
}

#[tokio::test]
async fn bulk_retry_resets_text_when_enqueued() {
    let ctx = TestContext::new().await;
    let auth = ctx.auth_helper();
    let user = auth.create_test_user().await;
    let token = auth.login_user(&user.username, &user.password).await;
    let doc = insert(&ctx, user.user_response.id).await;
    set_text(&ctx, doc.id, "old text").await;

    let (status, body) = post_bulk(
        &ctx,
        &token,
        json!({"mode": "specific", "document_ids": [doc.id]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["queued_count"], json!(1), "{body}");
    assert_eq!(ocr_text(&ctx, doc.id).await, None);
}
