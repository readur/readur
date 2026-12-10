mod tests {
    use chrono::Utc;
    use readur::auth::{create_jwt, verify_jwt};
    use readur::models::User;
    use uuid::Uuid;

    fn create_test_user() -> User {
        User {
            id: Uuid::new_v4(),
            username: "testuser".to_string(),
            email: "test@example.com".to_string(),
            password_hash: Some("hashed_password".to_string()),
            role: readur::models::UserRole::User,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            oidc_subject: None,
            oidc_issuer: None,
            oidc_email: None,
            auth_provider: readur::models::AuthProvider::Local,
            token_version: 0,
            is_active: true,
        }
    }

    #[test]
    fn test_create_jwt() {
        let user = create_test_user();
        let secret = "test_secret";

        let result = create_jwt(&user, secret);
        assert!(result.is_ok());

        let token = result.unwrap();
        assert!(!token.is_empty());
    }

    #[test]
    fn test_verify_jwt_valid() {
        let user = create_test_user();
        let secret = "test_secret";

        let token = create_jwt(&user, secret).unwrap();
        let result = verify_jwt(&token, secret);

        assert!(result.is_ok());

        let claims = result.unwrap();
        assert_eq!(claims.sub, user.id);
        assert_eq!(claims.username, user.username);
    }

    #[test]
    fn test_verify_jwt_invalid_secret() {
        let user = create_test_user();
        let secret = "test_secret";
        let wrong_secret = "wrong_secret";

        let token = create_jwt(&user, secret).unwrap();
        let result = verify_jwt(&token, wrong_secret);

        assert!(result.is_err());
    }

    #[test]
    fn test_verify_jwt_malformed_token() {
        let secret = "test_secret";
        let malformed_token = "invalid.token.here";

        let result = verify_jwt(malformed_token, secret);
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_jwt_empty_token() {
        let secret = "test_secret";
        let empty_token = "";

        let result = verify_jwt(empty_token, secret);
        assert!(result.is_err());
    }
}

/// Login input bounds, exercised through the full API router.
mod login_bounds {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use readur::models::CreateUser;
    use readur::test_utils::TestContext;
    use serde_json::{json, Value};
    use tower::ServiceExt;

    async fn post_login(ctx: &TestContext, body: Vec<u8>) -> (StatusCode, Value) {
        let request = Request::builder()
            .method("POST")
            .uri("/api/auth/login")
            .header("Content-Type", "application/json")
            .body(Body::from(body))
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

    async fn login(ctx: &TestContext, username: &str, password: &str) -> (StatusCode, Value) {
        let body = json!({ "username": username, "password": password });
        post_login(ctx, serde_json::to_vec(&body).unwrap()).await
    }

    #[tokio::test]
    async fn login_rejects_oversized_username() {
        let ctx = TestContext::new().await;
        let user = ctx.auth_helper().create_test_user().await;
        let (wrong_status, wrong_body) = login(&ctx, &user.username, "wrong-password").await;
        assert_eq!(wrong_status, StatusCode::UNAUTHORIZED);

        // Rejected before the rate limiter, which would otherwise keep the
        // name as a key and answer 429 after ten failures from one address.
        let oversized = "u".repeat(300);
        for _ in 0..12 {
            let (status, body) = login(&ctx, &oversized, "whatever-password").await;
            assert_eq!(status, StatusCode::UNAUTHORIZED);
            assert_eq!(body, wrong_body);
        }
    }

    #[tokio::test]
    async fn login_oversized_body_is_413() {
        let ctx = TestContext::new().await;
        let padding = "x".repeat(100 * 1024);
        let body = json!({ "username": "someone", "password": "pw", "padding": padding });
        let (status, _) = post_login(&ctx, serde_json::to_vec(&body).unwrap()).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn login_with_legacy_unicode_username_still_works() {
        let ctx = TestContext::new().await;
        let suffix = uuid::Uuid::new_v4().simple().to_string();
        let username = format!("jörg_{}", &suffix[..8]);
        ctx.state
            .db
            .create_user(CreateUser {
                username: username.clone(),
                email: format!("jorg_{}@example.com", &suffix[..8]),
                password: "legacy-password-1".to_string(),
                role: None,
            })
            .await
            .expect("insert legacy user");

        let (status, body) = login(&ctx, &username, "legacy-password-1").await;
        assert_eq!(status, StatusCode::OK, "{body:?}");
    }
}
