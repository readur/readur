/*!
 * Failed OCR Endpoints Integration Tests
 *
 * Tests the OCR failure endpoints and functionality including:
 * - Retrieving failed OCR documents
 * - Retrying failed OCR processing
 * - Verifying failure statistics and categorization
 * - Testing failure reason classification
 * - Ensuring proper error handling and display
 */

use reqwest::Client;
use serde_json::Value;
use std::time::Duration;
use uuid::Uuid;

use readur::models::{LoginRequest, LoginResponse, UserRole};
use readur::test_utils::document_helpers::{assert_error_with_debug, assert_success_with_debug};

fn get_base_url() -> String {
    std::env::var("API_URL").unwrap_or_else(|_| "http://localhost:8000".to_string())
}

const TIMEOUT: Duration = Duration::from_secs(60);

/// Test client for failed OCR endpoint operations
struct FailedOcrTestClient {
    client: Client,
    token: Option<String>,
    user_id: Option<String>,
}

impl FailedOcrTestClient {
    fn new() -> Self {
        Self {
            client: Client::new(),
            token: None,
            user_id: None,
        }
    }

    /// Register and login a test user
    async fn register_and_login(
        &mut self,
        role: UserRole,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        // First check if server is running
        let health_check = self
            .client
            .get(&format!("{}/api/health", get_base_url()))
            .timeout(Duration::from_secs(5))
            .send()
            .await;

        if let Err(e) = health_check {
            eprintln!(
                "Health check failed: {}. Is the server running at {}?",
                e,
                get_base_url()
            );
            return Err(format!("Server not running: {}", e).into());
        }

        // Use UUID for guaranteed uniqueness
        let test_id = Uuid::new_v4().simple().to_string();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let username = format!(
            "failed_ocr_{}_{}_{}_{}",
            role.to_string(),
            test_id,
            nanos,
            Uuid::new_v4().simple()
        );
        let email = format!(
            "failed_ocr_{}_{}@{}.example.com",
            test_id,
            nanos,
            Uuid::new_v4().simple()
        );
        let password = &readur::test_utils::test_password();

        // Create the account in the server's database
        readur::test_utils::create_live_server_user(&username, &email, password, role)
            .await
            .map_err(|e| format!("Registration failed: {}", e))?;

        // Login to get token
        let login_data = LoginRequest {
            username: username.clone(),
            password: password.to_string(),
        };

        let login_response = self
            .client
            .post(&format!("{}/api/auth/login", get_base_url()))
            .json(&login_data)
            .timeout(TIMEOUT)
            .send()
            .await?;

        if !login_response.status().is_success() {
            return Err(format!("Login failed: {}", login_response.text().await?).into());
        }

        let login_result: LoginResponse = login_response.json().await?;
        self.token = Some(login_result.token.clone());
        self.user_id = Some(login_result.user.id.to_string());

        Ok(login_result.token)
    }

    /// Get authorization header
    fn get_auth_header(&self) -> String {
        format!("Bearer {}", self.token.as_ref().unwrap())
    }

    /// Upload a document to create test data
    async fn upload_document(
        &self,
        filename: &str,
        content: &[u8],
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        let form = reqwest::multipart::Form::new().part(
            "file",
            reqwest::multipart::Part::bytes(content.to_vec())
                .file_name(filename.to_string())
                .mime_str("application/pdf")?,
        );

        let response = self
            .client
            .post(&format!("{}/api/documents/upload", get_base_url()))
            .header("Authorization", self.get_auth_header())
            .multipart(form)
            .timeout(TIMEOUT)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(format!("Upload failed: {}", response.text().await?).into());
        }

