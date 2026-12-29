use super::*;

#[tokio::test]
async fn identical_mcp_upload_returns_the_existing_document_with_labels() {
    let uploads = tempfile::tempdir().unwrap();
    let ctx = TestContext::with_config(
        TestConfigBuilder::default().with_upload_path(uploads.path().to_str().unwrap()),
    )
    .await;
    let (alice, token) = login(&ctx).await;
    let label: Uuid = sqlx::query_scalar(
        "INSERT INTO labels (user_id, name, color) VALUES ($1, 'reupload', '#123456') RETURNING id",
    )
    .bind(alice)
    .fetch_one(&ctx.state().db.pool)
    .await
    .unwrap();
    let content = Base64::encode_string(b"the same bytes twice");

    let first = ctx
        .mcp_call_tool(
            &token,
            "upload_document",
            json!({ "filename": "once.txt", "content_base64": content }),
        )
        .await;
    assert_ok(&first);
    let second = ctx
        .mcp_call_tool(
            &token,
            "upload_document",
            json!({ "filename": "twice.txt", "content_base64": content, "label_ids": [label] }),
        )
        .await;
    assert_ok(&second);
    assert_eq!(
        second["structuredContent"]["status"],
        json!("duplicate"),
        "{second}"
    );
    assert_eq!(
        second["structuredContent"]["id"], first["structuredContent"]["id"],
        "{second}"
    );
    assert!(text(&second).contains("already exists"), "{second}");

    let id: Uuid = first["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let labels = ctx
        .state()
        .db
        .get_document_labels_for_user(id, alice, UserRole::User)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(labels.iter().map(|l| l.id).collect::<Vec<_>>(), vec![label]);
}
