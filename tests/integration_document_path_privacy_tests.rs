//! The server-side storage path of a document (`file_path`) is shown to admins only. Every
//! endpoint that returns document metadata sends `file_path: null` to other users, including
//! the document's owner.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use readur::test_utils::TestContext;

const PATH: &str = "/srv/readur/uploads/private.pdf";

async fn get(ctx: &TestContext, uri: &str, token: &str) -> (StatusCode, Value) {
    let request = Request::builder()
        .method("GET")
        .uri(uri)
        .header("Authorization", format!("Bearer {}", token))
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

/// A non-admin owner and an admin: ((owner token, owner id), admin token).
async fn owner_and_admin(ctx: &TestContext) -> ((String, Uuid), String) {
    let auth = ctx.auth_helper();
    let owner = auth.create_test_user().await;
    let owner_token = auth.login_user(&owner.username, &owner.password).await;
    let admin = auth.create_admin_user().await;
    let admin_token = auth.login_user(&admin.username, &admin.password).await;
    ((owner_token, owner.user_response.id), admin_token)
}

/// Inserts a document stored at `PATH` with the given hash and source; returns its id.
async fn seed_document(
    ctx: &TestContext,
    user_id: Uuid,
    file_hash: Option<&str>,
    source_id: Option<Uuid>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO documents (filename, original_filename, file_path, file_size, mime_type,
                                user_id, ocr_status, file_hash, source_id)
         VALUES ('private.pdf', 'private.pdf', $1, 1, 'application/pdf', $2, 'completed', $3, $4)
         RETURNING id",
    )
    .bind(PATH)
    .bind(user_id)
    .bind(file_hash)
    .bind(source_id)
    .fetch_one(ctx.state().db.get_pool())
    .await
    .unwrap()
}

/// Asserts `doc` carries `file_path: null` and the body never names the server path.
fn assert_hidden(doc: &Value, body: &Value) {
    assert_eq!(doc.get("file_path"), Some(&Value::Null), "{body}");
    assert!(!body.to_string().contains("/srv/readur"), "{body}");
}

#[tokio::test]
async fn document_list_and_get_hide_file_path_from_non_admin() {
    let ctx = TestContext::new().await;
    let ((token, user_id), admin_token) = owner_and_admin(&ctx).await;
    let doc = seed_document(&ctx, user_id, None, None).await;
    let get_uri = format!("/api/documents/{doc}");

    let (status, body) = get(&ctx, "/api/documents", &token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_hidden(&body["documents"][0], &body);
    let (status, body) = get(&ctx, &get_uri, &token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_hidden(&body, &body);

    let (status, body) = get(&ctx, &get_uri, &admin_token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["file_path"], json!(PATH), "{body}");
    let (_, body) = get(&ctx, "/api/documents", &admin_token).await;
    let docs = body["documents"].as_array().unwrap();
    assert!(docs.iter().any(|d| d["file_path"] == json!(PATH)), "{body}");

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn duplicates_hide_file_path_from_non_admin() {
    let ctx = TestContext::new().await;
    let ((token, user_id), admin_token) = owner_and_admin(&ctx).await;
    // One user's duplicates exist only as rows from before the per-user unique
    // hash index; drop it in this test's own database to seed such a pair.
    sqlx::query("DROP INDEX idx_documents_user_file_hash")
        .execute(ctx.state().db.get_pool())
        .await
        .unwrap();
    seed_document(&ctx, user_id, Some("dup-hash"), None).await;
    seed_document(&ctx, user_id, Some("dup-hash"), None).await;

    let (status, body) = get(&ctx, "/api/documents/duplicates", &token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let group = body["duplicates"][0].as_array().expect("one group");
    assert_eq!(group.len(), 2, "{body}");
    for doc in group {
        assert_hidden(doc, &body);
    }

    let (status, body) = get(&ctx, "/api/documents/duplicates", &admin_token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["duplicates"][0][0]["file_path"], json!(PATH), "{body}");

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn source_recent_documents_hide_file_path_from_owner() {
    let ctx = TestContext::new().await;
    let ((token, user_id), _) = owner_and_admin(&ctx).await;
    let source_id: Uuid = sqlx::query_scalar(
        "INSERT INTO sources (user_id, name, source_type, config)
         VALUES ($1, 'src', 'local_folder', '{}'::jsonb) RETURNING id",
    )
    .bind(user_id)
    .fetch_one(ctx.state().db.get_pool())
    .await
    .unwrap();
    seed_document(&ctx, user_id, None, Some(source_id)).await;

    let (status, body) = get(&ctx, &format!("/api/sources/{source_id}"), &token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["recent_documents"].as_array().unwrap().len(),
        1,
        "{body}"
    );
    assert_hidden(&body["recent_documents"][0], &body);

    ctx.cleanup_and_close().await.ok();
}
