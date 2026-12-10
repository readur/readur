//! Label writes are checked on the server: colour, icon and lengths, a per-user cap, and database
//! failures never leak their text to the client.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use readur::models::label::MAX_LABELS_PER_USER;
use readur::test_utils::{TestAuthHelper, TestContext};
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

struct Setup {
    ctx: TestContext,
    token: String,
    user_id: Uuid,
}

impl Setup {
    async fn new() -> Self {
        let ctx = TestContext::new().await;
        let auth = TestAuthHelper::new(ctx.app.clone());
        let user = auth.create_test_user().await;
        let token = auth.login_user(&user.username, &user.password).await;
        Self {
            ctx,
            token,
            user_id: user.user_response.id,
        }
    }

    async fn send(&self, method: &str, uri: &str, body: Value) -> (StatusCode, Value, String) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("Authorization", format!("Bearer {}", self.token))
            .header("Content-Type", "application/json")
            .body(Body::from(serde_json::to_vec(&body).unwrap()))
            .unwrap();
        let response = self.ctx.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let text = String::from_utf8_lossy(&bytes).to_string();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
            text,
        )
    }

    async fn create(&self, body: Value) -> (StatusCode, Value, String) {
        self.send("POST", "/api/labels", body).await
    }
}

#[tokio::test]
async fn create_rejects_bad_colour_icon_and_lengths() {
    let s = Setup::new().await;
    let cases = [
        json!({"name": "a", "color": "#zzzzzz"}),
        json!({"name": "a", "color": "#;}</x>"}),
        json!({"name": "a", "icon": "constructor"}),
        json!({"name": "a", "icon": "__proto__"}),
        json!({"name": "a", "icon": ""}),
        json!({"name": "n".repeat(256)}),
        json!({"name": "a", "description": "d".repeat(1001)}),
    ];
    for body in cases {
        let (status, _, text) = s.create(body.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}: {text}");
    }
    let (status, _, text) = s
        .create(json!({"name": "ok", "color": "#A1b2C3", "icon": "user"}))
        .await;
    assert_eq!(status, StatusCode::CREATED, "{text}");
}

#[tokio::test]
async fn update_rejects_bad_icon() {
    let s = Setup::new().await;
    let (_, label, _) = s.create(json!({"name": "a"})).await;
    let uri = format!("/api/labels/{}", label["id"].as_str().unwrap());
    let (status, _, _) = s.send("PUT", &uri, json!({"icon": "toString"})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn update_label_without_icon_keeps_legacy_icon() {
    let s = Setup::new().await;
    let (_, label, _) = s.create(json!({"name": "legacy"})).await;
    let id = label["id"].as_str().unwrap();
    sqlx::query("UPDATE labels SET icon = 'legacy-thing' WHERE id = $1::uuid")
        .bind(id)
        .execute(s.ctx.state.db.get_pool())
        .await
        .unwrap();

    let (status, body, text) = s
        .send("PUT", &format!("/api/labels/{id}"), json!({"name": "n"}))
        .await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert_eq!(body["icon"], "legacy-thing");
}

#[tokio::test]
async fn label_limit_returns_max_reached() {
    let s = Setup::new().await;
    sqlx::query(
        "INSERT INTO labels (user_id, name, color)
         SELECT $1, 'bulk ' || g, '#0969da' FROM generate_series(1, $2::int - (SELECT COUNT(*)::int FROM labels WHERE user_id = $1)) g",
    )
    .bind(s.user_id)
    .bind(MAX_LABELS_PER_USER)
    .execute(s.ctx.state.db.get_pool())
    .await
    .unwrap();

    let (status, body, text) = s.create(json!({"name": "one too many"})).await;
    assert_eq!(status, StatusCode::CONFLICT, "{text}");
    assert_eq!(body["code"], "LABEL_MAX_REACHED", "{text}");
}

#[tokio::test]
async fn label_db_error_is_not_echoed() {
    let s = Setup::new().await;
    sqlx::query("ALTER TABLE labels ADD CONSTRAINT zz_no_red CHECK (color <> '#ff0000')")
        .execute(s.ctx.state.db.get_pool())
        .await
        .unwrap();

    let (status, _, text) = s.create(json!({"name": "red", "color": "#ff0000"})).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{text}");
    for leak in ["sqlx", "constraint", "relation", "zz_no_red"] {
        assert!(!text.contains(leak), "{leak} leaked: {text}");
    }
}

#[tokio::test]
async fn label_update_db_error_is_not_echoed() {
    let s = Setup::new().await;
    let (_, label, _) = s.create(json!({"name": "blue"})).await;
    sqlx::query("ALTER TABLE labels ADD CONSTRAINT zz_no_red CHECK (color <> '#ff0000')")
        .execute(s.ctx.state.db.get_pool())
        .await
        .unwrap();

    let uri = format!("/api/labels/{}", label["id"].as_str().unwrap());
    let (status, _, text) = s.send("PUT", &uri, json!({"color": "#ff0000"})).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{text}");
    for leak in ["sqlx", "constraint", "relation", "zz_no_red"] {
        assert!(!text.contains(leak), "{leak} leaked: {text}");
    }
}

#[tokio::test]
async fn update_with_empty_description_clears_it() {
    let s = Setup::new().await;
    let (_, label, _) = s
        .create(json!({"name": "described", "description": "old words"}))
        .await;
    let uri = format!("/api/labels/{}", label["id"].as_str().unwrap());

    let (status, body, text) = s.send("PUT", &uri, json!({"description": ""})).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert_eq!(body["description"], "");
    let (_, fetched, _) = s.send("GET", &uri, json!({})).await;
    assert_eq!(fetched["description"], "");
}
