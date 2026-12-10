//! Source names and configurations are checked by the server on create and
//! update, with the same rules as the source form, and configurations are
//! stored without keys their type does not define.

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use readur::test_utils::TestContext;
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

async fn send(
    ctx: &TestContext,
    token: &str,
    method: &str,
    uri: &str,
    body: Option<&Value>,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/json")
        .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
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

async fn user_token(ctx: &TestContext) -> (Uuid, String) {
    let helper = ctx.auth_helper();
    let mut user = helper.create_test_user().await;
    let token = user.login(&helper).await.unwrap().to_string();
    (user.user_response.id, token)
}

fn webdav_config() -> Value {
    json!({
        "server_url": "https://192.168.1.20/remote.php/dav",
        "username": "alice",
        "password": "secret",
        "watch_folders": ["/Documents"],
        "file_extensions": ["pdf"],
        "auto_sync": true,
        "sync_interval_minutes": 60,
        "server_type": "nextcloud"
    })
}

fn webdav_source(name: &str) -> Value {
    json!({ "name": name, "source_type": "webdav", "enabled": false, "config": webdav_config() })
}

async fn create(ctx: &TestContext, token: &str, body: &Value) -> (StatusCode, Value) {
    send(ctx, token, "POST", "/api/sources", Some(body)).await
}

async fn stored(ctx: &TestContext, id: &str) -> (String, Value) {
    sqlx::query_as("SELECT name, config FROM sources WHERE id = $1")
        .bind(id.parse::<Uuid>().unwrap())
        .fetch_one(ctx.state.db.get_pool())
        .await
        .unwrap()
}

#[tokio::test]
async fn create_source_rejects_blank_and_long_name() {
    let ctx = TestContext::new().await;
    let (_, token) = user_token(&ctx).await;

    for name in [String::new(), "   ".to_string(), "n".repeat(256)] {
        let (status, body) = create(&ctx, &token, &webdav_source(&name)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "name {name:?}: {body}");
    }

    let (status, body) = create(&ctx, &token, &webdav_source("  Nextcloud  ")).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["name"], "Nextcloud");
    let (name, _) = stored(&ctx, body["id"].as_str().unwrap()).await;
    assert_eq!(name, "Nextcloud");
}

#[tokio::test]
async fn create_source_rejects_config_the_form_would_refuse() {
    let ctx = TestContext::new().await;
    let (_, token) = user_token(&ctx).await;

    let mut bad_interval = webdav_source("interval");
    bad_interval["config"]["sync_interval_minutes"] = json!(14);
    let mut bad_server_type = webdav_source("server type");
    bad_server_type["config"]["server_type"] = json!("evil");
    let mut no_username = webdav_source("username");
    no_username["config"]["username"] = json!("");
    for body in [bad_interval, bad_server_type, no_username] {
        let (status, response) = create(&ctx, &token, &body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}: {response}");
    }
}

