//! Changing metadata values: `PATCH /api/metadata/documents/{document_id}`,
//! `POST /api/metadata/bulk/documents` and the `set_document_metadata` MCP tool, which share one
//! database function, and its locking against label, field and document deletion. Document deletion's
//! locking against OCR workers is tested here too.

use std::time::Duration;

use axum::http::StatusCode;
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use readur::models::UserRole;
use readur::test_utils::{document_helpers::create_test_document, TestContext};

#[path = "support/metadata.rs"]
mod support;
use support::*;

/// Nothing here waits longer than a lock conflict lasts, so a hang is a failure.
const HANG: Duration = Duration::from_secs(60);

async fn set_metadata_bulk(
    ctx: &TestContext,
    token: &str,
    document_ids: &[Uuid],
    values: Value,
) -> (StatusCode, Value) {
    let body = json!({ "document_ids": document_ids, "values": values });
    let uri = "/api/metadata/bulk/documents";
    call(ctx, "POST", uri, Some(body), Some(token)).await
}

/// Asserts a refused request: its status, its code and that it left `document_id` as it was.
async fn assert_refused(
    ctx: &TestContext,
    token: &str,
    document_id: Uuid,
    before: &Value,
    (status, error): (StatusCode, Value),
    expected: (StatusCode, &str),
) {
    assert_eq!((status, error["code"].as_str().unwrap()), expected);
    assert_eq!(&document_metadata(ctx, token, document_id).await, before);
}

/// Waits until `count` sessions of the test's own database wait for a lock.
async fn wait_for_blocked_sessions(pool: &PgPool, count: i64) {
    for _ in 0..1000 {
        let blocked: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pg_stat_activity \
             WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        if blocked >= count {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("expected {count} sessions to wait for a lock");
}

/// Two new ids, the smaller one first.
fn ordered_ids() -> (Uuid, Uuid) {
    let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
    (a.min(b), a.max(b))
}

#[tokio::test]
async fn only_the_listed_fields_change() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let supplier = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let amount = create_field(&ctx, &token, None, "Importe", "number", None).await;
    let date = create_field(&ctx, &token, None, "Fecha", "date", None).await;
    let created_at = |field_id: Uuid| {
        let pool = ctx.state().db.pool.clone();
        async move {
            sqlx::query_scalar::<_, chrono::DateTime<chrono::Utc>>(
                "SELECT created_at FROM document_metadata WHERE document_id = $1 AND field_id = $2",
            )
            .bind(document_id)
            .bind(field_id)
            .fetch_one(&pool)
            .await
            .unwrap()
        }
    };

    let all = json!([
        { "field_id": supplier, "value": "ACME" },
        { "field_id": amount, "value": 1234.56 },
        { "field_id": date, "value": "2026-07-01" }
    ]);
    let (status, saved) = set_metadata(&ctx, &token, document_id, all).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let supplier_created = created_at(supplier).await;

    let one = json!([{ "field_id": supplier, "value": "ACME SL" }]);
    let (status, saved) = set_metadata(&ctx, &token, document_id, one).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let values = values_by_field(&saved);
    assert_eq!(values[&supplier.to_string()], json!("ACME SL"));
    assert_eq!(values[&amount.to_string()], json!(1234.56));
    assert_eq!(values[&date.to_string()], json!("2026-07-01"));
    assert_eq!(created_at(supplier).await, supplier_created);

    let clear = json!([{ "field_id": amount, "value": null }]);
    let (status, saved) = set_metadata(&ctx, &token, document_id, clear).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let values = values_by_field(&saved);
    assert_eq!(values.len(), 2);
    assert!(!values.contains_key(&amount.to_string()));
}

#[tokio::test]
async fn refused_changes_leave_every_value_alone() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let invoice = create_label(&ctx, &token, "Factura").await;
    let supplier = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let amount = create_field(&ctx, &token, None, "Importe", "number", None).await;
    let paid = create_field(&ctx, &token, Some(invoice), "Pagada", "boolean", None).await;
    let (_, other_token) = create_user_and_token(&ctx).await;
    let foreign = create_field(&ctx, &other_token, None, "Ajeno", "text", None).await;
    let start = json!([
        { "field_id": supplier, "value": "ACME" },
        { "field_id": amount, "value": 10 }
    ]);
    let (status, before) = set_metadata(&ctx, &token, document_id, start).await;
    assert_eq!(status, StatusCode::OK, "{before}");

    let uri = format!("/api/metadata/documents/{document_id}");
    for body in [
        json!({}),
        json!({ "value": [] }),
        json!({ "values": null }),
        json!({ "values": [], "replace": true }),
        json!({ "values": [{ "field_id": supplier }] }),
        json!({ "values": [{ "field_id": supplier, "value": "B", "op": "eq" }] }),
    ] {
        let response = call(&ctx, "PATCH", &uri, Some(body), Some(&token)).await;
        let expected = (StatusCode::UNPROCESSABLE_ENTITY, "UNPROCESSABLE_ENTITY");
        assert_refused(&ctx, &token, document_id, &before, response, expected).await;
    }

    // Each list starts with a change that would be fine on its own.
    let refused = |field_id: Uuid, value: Value| {
        json!([
            { "field_id": supplier, "value": "Other" },
            { "field_id": field_id, "value": value }
        ])
    };
    let bad = StatusCode::BAD_REQUEST;
    let missing = StatusCode::NOT_FOUND;
    for (values, expected) in [
        (
            refused(amount, json!("10")),
            (bad, "METADATA_INVALID_VALUE"),
        ),
        (
            refused(amount, json!(1e15)),
            (bad, "METADATA_INVALID_VALUE"),
        ),
        (
            refused(paid, json!(true)),
            (bad, "METADATA_FIELD_NOT_APPLICABLE"),
        ),
        (
            refused(supplier, Value::Null),
            (bad, "METADATA_DUPLICATE_FIELD_VALUE"),
        ),
        (
            refused(foreign, json!("x")),
            (missing, "METADATA_FIELD_NOT_FOUND"),
        ),
        (
            refused(Uuid::new_v4(), Value::Null),
            (missing, "METADATA_FIELD_NOT_FOUND"),
        ),
    ] {
        let response = set_metadata(&ctx, &token, document_id, values).await;
        assert_refused(&ctx, &token, document_id, &before, response, expected).await;
    }

    // Neither another user nor an administrator can write, or learn that the document exists.
    let (_, admin_token) = create_admin_and_token(&ctx).await;
    let expected = (missing, "METADATA_DOCUMENT_NOT_FOUND");
    for writer in [&other_token, &admin_token] {
        for values in [
            json!([]),
            json!([{ "field_id": supplier, "value": "Other" }]),
        ] {
            let response = set_metadata(&ctx, writer, document_id, values).await;
            assert_refused(&ctx, &token, document_id, &before, response, expected).await;
        }
    }
    let response = set_metadata(&ctx, &token, Uuid::new_v4(), json!([])).await;
    assert_refused(&ctx, &token, document_id, &before, response, expected).await;
}