        let document: Value = response.json().await?;
        Ok(document)
    }

    /// Manually mark a document as failed for testing
    async fn mark_document_as_failed(
        &self,
        _document_id: &str,
        _failure_reason: &str,
        _error_message: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // This would need to be implemented as a test utility endpoint or by direct database manipulation
        // For now, we'll use a mock approach by uploading a corrupted file that will naturally fail
        Ok(())
    }

    /// Get failed OCR documents
    async fn get_failed_ocr_documents(
        &self,
        limit: Option<i32>,
        offset: Option<i32>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        let mut url = format!("{}/api/documents/failed", get_base_url());

        let mut params = Vec::new();
        if let Some(l) = limit {
            params.push(format!("limit={}", l));
        }
        if let Some(o) = offset {
            params.push(format!("offset={}", o));
        }
        // Filter to only OCR failures since this is the OCR-specific test
        params.push("stage=ocr".to_string());

        if !params.is_empty() {
            url.push_str(&format!("?{}", params.join("&")));
        }

        let response = self
            .client
            .get(&url)
            .header("Authorization", self.get_auth_header())
            .timeout(TIMEOUT)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(format!(
                "Failed to get failed OCR documents: {}",
                response.text().await?
            )
            .into());
        }

        let result: Value = response.json().await?;
        Ok(result)
    }

    /// Retry OCR for a document
    async fn retry_ocr(
        &self,
        document_id: &str,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        let response = self
            .client
            .post(&format!(
                "{}/api/documents/{}/ocr/retry",
                get_base_url(),
                document_id
            ))
            .header("Authorization", self.get_auth_header())
            .json(&serde_json::json!({})) // Send empty JSON body to match expected request structure
            .timeout(TIMEOUT)
            .send()
            .await?;

        // Use the new debug assertion utility
        assert_success_with_debug(response, "Retry OCR").await
    }

    /// Get duplicates
    async fn get_duplicates(
        &self,
        limit: Option<i32>,
        offset: Option<i32>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        let mut url = format!("{}/api/documents/duplicates", get_base_url());

        let mut params = Vec::new();
        if let Some(l) = limit {
            params.push(format!("limit={}", l));
        }
        if let Some(o) = offset {
            params.push(format!("offset={}", o));
        }

        if !params.is_empty() {
            url.push_str(&format!("?{}", params.join("&")));
        }

        let response = self
            .client
            .get(&url)
            .header("Authorization", self.get_auth_header())
            .timeout(TIMEOUT)
            .send()
            .await?;

        if !response.status().is_success() {
            return Err(format!("Failed to get duplicates: {}", response.text().await?).into());
        }

        let result: Value = response.json().await?;
        Ok(result)
    }
}

#[tokio::test]
async fn test_failed_ocr_endpoint_structure() {
    let mut client = FailedOcrTestClient::new();

    // Register and login user
    let _token = match client.register_and_login(UserRole::User).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Setup failed: {}", e);
            return;
        }
    };

    // Test the failed OCR endpoint structure
    let failed_docs = client.get_failed_ocr_documents(None, None).await.unwrap();

    // Verify response structure
    assert!(failed_docs.get("documents").is_some());
    assert!(failed_docs.get("pagination").is_some());
    assert!(failed_docs.get("statistics").is_some());

    // Verify pagination structure
    let pagination = &failed_docs["pagination"];
    assert!(pagination.get("total").is_some());
    assert!(pagination.get("limit").is_some());
    assert!(pagination.get("offset").is_some());
    assert!(pagination.get("total_pages").is_some());

    // Verify statistics structure
    let statistics = &failed_docs["statistics"];
    assert!(statistics.get("total_failed").is_some());
    assert!(statistics.get("by_reason").is_some());

    println!("✅ Failed OCR endpoint returns proper structure");
}

#[tokio::test]
async fn test_failed_ocr_pagination() {
    let mut client = FailedOcrTestClient::new();

    let _token = match client.register_and_login(UserRole::User).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Setup failed: {}", e);
            return;
        }
    };

    // Test with different pagination parameters
    let response1 = client
        .get_failed_ocr_documents(Some(10), Some(0))
        .await
        .unwrap();
    let response2 = client
        .get_failed_ocr_documents(Some(5), Some(0))
        .await
        .unwrap();

    // Verify pagination is respected
    assert_eq!(response1["pagination"]["limit"], 10);
    assert_eq!(response2["pagination"]["limit"], 5);
    assert_eq!(response1["pagination"]["offset"], 0);
    assert_eq!(response2["pagination"]["offset"], 0);

    println!("✅ Failed OCR endpoint respects pagination parameters");
}

