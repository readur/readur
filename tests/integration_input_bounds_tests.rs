//! Server-side input bounds shared by many endpoints: list pagination is clamped (a negative
//! limit or offset never reaches Postgres), bulk ID arrays and free-text notes are capped,
//! the search timeline validates like search, and the document debug endpoint does not show
//! the server's file path to non-admins.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use readur::test_utils::TestContext;

async fn send(
    ctx: &TestContext,
    method: &str,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("Authorization", format!("Bearer {}", token));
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

async fn get(ctx: &TestContext, uri: &str, token: &str) -> (StatusCode, Value) {
    send(ctx, "GET", uri, token, None).await
}

/// A fresh non-admin user: (token, id).
async fn user(ctx: &TestContext) -> (String, Uuid) {
    let auth = ctx.auth_helper();
    let u = auth.create_test_user().await;
    let token = auth.login_user(&u.username, &u.password).await;
    (token, u.user_response.id)
}

/// Inserts `count` documents for `user_id` with the given OCR status; returns their ids.
async fn seed_documents(ctx: &TestContext, user_id: Uuid, count: i32, ocr: &str) -> Vec<Uuid> {
    sqlx::query_scalar(
        "INSERT INTO documents (filename, original_filename, file_path, file_size, mime_type,
                                user_id, ocr_status)
         SELECT 'f' || g || '.pdf', 'f' || g || '.pdf', '/srv/readur/uploads/f' || g || '.pdf',
                1, 'application/pdf', $1, $3
         FROM generate_series(1, $2) g
         RETURNING id",
    )
    .bind(user_id)
    .bind(count)
    .bind(ocr)
    .fetch_all(ctx.state().db.get_pool())
    .await
    .unwrap()
}

async fn seed_labels(ctx: &TestContext, user_id: Uuid, count: i32) -> Vec<Uuid> {
    sqlx::query_scalar(
        "INSERT INTO labels (user_id, name) SELECT $1, 'bound-' || g
         FROM generate_series(1, $2) g RETURNING id",
    )
    .bind(user_id)
    .bind(count)
    .fetch_all(ctx.state().db.get_pool())
    .await
    .unwrap()
}

async fn seed_sql(ctx: &TestContext, sql: &'static str, user_id: Uuid) {
    sqlx::query(sql)
        .bind(user_id)
        .execute(ctx.state().db.get_pool())
        .await
        .unwrap();
}

fn len(value: &Value) -> usize {
    value.as_array().map(Vec::len).unwrap_or(usize::MAX)
}

/// `?limit=-1&offset=-1` is served (not a 500) and a huge limit returns every seeded row.
async fn assert_page_bounds(
    ctx: &TestContext,
    token: &str,
    path: &str,
    rows: impl Fn(&Value) -> usize,
) {
    let sep = if path.contains('?') { '&' } else { '?' };
    let (status, body) = get(ctx, &format!("{path}{sep}limit=-1&offset=-1"), token).await;
    assert_eq!(status, StatusCode::OK, "{path} negative: {body}");
    assert_eq!(
        rows(&body),
        1,
        "{path} negative limit reads one row: {body}"
    );

    let (status, body) = get(ctx, &format!("{path}{sep}limit=100000000"), token).await;
    assert_eq!(status, StatusCode::OK, "{path} huge: {body}");
    assert_eq!(rows(&body), 3, "{path} huge limit: {body}");
}