#[tokio::test]
async fn a_refused_value_names_its_field() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let amount = create_field(&ctx, &token, None, "Importe", "number", None).await;
    let wrong_type = json!([{ "field_id": amount, "value": "ten" }]);
    let twice = json!([{ "field_id": amount, "value": 1 }, { "field_id": amount, "value": 2 }]);
    for (values, message) in [
        (
            wrong_type,
            format!("Invalid value for metadata field {amount}: "),
        ),
        (
            twice,
            format!("Metadata field {amount} is listed more than once"),
        ),
    ] {
        for (status, error) in [
            set_metadata(&ctx, &token, document_id, values.clone()).await,
            set_metadata_bulk(&ctx, &token, &[document_id], values).await,
        ] {
            assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
            let text = error["error"].as_str().unwrap();
            assert!(text.starts_with(&message), "{text}");
        }
    }
}

#[tokio::test]
async fn a_hidden_value_can_be_cleared_but_not_set() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let invoice = create_label(&ctx, &token, "Factura").await;
    let amount = create_field(&ctx, &token, Some(invoice), "Importe", "number", None).await;

    set_labels(&ctx, &token, document_id, &[invoice]).await;
    let value = |value: Value| json!([{ "field_id": amount, "value": value }]);
    let (status, saved) = set_metadata(&ctx, &token, document_id, value(json!(5))).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    set_labels(&ctx, &token, document_id, &[]).await;

    let (status, error) = set_metadata(&ctx, &token, document_id, value(json!(6))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(error["code"], "METADATA_FIELD_NOT_APPLICABLE");
    let (status, saved) = set_metadata(&ctx, &token, document_id, value(Value::Null)).await;
    assert_eq!(status, StatusCode::OK, "{saved}");

    set_labels(&ctx, &token, document_id, &[invoice]).await;
    let metadata = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(metadata["values"], json!([]));
}

