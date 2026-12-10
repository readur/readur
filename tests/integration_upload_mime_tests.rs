//! The stored MIME type of an upload comes from its bytes, never verbatim
//! from the client's multipart `Content-Type`, and is never an active
//! content type; filenames are validated before any storage backend runs.

use axum::http::StatusCode;
use serde_json::Value;
use uuid::Uuid;

use readur::errors::document::DocumentError;
use readur::services::documents::{upload_document, UploadRequest};
use readur::test_utils::TestContext;

const BOUNDARY: &str = "readur-upload-mime-boundary";

fn multipart_body(filename: &str, content_type: &str, data: &[u8]) -> Vec<u8> {
    let mut body = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\n\
         Content-Type: {content_type}\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(data);
    body.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    body
}

/// Signs up a user and uploads one file through `POST /api/documents`.
async fn upload(
    ctx: &TestContext,
    filename: &str,
    content_type: &str,
    data: &[u8],
) -> (Uuid, StatusCode, Value) {
    let auth = ctx.auth_helper();
    let user = auth.create_test_user().await;
    let token = auth.login_user(&user.username, &user.password).await;
    let request = axum::http::Request::builder()
        .method("POST")
        .uri("/api/documents")
        .header("Authorization", format!("Bearer {token}"))
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(axum::body::Body::from(multipart_body(
            filename,
            content_type,
            data,
        )))
        .unwrap();
    let response = tower::ServiceExt::oneshot(ctx.app().clone(), request)
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (user.user_response.id, status, body)
}

async fn stored_mime_types(ctx: &TestContext, user_id: Uuid) -> Vec<String> {
    sqlx::query_scalar("SELECT mime_type FROM documents WHERE user_id = $1")
        .bind(user_id)
        .fetch_all(&ctx.state().db.pool)
        .await
        .unwrap()
}

/// Uploads `data` and returns the single stored document's MIME type.
async fn uploaded_mime(filename: &str, content_type: &str, data: &[u8]) -> String {
    let ctx = TestContext::new().await;
    let (user_id, status, body) = upload(&ctx, filename, content_type, data).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mut mimes = stored_mime_types(&ctx, user_id).await;
    assert_eq!(mimes.len(), 1, "{mimes:?}");
    mimes.remove(0)
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/test_files/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[tokio::test]
async fn upload_svg_declared_as_png_is_not_stored_as_image() {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg"><script>1</script></svg>"#;
    let mime = uploaded_mime("x.png", "image/svg+xml", svg).await;
    assert_eq!(mime, "application/octet-stream");
}

#[tokio::test]
async fn upload_html_declared_as_html_is_not_stored_as_html() {
    let html = b"<html><body><script>alert(1)</script></body></html>";
    let mime = uploaded_mime("page.html", "text/html", html).await;
    assert_eq!(mime, "application/octet-stream");
}

#[tokio::test]
async fn upload_svg_declared_as_png_keeps_declared_png() {
    // SVG has no magic bytes, so the declared safe type is kept. That is not
    // executable: it is served as image/png with nosniff, so a browser never
    // runs it as SVG, and the viewer only shows it as a (broken) image.
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg"><script>1</script></svg>"#;
    let mime = uploaded_mime("x.png", "image/png", svg).await;
    assert_eq!(mime, "image/png");
}

#[tokio::test]
async fn upload_text_with_markup_declared_plain_keeps_plain_text() {
    // Magic-byte detection calls this text/html; the declared type is safe
    // inline (served with nosniff, never executed), so it is kept and the
    // file still gets plain-text extraction.
    let mime = uploaded_mime("notes.txt", "text/plain", b"<!-- x -->\nhello").await;
    assert_eq!(mime, "text/plain");
}

#[tokio::test]
async fn upload_png_declared_as_html_is_stored_as_png() {
    let mime = uploaded_mime("pic.png", "text/html", &fixture("small_50x50.png")).await;
    assert_eq!(mime, "image/png");
}

#[tokio::test]
async fn upload_plain_text_keeps_type() {
    let mime = uploaded_mime("notes.txt", "text/plain", b"plain ascii notes\n").await;
    assert_eq!(mime, "text/plain");
}

#[tokio::test]
async fn upload_docx_keeps_type() {
    let docx = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    let mime = uploaded_mime("test_file.docx", docx, &fixture("test_file.docx")).await;
    assert_eq!(mime, docx);
}

#[tokio::test]
async fn upload_docx_declared_generic_is_sniffed_as_docx() {
    // A .docx is a ZIP; magic-byte detection must still name the docx type.
    let docx = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    let mime = uploaded_mime(
        "test_file.docx",
        "application/octet-stream",
        &fixture("test_file.docx"),
    )
    .await;
    assert_eq!(mime, docx);
}

#[tokio::test]
async fn upload_rejects_control_chars_in_filename() {
    // A raw newline cannot survive multipart header parsing, but a tab can.
    let ctx = TestContext::new().await;
    let (user_id, status, body) = upload(
        &ctx,
        "a\tb.pdf",
        "application/pdf",
        b"%PDF-1.4\n%placeholder pdf body\n",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(stored_mime_types(&ctx, user_id).await.is_empty());
}

#[tokio::test]
async fn service_upload_rejects_newline_in_filename() {
    // The MCP upload tool passes JSON filenames straight to the service, so
    // a newline can reach it there.
    let ctx = TestContext::new().await;
    let auth = ctx.auth_helper();
    let created = auth.create_test_user().await;
    let user = ctx
        .state()
        .db
        .get_user_by_id(created.user_response.id)
        .await
        .unwrap()
        .unwrap();
    let request = UploadRequest {
        filename: "a\nb.pdf".to_string(),
        mime_type: "application/pdf".to_string(),
        data: b"%PDF-1.4\n%placeholder pdf body\n".to_vec(),
        ocr_languages: Vec::new(),
        ocr_language: None,
        label_ids: Vec::new(),
    };
    let result = upload_document(ctx.state(), &user, request).await;
    assert!(
        matches!(result, Err(DocumentError::BadRequest(_))),
        "{:?}",
        result.map(|r| r.id)
    );
    assert!(stored_mime_types(&ctx, user.id).await.is_empty());
}

#[tokio::test]
async fn upload_tiny_pdf_header_does_not_crash() {
    // A 9-byte PDF header used to panic metadata extraction (a 20-byte slice
    // of a shorter buffer).
    let ctx = TestContext::new().await;
    let (_, status, body) = upload(&ctx, "tiny.pdf", "application/pdf", b"%PDF-1.4\n").await;
    assert!(!status.is_server_error(), "{status} {body}");
}