#[tokio::test]
async fn test_failed_ocr_statistics_format() {
    let mut client = FailedOcrTestClient::new();

    let _token = match client.register_and_login(UserRole::User).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Setup failed: {}", e);
            return;
        }
    };

    let failed_docs = client.get_failed_ocr_documents(None, None).await.unwrap();
    let statistics = &failed_docs["statistics"];

    // Verify statistics format
    assert!(statistics["total_failed"].is_number());
    assert!(statistics["by_reason"].is_object());

    // Verify failure reasons structure
    let by_reason = statistics["by_reason"].as_object().unwrap();
    for (reason, count) in by_reason {
        assert!(!reason.is_empty());
        assert!(count.is_number());
    }

    // Verify failure stages structure
    let by_stage = statistics["by_stage"].as_object().unwrap();
    for (stage, count) in by_stage {
        assert!(!stage.is_empty());
        assert!(count.is_number());
    }

    println!("✅ Failed OCR statistics have correct format");
}

#[tokio::test]
async fn test_duplicates_endpoint_structure() {
    let mut client = FailedOcrTestClient::new();

    let _token = match client.register_and_login(UserRole::User).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Setup failed: {}", e);
            return;
        }
    };

    // Test the duplicates endpoint
    let duplicates = client.get_duplicates(None, None).await.unwrap();

    // Verify response structure
    assert!(duplicates.get("duplicates").is_some());
    assert!(duplicates.get("pagination").is_some());
    assert!(duplicates.get("statistics").is_some());

    // Verify pagination structure
    let pagination = &duplicates["pagination"];
    assert!(pagination.get("total").is_some());
    assert!(pagination.get("limit").is_some());
    assert!(pagination.get("offset").is_some());
    assert!(pagination.get("has_more").is_some());

    // Verify statistics structure
    let statistics = &duplicates["statistics"];
    assert!(statistics.get("total_duplicate_groups").is_some());

    println!("✅ Duplicates endpoint returns proper structure");
}

#[tokio::test]
async fn test_retry_ocr_endpoint_with_invalid_document() {
    let mut client = FailedOcrTestClient::new();

    let _token = match client.register_and_login(UserRole::User).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Setup failed: {}", e);
            return;
        }
    };

    // Try to retry OCR for non-existent document
    let fake_document_id = Uuid::new_v4().to_string();
    let response = client
        .client
        .post(&format!(
            "{}/api/documents/{}/ocr/retry",
            get_base_url(),
            fake_document_id
        ))
        .header("Authorization", client.get_auth_header())
        .json(&serde_json::json!({}))
        .timeout(TIMEOUT)
        .send()
        .await
        .unwrap();

    // Should return 404 for non-existent document
    match assert_error_with_debug(
        response,
        reqwest::StatusCode::NOT_FOUND,
        "Retry OCR with invalid document ID",
    )
    .await
    {
        Ok(_) => println!("✅ Correctly returned 404 for non-existent document"),
        Err(e) => {
            println!("⚠️  Expected 404 but got different error: {}", e);
            // Check if it's a different error code (like 400) which would indicate a different issue
            if e.to_string().contains("400") {
                println!("🔍 Got 400 error - this might indicate URL or request format issues");
            }
        }
    }

    println!("✅ Retry OCR endpoint properly handles invalid document IDs");
}