#[tokio::test]
async fn bulk_changes_apply_to_every_document_or_none() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let invoice = create_label(&ctx, &token, "Factura").await;
    let supplier = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let paid = create_field(&ctx, &token, Some(invoice), "Pagada", "boolean", None).await;
    let mut documents = Vec::new();
    for _ in 0..3 {
        let document_id = create_document(&ctx, user_id).await;
        set_labels(&ctx, &token, document_id, &[invoice]).await;
        let values = json!([{ "field_id": supplier, "value": "ACME" }]);
        let (status, saved) = set_metadata(&ctx, &token, document_id, values).await;
        assert_eq!(status, StatusCode::OK, "{saved}");
        documents.push(document_id);
    }
    let mark = |value: bool| json!([{ "field_id": paid, "value": value }]);

    // A repeated id counts once, and values not listed stay.
    let repeated = [&documents[..], &documents[..1]].concat();
    let (status, body) = set_metadata_bulk(&ctx, &token, &repeated, mark(true)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body, json!({ "documents_updated": 3 }));
    for document_id in &documents {
        let values = values_by_field(&document_metadata(&ctx, &token, *document_id).await);
        assert_eq!(values[&paid.to_string()], json!(true));
        assert_eq!(values[&supplier.to_string()], json!("ACME"));
    }

    // Empty lists are allowed and change nothing.
    for (ids, values) in [(&documents[..0], mark(false)), (&documents[..], json!([]))] {
        let (status, body) = set_metadata_bulk(&ctx, &token, ids, values).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body, json!({ "documents_updated": 0 }));
    }

    let unlabelled = create_document(&ctx, user_id).await;
    let (other_id, _) = create_user_and_token(&ctx).await;
    let foreign = create_document(&ctx, other_id).await;
    let first = documents[0];
    let before = document_metadata(&ctx, &token, first).await;
    let too_many: Vec<Uuid> = (0..1001).map(|_| first).collect();
    for (ids, expected) in [
        (
            vec![first, unlabelled],
            (StatusCode::BAD_REQUEST, "METADATA_FIELD_NOT_APPLICABLE"),
        ),
        (
            vec![first, foreign],
            (StatusCode::NOT_FOUND, "METADATA_DOCUMENT_NOT_FOUND"),
        ),
        (
            too_many,
            (StatusCode::BAD_REQUEST, "METADATA_TOO_MANY_DOCUMENTS"),
        ),
    ] {
        let response = set_metadata_bulk(&ctx, &token, &ids, mark(false)).await;
        assert_refused(&ctx, &token, first, &before, response, expected).await;
    }
    let (_, error) = set_metadata_bulk(&ctx, &token, &[first, unlabelled], mark(false)).await;
    let message = error["error"].as_str().unwrap();
    assert!(message.contains("'Pagada'"), "{message}");
    assert!(message.contains("without it: 1"), "{message}");
}

#[tokio::test]
async fn an_option_in_use_cannot_be_removed() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let invoice = create_label(&ctx, &token, "Factura").await;
    let options = Some(vec!["EUR", "USD", "GBP"]);
    let currency = create_field(&ctx, &token, Some(invoice), "Moneda", "select", options).await;
    let mut documents = Vec::new();
    for value in ["EUR", "EUR", "EUR", "USD"] {
        let document_id = create_document(&ctx, user_id).await;
        set_labels(&ctx, &token, document_id, &[invoice]).await;
        let values = json!([{ "field_id": currency, "value": value }]);
        let (status, saved) = set_metadata(&ctx, &token, document_id, values).await;
        assert_eq!(status, StatusCode::OK, "{saved}");
        documents.push(document_id);
    }
    set_labels(&ctx, &token, documents[0], &[]).await;

    let uri = format!("/api/metadata/fields/{currency}");
    let keep = |options: Value| Some(json!({ "options": options }));
    let (status, error) = call(&ctx, "PUT", &uri, keep(json!(["USD"])), Some(&token)).await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["code"], "METADATA_OPTION_IN_USE");
    let message = error["error"].as_str().unwrap();
    assert!(message.contains("using them: 3"), "{message}");
    assert!(message.contains("carry the field's label: 1"), "{message}");

    let (status, field) = call(&ctx, "PUT", &uri, keep(json!(["USD", "EUR"])), Some(&token)).await;
    assert_eq!(status, StatusCode::OK, "{field}");
    assert_eq!(field["options"], json!(["USD", "EUR"]));
}