#[tokio::test]
async fn document_list_clamps_limit_and_offset() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    seed_documents(&ctx, user_id, 101, "completed").await;

    let (status, body) = get(&ctx, "/api/documents?limit=-1&offset=-1", &token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(len(&body["documents"]), 1, "{body}");

    let (status, body) = get(&ctx, "/api/documents?limit=100000000", &token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(len(&body["documents"]), 100, "capped at 100: {body}");

    let (status, _) = get(&ctx, "/api/documents/duplicates?limit=-1&offset=-1", &token).await;
    assert_eq!(status, StatusCode::OK);

    // The largest offset cannot overflow `offset + limit`.
    for path in ["/api/documents", "/api/documents/duplicates"] {
        let uri = format!("{path}?offset={}", i64::MAX);
        let (status, body) = get(&ctx, &uri, &token).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    }

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn duplicates_report_the_total_number_of_groups() {
    let ctx = TestContext::new().await;
    // A user cannot hold two files with one hash, so the groups span two users and are
    // read by an admin, who sees every user's duplicates.
    for _ in 0..2 {
        let (_, user_id) = user(&ctx).await;
        seed_sql(
            &ctx,
            "INSERT INTO documents (filename, original_filename, file_path, file_size,
                                    mime_type, user_id, file_hash)
             SELECT 'd' || g, 'd' || g, '/p/d' || g, 1, 'text/plain', $1, 'bounds-hash' || g
             FROM generate_series(1, 3) g",
            user_id,
        )
        .await;
    }
    let auth = ctx.auth_helper();
    let admin = auth.create_admin_user().await;
    let token = auth.login_user(&admin.username, &admin.password).await;

    let (status, body) = get(&ctx, "/api/documents/duplicates?limit=1", &token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(len(&body["duplicates"]), 1, "{body}");
    assert_eq!(body["pagination"]["total"], json!(3), "{body}");
    assert_eq!(body["pagination"]["has_more"], json!(true), "{body}");
    assert_eq!(body["statistics"]["total_duplicate_groups"], json!(3));

    let (_, body) = get(&ctx, "/api/documents/duplicates?limit=1&offset=2", &token).await;
    assert_eq!(len(&body["duplicates"]), 1, "{body}");
    assert_eq!(body["pagination"]["has_more"], json!(false), "{body}");

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn other_lists_are_capped_at_200_rows() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    seed_sql(
        &ctx,
        "INSERT INTO notifications (user_id, notification_type, title, message)
         SELECT $1, 'info', 't' || g, 'm' FROM generate_series(1, 201) g",
        user_id,
    )
    .await;

    let (status, body) = get(&ctx, "/api/notifications?limit=100000", &token).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(len(&body), 200);

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn failed_documents_show_the_server_path_to_admins_only() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    seed_sql(
        &ctx,
        "INSERT INTO failed_documents (user_id, filename, file_path, failure_reason,
                                       failure_stage, ingestion_source)
         VALUES ($1, 'f', '/srv/readur/failed/f', 'other', 'ingestion', 'upload')",
        user_id,
    )
    .await;

    let (status, body) = get(&ctx, "/api/documents/failed", &token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(len(&body["documents"]), 1, "{body}");
    assert_eq!(body["documents"][0]["file_path"], Value::Null, "{body}");
    assert!(!body.to_string().contains("/srv/readur"), "{body}");

    let auth = ctx.auth_helper();
    let admin = auth.create_admin_user().await;
    let admin_token = auth.login_user(&admin.username, &admin.password).await;
    let (_, body) = get(&ctx, "/api/documents/failed", &admin_token).await;
    let paths: Vec<&Value> = body["documents"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| &d["file_path"])
        .collect();
    assert!(paths.contains(&&json!("/srv/readur/failed/f")), "{body}");

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn integrity_check_hides_read_errors_from_non_admin() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    let doc = seed_documents(&ctx, user_id, 1, "completed").await[0];
    let uri = format!("/api/documents/{doc}/validate");

    let (status, body) = get(&ctx, &uri, &token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.to_string().contains("Cannot read file"), "{body}");
    assert!(!body.to_string().contains("/srv/readur"), "{body}");

    let auth = ctx.auth_helper();
    let admin = auth.create_admin_user().await;
    let admin_token = auth.login_user(&admin.username, &admin.password).await;
    let (status, body) = get(&ctx, &uri, &admin_token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        body.to_string().contains("/srv/readur"),
        "admin keeps the detail: {body}"
    );

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn failed_document_lists_clamp_limit_and_offset() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    seed_sql(
        &ctx,
        "INSERT INTO failed_documents (user_id, filename, failure_reason, failure_stage,
                                       ingestion_source)
         SELECT $1, 'f' || g, 'other', 'ingestion', 'upload' FROM generate_series(1, 3) g",
        user_id,
    )
    .await;
    seed_documents(&ctx, user_id, 3, "failed").await;

    assert_page_bounds(&ctx, &token, "/api/documents/failed", |b| {
        len(&b["documents"])
    })
    .await;
    assert_page_bounds(&ctx, &token, "/api/documents/failed/ocr", |b| {
        len(&b["documents"])
    })
    .await;

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn ignored_files_list_clamps_limit_and_offset() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    seed_sql(
        &ctx,
        "INSERT INTO ignored_files (file_hash, filename, original_filename, file_path, file_size,
                                    mime_type, ignored_by)
         SELECT 'h' || g, 'f' || g, 'f' || g, '/p/f' || g, 1, 'text/plain', $1
         FROM generate_series(1, 3) g",
        user_id,
    )
    .await;

    assert_page_bounds(&ctx, &token, "/api/ignored/files", |b| {
        len(&b["ignored_files"])
    })
    .await;
    let (_, body) = get(&ctx, "/api/ignored/files?limit=-1&offset=-1", &token).await;
    assert_eq!(
        (body["limit"].clone(), body["offset"].clone()),
        (json!(1), json!(0))
    );

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn notifications_list_clamps_limit_and_offset() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    seed_sql(
        &ctx,
        "INSERT INTO notifications (user_id, notification_type, title, message)
         SELECT $1, 'info', 't' || g, 'm' FROM generate_series(1, 3) g",
        user_id,
    )
    .await;

    assert_page_bounds(&ctx, &token, "/api/notifications", len).await;

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn source_errors_list_clamps_limit_and_offset() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    seed_sql(
        &ctx,
        "INSERT INTO source_scan_failures (user_id, source_type, resource_path)
         SELECT $1, 'webdav', '/dir' || g FROM generate_series(1, 3) g",
        user_id,
    )
    .await;

    assert_page_bounds(&ctx, &token, "/api/source/errors", len).await;

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn webdav_scan_failures_list_takes_limit_and_offset() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    seed_sql(
        &ctx,
        "INSERT INTO source_scan_failures (user_id, source_type, resource_path)
         SELECT $1, 'webdav', '/dir' || g FROM generate_series(1, 3) g",
        user_id,
    )
    .await;
    let path = "/api/webdav/scan/failures";

    assert_page_bounds(&ctx, &token, path, |b| len(&b["failures"])).await;
    let (status, body) = get(&ctx, &format!("{path}?limit=2&offset=2"), &token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(len(&body["failures"]), 1, "{body}");

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn comments_list_treats_a_negative_offset_as_zero() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    let doc = seed_documents(&ctx, user_id, 1, "completed").await[0];
    let path = format!("/api/comments/documents/{doc}/comments");
    for i in 0..3 {
        let (status, _) = send(
            &ctx,
            "POST",
            &path,
            &token,
            Some(json!({"content": format!("c{i}")})),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }

    assert_page_bounds(&ctx, &token, &path, len).await;

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn bulk_id_arrays_are_capped_at_1000() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    let docs = seed_documents(&ctx, user_id, 1001, "completed").await;
    let labels = seed_labels(&ctx, user_id, 1001).await;

    let (status, _) = send(
        &ctx,
        "POST",
        "/api/labels/bulk/documents",
        &token,
        Some(json!({"document_ids": docs, "label_ids": [labels[0]], "mode": "add"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "1001 document ids");

    let (status, _) = send(
        &ctx,
        "PUT",
        &format!("/api/labels/documents/{}", docs[0]),
        &token,
        Some(json!({"label_ids": labels})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "1001 label ids");

    // At the cap both still work.
    let (status, _) = send(
        &ctx,
        "POST",
        "/api/labels/bulk/documents",
        &token,
        Some(json!({"document_ids": docs[..1000], "label_ids": [labels[0]], "mode": "add"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send(
        &ctx,
        "PUT",
        &format!("/api/labels/documents/{}", docs[0]),
        &token,
        Some(json!({"label_ids": labels[..1000]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let ids: Vec<Uuid> = (0..1001).map(|_| Uuid::new_v4()).collect();
    let (status, _) = send(
        &ctx,
        "DELETE",
        "/api/ignored/files/bulk/delete",
        &token,
        Some(json!({"ignored_file_ids": ids})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "1001 ignored file ids");
    let (status, _) = send(
        &ctx,
        "DELETE",
        "/api/ignored/files/bulk/delete",
        &token,
        Some(json!({"ignored_file_ids": ids[..1000]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn failure_notes_and_reasons_are_capped() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    let failure: Uuid = sqlx::query_scalar(
        "INSERT INTO source_scan_failures (user_id, source_type, resource_path)
         VALUES ($1, 'webdav', '/dir') RETURNING id",
    )
    .bind(user_id)
    .fetch_one(ctx.state().db.get_pool())
    .await
    .unwrap();
    let long = "x".repeat(2001);
    let max = "x".repeat(2000);

    let rejected = [
        ("source/errors", "retry", json!({"notes": long})),
        ("source/errors", "exclude", json!({"reason": long})),
        (
            "source/errors",
            "exclude",
            json!({"reason": "r", "notes": long}),
        ),
        (
            "source/errors",
            "exclude",
            json!({"reason": "bad\u{0}byte"}),
        ),
        ("webdav/scan/failures", "retry", json!({"notes": long})),
        (
            "webdav/scan/failures",
            "exclude",
            json!({"notes": long, "permanent": true}),
        ),
    ];
    for (base, action, body) in rejected {
        let uri = format!("/api/{base}/{failure}/{action}");
        let (status, _) = send(&ctx, "POST", &uri, &token, Some(body.clone())).await;
        let shown: String = body.to_string().chars().take(80).collect();
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri} {shown}");
    }

    let accepted = [
        ("source/errors", "retry", json!({"notes": max})),
        ("source/errors", "retry", json!({"notes": "crlf\r\nnotes"})),
        (
            "webdav/scan/failures",
            "retry",
            json!({"notes": "line\nbreak"}),
        ),
        (
            "source/errors",
            "exclude",
            json!({"reason": max, "notes": max}),
        ),
    ];
    for (base, action, body) in accepted {
        let uri = format!("/api/{base}/{failure}/{action}");
        let (status, _) = send(&ctx, "POST", &uri, &token, Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
    }

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn search_timeline_rejects_an_overlong_query() {
    let ctx = TestContext::new().await;
    let (token, _) = user(&ctx).await;

    let uri = format!("/api/search/timeline?query={}", "x".repeat(1001));
    let (status, _) = get(&ctx, &uri, &token).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let uri = format!("/api/search/timeline?query={}", "x".repeat(1000));
    let (status, _) = get(&ctx, &uri, &token).await;
    assert_eq!(status, StatusCode::OK);

    ctx.cleanup_and_close().await.ok();
}

#[tokio::test]
async fn debug_info_hides_file_path_from_non_admin() {
    let ctx = TestContext::new().await;
    let (token, user_id) = user(&ctx).await;
    let doc = seed_documents(&ctx, user_id, 1, "completed").await[0];
    let uri = format!("/api/documents/{doc}/debug");

    let (status, body) = get(&ctx, &uri, &token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body.get("file_path"),
        Some(&Value::Null),
        "owner sees no server path: {body}"
    );
    assert!(!body.to_string().contains("/srv/readur"), "{body}");

    let auth = ctx.auth_helper();
    let admin = auth.create_admin_user().await;
    let admin_token = auth.login_user(&admin.username, &admin.password).await;
    let (status, body) = get(&ctx, &uri, &admin_token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["file_path"], json!("/srv/readur/uploads/f1.pdf"));

    ctx.cleanup_and_close().await.ok();
}