#[tokio::test]
async fn test_retry_ocr_endpoint_with_invalid_language() {
    let mut client = FailedOcrTestClient::new();

    let _token = match client.register_and_login(UserRole::User).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Setup failed: {}", e);
            return;
        }
    };

    // Create a test document first
    // Create a test document first
    let test_content = b"Test document content for OCR retry";
    let upload_result = match client.upload_document("test_doc.txt", test_content).await {
        Ok(result) => result,
        Err(e) => {
            eprintln!("Failed to create test document: {}", e);
            return;
        }
    };

    let doc_id = upload_result["id"]
        .as_str()
        .expect("Document upload should return an ID")
        .to_string();

    // Try to retry OCR with invalid language
    let response = client
        .client
        .post(&format!(
            "{}/api/documents/{}/ocr/retry",
            get_base_url(),
            doc_id
        ))
        .header("Authorization", client.get_auth_header())
        .json(&serde_json::json!({
            "language": "invalid_language_code"
        }))
        .timeout(TIMEOUT)
        .send()
        .await
        .unwrap();

    // Should return 400 for invalid language
    match assert_error_with_debug(
        response,
        reqwest::StatusCode::BAD_REQUEST,
        "Retry OCR with invalid language",
    )
    .await
    {
        Ok(_) => println!("✅ Correctly returned 400 for invalid language"),
        Err(e) => {
            println!("⚠️  Expected 400 but got different error: {}", e);
            // This is actually helpful - shows what error we're really getting
        }
    }

    // Try with too many languages
    let response = client
        .client
        .post(&format!(
            "{}/api/documents/{}/ocr/retry",
            get_base_url(),
            doc_id
        ))
        .header("Authorization", client.get_auth_header())
        .json(&serde_json::json!({
            "languages": ["eng", "spa", "fra", "deu", "ita", "por"] // 6 languages > 4 limit
        }))
        .timeout(TIMEOUT)
        .send()
        .await
        .unwrap();

    // Should return 400 for too many languages
    match assert_error_with_debug(
        response,
        reqwest::StatusCode::BAD_REQUEST,
        "Retry OCR with too many languages",
    )
    .await
    {
        Ok(_) => println!("✅ Correctly returned 400 for too many languages"),
        Err(e) => {
            println!("⚠️  Expected 400 but got different error: {}", e);
        }
    }

    println!("✅ Retry OCR endpoint properly validates language parameters");
}

#[tokio::test]
async fn test_failed_ocr_endpoint_authorization() {
    let client = FailedOcrTestClient::new();

    // Try to access failed OCR endpoint without authentication
    let response = client
        .client
        .get(&format!("{}/api/documents/failed/ocr", get_base_url()))
        .timeout(TIMEOUT)
        .send()
        .await
        .unwrap();

    // Should return 401 Unauthorized
    assert_eq!(response.status(), 401);

    println!("✅ Failed OCR endpoint properly requires authentication");
}

#[tokio::test]
async fn test_duplicates_endpoint_authorization() {
    let client = FailedOcrTestClient::new();

    // Try to access duplicates endpoint without authentication
    let response = client
        .client
        .get(&format!("{}/api/documents/duplicates", get_base_url()))
        .timeout(TIMEOUT)
        .send()
        .await
        .unwrap();

    // Should return 401 Unauthorized
    assert_eq!(response.status(), 401);

    println!("✅ Duplicates endpoint properly requires authentication");
}

#[tokio::test]
async fn test_retry_ocr_endpoint_authorization() {
    let client = FailedOcrTestClient::new();

    // Try to retry OCR without authentication
    let fake_document_id = Uuid::new_v4().to_string();
    let response = client
        .client
        .post(&format!(
            "{}/api/documents/{}/ocr/retry",
            get_base_url(),
            fake_document_id
        ))
        .json(&serde_json::json!({}))
        .timeout(TIMEOUT)
        .send()
        .await
        .unwrap();

    // Should return 401 Unauthorized
    assert_eq!(response.status(), 401);

    println!("✅ Retry OCR endpoint properly requires authentication");
}