/// Two documents of the user, the one with the smaller id first in the result and last in the table.
async fn create_documents_in_reverse(ctx: &TestContext, user_id: Uuid) -> (Uuid, Uuid) {
    let (low, high) = ordered_ids();
    for document_id in [high, low] {
        let mut document = create_test_document(user_id);
        document.id = document_id;
        document.file_hash = Some(format!("{:064x}", document_id.as_u128()));
        ctx.state().db.create_document(document).await.unwrap();
    }
    (low, high)
}

#[tokio::test]
async fn concurrent_changes_of_different_fields_both_persist() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let supplier = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let amount = create_field(&ctx, &token, None, "Importe", "number", None).await;

    for round in 0..10 {
        let name = format!("ACME {round}");
        let (first, second) = tokio::join!(
            set_metadata(
                &ctx,
                &token,
                document_id,
                json!([{ "field_id": supplier, "value": name }])
            ),
            set_metadata(
                &ctx,
                &token,
                document_id,
                json!([{ "field_id": amount, "value": round }])
            )
        );
        assert_eq!(first.0, StatusCode::OK, "{}", first.1);
        assert_eq!(second.0, StatusCode::OK, "{}", second.1);
        let values = values_by_field(&document_metadata(&ctx, &token, document_id).await);
        assert_eq!(values[&supplier.to_string()], json!(name));
        assert_eq!(values[&amount.to_string()], json!(round));
    }
}

/// A stale form names two fields of a label its document no longer carries while the label is
/// being deleted. The deletion removes the fields in table order, here the higher id first, and
/// is stopped between the two; a save that took the fields in id order without waiting for the
/// label would then hold the one the deletion needs next and wait for the one it already has.
#[tokio::test]
async fn saving_fields_of_a_label_being_deleted_does_not_deadlock() {
    let ctx = TestContext::new().await;
    let pool = &ctx.state().db.pool;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let label = create_label(&ctx, &token, "Factura").await;
    let (low, high) = ordered_ids();
    for (field_id, name) in [(high, "Primero"), (low, "Segundo")] {
        sqlx::query(
            "INSERT INTO metadata_fields (id, user_id, label_id, name, field_type) \
             VALUES ($1, $2, $3, $4, 'text')",
        )
        .bind(field_id)
        .bind(user_id)
        .bind(label)
        .bind(name)
        .execute(pool)
        .await
        .unwrap();
    }

    let scenario = async {
        let mut blocker = pool.begin().await.unwrap();
        sqlx::query("SELECT 1 FROM metadata_fields WHERE id = $1 FOR KEY SHARE")
            .bind(low)
            .execute(&mut *blocker)
            .await
            .unwrap();

        let delete = ctx.state().db.delete_label_for_user(label, user_id);

        let values = json!([
            { "field_id": low, "value": "a" },
            { "field_id": high, "value": "b" }
        ]);
        let save = async {
            wait_for_blocked_sessions(pool, 1).await;
            let still_there = sqlx::query(
                "SELECT 1 FROM metadata_fields WHERE id = $1 FOR KEY SHARE SKIP LOCKED",
            )
            .bind(high)
            .fetch_optional(pool)
            .await
            .unwrap();
            assert!(
                still_there.is_none(),
                "the deletion has not reached a field"
            );
            set_metadata(&ctx, &token, document_id, values).await
        };
        let release = async {
            wait_for_blocked_sessions(pool, 2).await;
            blocker.commit().await.unwrap();
        };
        let (deleted, saved, ()) = tokio::join!(delete, save, release);
        (deleted, saved)
    };
    let (deleted, (status, error)) = tokio::time::timeout(HANG, scenario)
        .await
        .expect("the sessions hang");
    assert!(deleted.expect("no deadlock"), "the label is deleted");
    assert_eq!(status, StatusCode::NOT_FOUND, "{error}");
    assert_eq!(error["code"], "METADATA_FIELD_NOT_FOUND");
}