#[tokio::test]
async fn update_source_rejects_interval_1() {
    let ctx = TestContext::new().await;
    let (_, token) = user_token(&ctx).await;
    let (status, body) = create(&ctx, &token, &webdav_source("Nextcloud")).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let id = body["id"].as_str().unwrap().to_string();

    let mut config = webdav_config();
    config["sync_interval_minutes"] = json!(1);
    let (status, body) = send(
        &ctx,
        &token,
        "PUT",
        &format!("/api/sources/{id}"),
        Some(&json!({ "config": config })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (_, config) = stored(&ctx, &id).await;
    assert_eq!(config["sync_interval_minutes"], 60);
}

#[tokio::test]
async fn update_source_rejects_blank_name() {
    let ctx = TestContext::new().await;
    let (_, token) = user_token(&ctx).await;
    let (status, body) = create(&ctx, &token, &webdav_source("Nextcloud")).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let id = body["id"].as_str().unwrap().to_string();

    let (status, body) = send(
        &ctx,
        &token,
        "PUT",
        &format!("/api/sources/{id}"),
        Some(&json!({ "name": "  " })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, body) = send(
        &ctx,
        &token,
        "PUT",
        &format!("/api/sources/{id}"),
        Some(&json!({ "name": " Renamed " })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(stored(&ctx, &id).await.0, "Renamed");
}

/// A row saved before the interval rule existed: auto sync every 5 minutes.
async fn insert_legacy_source(ctx: &TestContext, user_id: Uuid) -> (Uuid, Value) {
    let mut legacy = webdav_config();
    legacy["sync_interval_minutes"] = json!(5);
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO sources (id, user_id, name, source_type, enabled, config, status, created_at, updated_at)
         VALUES ($1, $2, 'legacy', 'webdav', true, $3, 'idle', NOW(), NOW())",
    )
    .bind(id)
    .bind(user_id)
    .bind(&legacy)
    .execute(ctx.state.db.get_pool())
    .await
    .unwrap();
    (id, legacy)
}

#[tokio::test]
async fn update_source_enabled_only_succeeds_with_legacy_interval() {
    let ctx = TestContext::new().await;
    let (user_id, token) = user_token(&ctx).await;
    let (id, legacy) = insert_legacy_source(&ctx, user_id).await;

    let uri = format!("/api/sources/{id}");
    let (status, body) = send(
        &ctx,
        &token,
        "PUT",
        &uri,
        Some(&json!({ "enabled": false })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["enabled"], false);
    assert_eq!(stored(&ctx, &id.to_string()).await.1, legacy);
}

#[tokio::test]
async fn legacy_source_is_listed_and_readable() {
    let ctx = TestContext::new().await;
    let (user_id, token) = user_token(&ctx).await;
    let (id, _) = insert_legacy_source(&ctx, user_id).await;

    let (status, body) = send(&ctx, &token, "GET", "/api/sources", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let listed = body
        .as_array()
        .and_then(|sources| sources.iter().find(|s| s["id"] == id.to_string()))
        .unwrap_or_else(|| panic!("legacy source missing from list: {body}"));
    assert_eq!(listed["config"]["sync_interval_minutes"], 5);

    let (status, body) = send(&ctx, &token, "GET", &format!("/api/sources/{id}"), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["source"]["config"]["sync_interval_minutes"], 5);
}

#[tokio::test]
async fn non_admin_local_folder_requests_are_forbidden_before_validation() {
    let ctx = TestContext::new().await;
    let (_, token) = user_token(&ctx).await;
    let folders: Vec<String> = (0..101).map(|i| format!("/tmp/f{i}")).collect();
    let base = json!({
        "watch_folders": ["/tmp"], "file_extensions": ["pdf"], "auto_sync": true,
        "sync_interval_minutes": 60, "recursive": true, "follow_symlinks": false
    });
    let mut bad_interval = base.clone();
    bad_interval["sync_interval_minutes"] = json!(1);
    let mut too_many = base.clone();
    too_many["watch_folders"] = json!(folders);

    for (name, config) in [
        ("local", &bad_interval),
        ("local", &too_many),
        ("  ", &base),
    ] {
        let body = json!({ "name": name, "source_type": "local_folder", "config": config });
        let (status, response) = create(&ctx, &token, &body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "create {body}: {response}");

        let request = json!({ "source_type": "local_folder", "config": config });
        let (status, response) = send(
            &ctx,
            &token,
            "POST",
            "/api/sources/test/connection",
            Some(&request),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "test {request}: {response}");
    }
}

#[tokio::test]
async fn update_source_name_only_succeeds_with_legacy_interval() {
    let ctx = TestContext::new().await;
    let (user_id, token) = user_token(&ctx).await;
    let (id, legacy) = insert_legacy_source(&ctx, user_id).await;

    let (status, body) = send(
        &ctx,
        &token,
        "PUT",
        &format!("/api/sources/{id}"),
        Some(&json!({ "name": "renamed" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (name, config) = stored(&ctx, &id.to_string()).await;
    assert_eq!(name, "renamed");
    assert_eq!(
        config, legacy,
        "a name-only update leaves the stored config alone"
    );
}

#[tokio::test]
async fn source_config_unknown_keys_are_dropped() {
    let ctx = TestContext::new().await;
    let (_, token) = user_token(&ctx).await;

    let mut source = webdav_source("Nextcloud");
    source["config"]["junk"] = json!("x");
    let (status, body) = create(&ctx, &token, &source).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let id = body["id"].as_str().unwrap().to_string();

    let (status, body) = send(&ctx, &token, "GET", &format!("/api/sources/{id}"), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["source"]["config"].get("junk").is_none(), "{body}");
    assert_eq!(body["source"]["config"]["has_password"], true);
    assert!(body["source"]["config"].get("password").is_none());
    assert!(stored(&ctx, &id).await.1.get("junk").is_none());
}

#[tokio::test]
async fn update_keeps_the_stored_secret_and_drops_unknown_keys() {
    let ctx = TestContext::new().await;
    let (_, token) = user_token(&ctx).await;
    let (status, body) = create(&ctx, &token, &webdav_source("Nextcloud")).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let id = body["id"].as_str().unwrap().to_string();

    // What the edit form sends with a blank password field.
    let mut config = webdav_config();
    config.as_object_mut().unwrap().remove("password");
    config["has_password"] = json!(true);
    config["junk"] = json!("x");
    config["sync_interval_minutes"] = json!(120);
    let (status, body) = send(
        &ctx,
        &token,
        "PUT",
        &format!("/api/sources/{id}"),
        Some(&json!({ "config": config })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["config"]["has_password"], true, "{body}");

    let (_, config) = stored(&ctx, &id).await;
    assert_eq!(config["password"], "secret");
    assert_eq!(config["sync_interval_minutes"], 120);
    assert!(
        config.get("junk").is_none() && config.get("has_password").is_none(),
        "{config}"
    );
}

#[tokio::test]
async fn inline_estimate_and_connection_test_cap_list_sizes() {
    let ctx = TestContext::new().await;
    let (_, token) = user_token(&ctx).await;
    let folders: Vec<String> = (0..101).map(|i| format!("/f{i}")).collect();
    let mut config = webdav_config();
    config["watch_folders"] = json!(folders);

    let (status, body) = send(&ctx, &token, "POST", "/api/sources/estimate", Some(&config)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");

    let request = json!({ "source_type": "webdav", "config": config });
    let (status, body) = send(
        &ctx,
        &token,
        "POST",
        "/api/sources/test/connection",
        Some(&request),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
}
