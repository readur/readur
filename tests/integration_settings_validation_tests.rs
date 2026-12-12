//! `PUT /api/settings` checks OCR languages against the installed Tesseract
//! language data, but only for the language fields a request sends.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{json, Value};
use tower::ServiceExt;

use readur::test_utils::TestContext;

async fn send(
    ctx: &TestContext,
    method: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri("/api/settings")
        .header("Authorization", format!("Bearer {token}"));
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
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A new user's id and JWT.
async fn user(ctx: &TestContext) -> (uuid::Uuid, String) {
    let auth = ctx.auth_helper();
    let user = auth.create_test_user().await;
    let token = auth.login_user(&user.username, &user.password).await;
    (user.user_response.id, token)
}

/// Whether Tesseract here has English data. Without it every language is
/// refused, so a rejection would prove nothing about the language check.
fn english_installed() -> bool {
    readur::ocr::health::OcrHealthChecker::new()
        .get_available_languages()
        .is_ok_and(|langs| langs.iter().any(|l| l == "eng"))
}

#[tokio::test]
async fn settings_rejects_uninstalled_language() {
    if !english_installed() {
        eprintln!("SKIPPED settings_rejects_uninstalled_language: Tesseract with 'eng' data is not installed");
        return;
    }
    let ctx = TestContext::new().await;
    let (_, token) = user(&ctx).await;

    // Positive control: an installed language is accepted.
    let (status, body) = send(
        &ctx,
        "PUT",
        &token,
        Some(json!({"preferred_languages": ["eng"], "primary_language": "eng"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, before) = send(&ctx, "GET", &token, None).await;

    let (status, body) = send(
        &ctx,
        "PUT",
        &token,
        Some(json!({"preferred_languages": ["eng", "zzz"], "primary_language": "eng"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");

    let (status, after) = send(&ctx, "GET", &token, None).await;
    assert_eq!(status, StatusCode::OK, "{after}");
    assert_eq!(after["preferred_languages"], before["preferred_languages"]);
    assert_eq!(after["primary_language"], before["primary_language"]);
}

#[tokio::test]
async fn settings_update_without_language_fields_succeeds_with_legacy_language() {
    let ctx = TestContext::new().await;
    let (user_id, token) = user(&ctx).await;
    sqlx::query(
        "INSERT INTO settings (user_id, ocr_language) VALUES ($1, 'zzz')
         ON CONFLICT (user_id) DO UPDATE SET ocr_language = 'zzz'",
    )
    .bind(user_id)
    .execute(ctx.state().db.get_pool())
    .await
    .unwrap();

    let (status, body) = send(
        &ctx,
        "PUT",
        &token,
        Some(json!({"ocr_timeout_seconds": 60})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["ocr_timeout_seconds"], 60);
    assert_eq!(body["ocr_language"], "zzz");
}