#[tokio::test]
async fn saves_racing_label_removal_and_deletion_never_fail_internally() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let documents = [document_id];
    let supplier = create_field(&ctx, &token, None, "Proveedor", "text", None).await;

    let rounds = async {
        for round in 0..20 {
            let label = create_label(&ctx, &token, &format!("Factura {round}")).await;
            let first = create_field(&ctx, &token, Some(label), "Importe", "number", None).await;
            let second = create_field(&ctx, &token, Some(label), "Pagada", "boolean", None).await;
            set_labels(&ctx, &token, document_id, &[label]).await;

            let values = json!([
                { "field_id": supplier, "value": format!("ACME {round}") },
                { "field_id": first, "value": round },
                { "field_id": second, "value": true }
            ]);
            let assignment = format!("/api/labels/documents/{document_id}/labels/{label}");
            let definition = format!("/api/labels/{label}");
            let (saved, bulk, removed, deleted) = tokio::join!(
                set_metadata(&ctx, &token, document_id, values.clone()),
                set_metadata_bulk(&ctx, &token, &documents, values),
                call(&ctx, "DELETE", &assignment, None, Some(&token)),
                call(&ctx, "DELETE", &definition, None, Some(&token)),
            );
            for (status, body) in [saved, bulk] {
                assert!(
                    [
                        StatusCode::OK,
                        StatusCode::BAD_REQUEST,
                        StatusCode::NOT_FOUND
                    ]
                    .contains(&status),
                    "round {round}: {status} {body}"
                );
            }
            assert!(!removed.0.is_server_error(), "round {round}: {removed:?}");
            assert_eq!(deleted.0, StatusCode::NO_CONTENT, "round {round}");
        }
    };
    tokio::time::timeout(HANG, rounds)
        .await
        .expect("the requests hang");
}

/// The documents are stored with the higher id first, so a deletion in table order would hold
/// that one while waiting for the lower one, which a bulk edit locks first.
#[tokio::test]
async fn bulk_delete_locks_documents_in_the_order_bulk_edits_do() {
    let ctx = TestContext::new().await;
    let db = &ctx.state().db;
    let (user_id, _) = create_user_and_token(&ctx).await;
    let (low, high) = create_documents_in_reverse(&ctx, user_id).await;

    let scenario = async {
        let mut edit = db.pool.begin().await.unwrap();
        let lock = "SELECT 1 FROM documents WHERE id = $1 FOR UPDATE NOWAIT";
        sqlx::query(lock)
            .bind(low)
            .execute(&mut *edit)
            .await
            .unwrap();
        let ids = [high, low];
        let delete = db.bulk_delete_documents(&ids, user_id, UserRole::User, "test");
        let finish_edit = async {
            wait_for_blocked_sessions(&db.pool, 1).await;
            let second = sqlx::query(lock).bind(high).execute(&mut *edit).await;
            edit.rollback().await.unwrap();
            second
        };
        tokio::join!(delete, finish_edit)
    };
    let (deleted, second_lock) = tokio::time::timeout(HANG, scenario)
        .await
        .expect("the sessions hang");
    second_lock.expect("the waiting deletion holds no document yet");
    let (deleted, failed) = deleted.unwrap();
    assert_eq!(deleted.len(), 2);
    assert!(failed.is_empty());
}