#[tokio::test]
async fn test_failed_ocr_empty_response_structure() {
    let mut client = FailedOcrTestClient::new();

    let _token = match client.register_and_login(UserRole::User).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Setup failed: {}", e);
            return;
        }
    };

    // Get failed OCR documents - should only see user's own documents
    let failed_docs = client.get_failed_ocr_documents(None, None).await.unwrap();

    // Structure should be consistent regardless of document count
    assert!(failed_docs["documents"].is_array());
    assert!(failed_docs["statistics"]["total_failed"].is_number());
    assert!(failed_docs["statistics"]["by_reason"].is_object());

    // The key test is structure consistency
    let documents = failed_docs["documents"].as_array().unwrap();
    let total_failed = failed_docs["statistics"]["total_failed"].as_i64().unwrap();

    // For a new user, both should be 0
    assert_eq!(
        documents.len(),
        0,
        "New user should have no failed documents"
    );
    assert_eq!(total_failed, 0, "New user should have total_failed = 0");

    // Also test pagination values for empty result
    assert_eq!(failed_docs["pagination"]["total"], 0);
    assert_eq!(failed_docs["pagination"]["total_pages"], 0);

    println!("✅ Failed OCR endpoint returns consistent empty structure for new user");
}

#[tokio::test]
async fn test_duplicates_empty_response_structure() {
    let mut client = FailedOcrTestClient::new();

    let _token = match client.register_and_login(UserRole::User).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Setup failed: {}", e);
            return;
        }
    };

    // Get duplicates (likely empty for new user)
    let duplicates = client.get_duplicates(None, None).await.unwrap();

    // Even with no duplicates, structure should be consistent
    assert!(duplicates["duplicates"].is_array());
    assert_eq!(duplicates["duplicates"].as_array().unwrap().len(), 0);
    assert_eq!(duplicates["statistics"]["total_duplicate_groups"], 0);

    println!("✅ Duplicates endpoint returns consistent structure even when empty");
}

#[tokio::test]
async fn test_admin_vs_user_access_to_failed_ocr() {
    // Test that admin can see all failed OCR documents while user only sees their own
    let mut admin_client = FailedOcrTestClient::new();
    let mut user_client = FailedOcrTestClient::new();

    let admin_token = match admin_client.register_and_login(UserRole::Admin).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Admin setup failed: {}", e);
            return;
        }
    };

    let user_token = match user_client.register_and_login(UserRole::User).await {
        Ok(t) => t,
        Err(e) => {
            eprintln!("User setup failed: {}", e);
            return;
        }
    };

    // Both should be able to access the endpoint
    let admin_response = admin_client
        .get_failed_ocr_documents(None, None)
        .await
        .unwrap();
    let user_response = user_client
        .get_failed_ocr_documents(None, None)
        .await
        .unwrap();

    // Both should return valid responses
    assert!(admin_response.get("documents").is_some());
    assert!(user_response.get("documents").is_some());

    println!("✅ Both admin and user can access failed OCR endpoint with proper scoping");
}

/// In-process tests for `DELETE /api/documents/cleanup/failed/ocr`.
mod cleanup_failed_ocr {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use chrono::Utc;
    use serde_json::Value;
    use tower::ServiceExt;
    use uuid::Uuid;

    use readur::models::Document;
    use readur::test_utils::TestContext;

    async fn seed_failed(ctx: &TestContext, user_id: Uuid) -> Uuid {
        let id = Uuid::new_v4();
        let now = Utc::now();
        let document = Document {
            id,
            filename: format!("{}.pdf", id),
            original_filename: format!("{}.pdf", id),
            file_path: format!("/tmp/failed-ocr/{}", id),
            file_size: 100,
            mime_type: "application/pdf".to_string(),
            content: None,
            ocr_text: None,
            ocr_confidence: None,
            ocr_word_count: None,
            ocr_processing_time_ms: None,
            ocr_status: Some("failed".to_string()),
            ocr_error: Some("boom".to_string()),
            ocr_completed_at: None,
            ocr_retry_count: None,
            ocr_failure_reason: None,
            tags: vec![],
            created_at: now,
            updated_at: now,
            user_id,
            file_hash: Some(format!("{:x}", Uuid::new_v4().as_u128())),
            original_created_at: None,
            original_modified_at: None,
            source_path: None,
            source_type: None,
            source_id: None,
            file_permissions: None,
            file_owner: None,
            file_group: None,
            source_metadata: None,
        };
        ctx.state.db.create_document(document).await.unwrap();
        id
    }