/// A worker locks its job, then writes the document. The deletion cascades into the job, so it must
/// wait for the job before it holds the document.
#[tokio::test]
async fn bulk_delete_waits_for_an_ocr_job_before_it_locks_the_document() {
    let ctx = TestContext::new().await;
    let db = &ctx.state().db;
    let (user_id, _) = create_user_and_token(&ctx).await;
    let (stranger_id, _) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let queued = ctx
        .state()
        .queue_service
        .enqueue_document(document_id, 5, 1);
    let job = queued.await.unwrap().queue_id().expect("a new job");
    let ids = [document_id];

    let scenario = async {
        let mut worker = db.pool.begin().await.unwrap();
        sqlx::query("SELECT 1 FROM ocr_queue WHERE id = $1 FOR UPDATE")
            .bind(job)
            .execute(&mut *worker)
            .await
            .unwrap();

        // Someone else's request neither deletes the document nor waits for its job.
        let foreign = db.bulk_delete_documents(&ids, stranger_id, UserRole::User, "test");
        let (deleted, failed) = tokio::time::timeout(Duration::from_secs(10), foreign)
            .await
            .expect("a foreign job blocks the request")
            .unwrap();
        assert!(deleted.is_empty());
        assert_eq!(failed, ids);

        let delete = db.bulk_delete_documents(&ids, user_id, UserRole::User, "test");
        let finish_job = async {
            wait_for_blocked_sessions(&db.pool, 1).await;
            sqlx::query("UPDATE documents SET updated_at = NOW() WHERE id = $1")
                .bind(document_id)
                .execute(&mut *worker)
                .await?;
            worker.commit().await
        };
        tokio::join!(delete, finish_job)
    };
    let (deleted, written) = tokio::time::timeout(HANG, scenario)
        .await
        .expect("the sessions hang");
    written.expect("the worker writes its document");
    assert_eq!(deleted.unwrap(), (ids.to_vec(), vec![]));
    let jobs: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM ocr_queue")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(jobs, 0);
}

/// Deleting a field or a label removes rows that deleting its documents removes too. It must wait
/// for the first document before it holds the second or any of those rows.
#[tokio::test]
async fn deleting_a_definition_does_not_deadlock_with_deleting_its_documents() {
    let ctx = TestContext::new().await;
    let db = &ctx.state().db;
    let (user_id, token) = create_user_and_token(&ctx).await;
    for delete_label in [false, true] {
        let (low, high) = create_documents_in_reverse(&ctx, user_id).await;
        let label = create_label(&ctx, &token, &format!("Factura {delete_label}")).await;
        let field = create_field(&ctx, &token, Some(label), "Importe", "number", None).await;
        for document_id in [high, low] {
            set_labels(&ctx, &token, document_id, &[label]).await;
            let values = json!([{ "field_id": field, "value": 5 }]);
            let (status, saved) = set_metadata(&ctx, &token, document_id, values).await;
            assert_eq!(status, StatusCode::OK, "{saved}");
        }

        let scenario = async {
            let mut deleter = db.pool.begin().await.unwrap();
            sqlx::query("SELECT 1 FROM documents WHERE id = $1 FOR UPDATE")
                .bind(low)
                .execute(&mut *deleter)
                .await
                .unwrap();
            let definition = async {
                if delete_label {
                    db.delete_label_for_user(label, user_id).await.unwrap()
                } else {
                    let deleted = db
                        .delete_metadata_field_for_user(field, user_id, UserRole::User)
                        .await;
                    deleted.unwrap()
                }
            };
            let documents = async {
                wait_for_blocked_sessions(&db.pool, 1).await;
                sqlx::query("DELETE FROM documents WHERE id = ANY($1)")
                    .bind(vec![low, high])
                    .execute(&mut *deleter)
                    .await
                    .expect("no deadlock");
                deleter.commit().await.unwrap();
            };
            tokio::join!(definition, documents).0
        };
        let deleted = tokio::time::timeout(HANG, scenario)
            .await
            .expect("the sessions hang");
        assert!(deleted, "label: {delete_label}");
    }
}

#[tokio::test]
async fn the_mcp_tool_changes_only_listed_values() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let supplier = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let amount = create_field(&ctx, &token, None, "Importe", "number", None).await;
    let set = |values: Value| {
        let args = json!({ "document_id": document_id, "values": values });
        ctx.mcp_call_tool(&token, "set_document_metadata", args)
    };

    set(json!([
        { "field_id": supplier, "value": "ACME" },
        { "field_id": amount, "value": 5 }
    ]))
    .await;
    let result = set(json!([{ "field_id": amount, "value": null }])).await;
    assert_eq!(result["isError"], json!(false), "{result}");
    let values = values_by_field(&result["structuredContent"]);
    assert_eq!(values.len(), 1);
    assert_eq!(values[&supplier.to_string()], json!("ACME"));
    let text = result["content"][0]["text"].as_str().unwrap();
    let missing = format!("Importe [number] (field {amount}): (no value)");
    assert!(text.contains(&missing), "{text}");
}