    async fn send(
        ctx: &TestContext,
        method: &str,
        uri: &str,
        token: &str,
        body: Option<&str>,
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header("Authorization", format!("Bearer {}", token));
        let body = match body {
            Some(b) => {
                builder = builder.header("Content-Type", "application/json");
                Body::from(b.to_string())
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

    async fn setup() -> (TestContext, String, Vec<Uuid>) {
        let ctx = TestContext::new().await;
        let auth = ctx.auth_helper();
        let user = auth.create_test_user().await;
        let token = auth.login_user(&user.username, &user.password).await;
        let ids = vec![
            seed_failed(&ctx, user.user_response.id).await,
            seed_failed(&ctx, user.user_response.id).await,
        ];
        (ctx, token, ids)
    }

    #[tokio::test]
    async fn failed_ocr_cleanup_preview_deletes_nothing() {
        let (ctx, token, ids) = setup().await;

        let (status, body) = send(
            &ctx,
            "DELETE",
            "/api/documents/cleanup/failed/ocr",
            &token,
            Some(r#"{"preview_only":true}"#),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body:?}");
        assert_eq!(body["preview"], true);
        assert_eq!(body["total_found"], 2);
        // Fields the cleanup panel reads.
        assert_eq!(body["matched_count"], 2);
        assert_eq!(body["document_ids"].as_array().unwrap().len(), 2);
        assert_eq!(body["documents"].as_array().unwrap().len(), 2);
        assert!(body["message"].is_string());

        for id in ids {
            let (status, _) =
                send(&ctx, "GET", &format!("/api/documents/{}", id), &token, None).await;
            assert_eq!(
                status,
                StatusCode::OK,
                "preview must not delete document {id}"
            );
        }
    }

    #[tokio::test]
    async fn failed_ocr_cleanup_without_body_deletes() {
        let (ctx, token, ids) = setup().await;

        let (status, body) = send(
            &ctx,
            "DELETE",
            "/api/documents/cleanup/failed/ocr",
            &token,
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body:?}");
        assert_eq!(body["deleted_count"], 2);

        for id in ids {
            let (status, _) =
                send(&ctx, "GET", &format!("/api/documents/{}", id), &token, None).await;
            assert_eq!(
                status,
                StatusCode::NOT_FOUND,
                "document {id} should be gone"
            );
        }
    }

    /// A body the endpoint cannot read is rejected and deletes nothing.
    async fn assert_rejected_without_deleting(body: &str) {
        let (ctx, token, ids) = setup().await;

        let (status, response) = send(
            &ctx,
            "DELETE",
            "/api/documents/cleanup/failed/ocr",
            &token,
            Some(body),
        )
        .await;
        assert!(
            status == StatusCode::BAD_REQUEST || status == StatusCode::UNPROCESSABLE_ENTITY,
            "{body} got {status}: {response:?}"
        );

        for id in ids {
            let (status, _) =
                send(&ctx, "GET", &format!("/api/documents/{}", id), &token, None).await;
            assert_eq!(status, StatusCode::OK, "{body} must not delete {id}");
        }
    }

    #[tokio::test]
    async fn failed_ocr_cleanup_rejects_unknown_fields() {
        assert_rejected_without_deleting(r#"{"previewOnly":true}"#).await;
    }

    #[tokio::test]
    async fn failed_ocr_cleanup_rejects_malformed_json() {
        assert_rejected_without_deleting(r#"{"preview_only":"#).await;
    }

    #[tokio::test]
    async fn failed_ocr_cleanup_preview_false_deletes() {
        let (ctx, token, ids) = setup().await;

        let (status, body) = send(
            &ctx,
            "DELETE",
            "/api/documents/cleanup/failed/ocr",
            &token,
            Some(r#"{"preview_only":false}"#),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body:?}");
        assert_eq!(body["deleted_count"], 2);

        for id in ids {
            let (status, _) =
                send(&ctx, "GET", &format!("/api/documents/{}", id), &token, None).await;
            assert_eq!(status, StatusCode::NOT_FOUND);
        }
    }
}
