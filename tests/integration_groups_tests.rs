//! Group management integration tests: administrators create groups and manage their members;
//! everyone else is refused; names are unique and validated; memberships behave idempotently and
//! go away with the group.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use readur::test_utils::{TestAuthHelper, TestContext};

struct Ctx {
    ctx: TestContext,
    auth: TestAuthHelper,
}

impl Ctx {
    async fn new() -> Self {
        let ctx = TestContext::new().await;
        let auth = ctx.auth_helper();
        Self { ctx, auth }
    }

    async fn send(
        &self,
        method: &str,
        uri: &str,
        token: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(t) = token {
            builder = builder.header("Authorization", format!("Bearer {}", t));
        }
        let body = match body {
            Some(v) => {
                builder = builder.header("Content-Type", "application/json");
                Body::from(serde_json::to_vec(&v).unwrap())
            }
            None => Body::empty(),
        };
        let response = self
            .ctx
            .app()
            .clone()
            .oneshot(builder.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: Value = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap_or(Value::Null)
        };
        (status, json)
    }

    async fn admin_token(&self) -> String {
        let admin = self.auth.create_admin_user().await;
        self.auth.login_user(&admin.username, "adminpass123").await
    }

    async fn user_token(&self) -> (String, Uuid) {
        let user = self.auth.create_test_user().await;
        let token = self.auth.login_user(&user.username, &user.password).await;
        (token, user.user_response.id)
    }

    async fn create_group(&self, token: &str, name: &str) -> Value {
        let (status, body) = self
            .send(
                "POST",
                "/api/groups",
                Some(token),
                Some(json!({ "name": name })),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "create failed: {body:?}");
        body
    }
}

#[tokio::test]
async fn admin_creates_lists_updates_and_deletes_groups() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin_token().await;

    let created = ctx.create_group(&admin, "Finance").await;
    let id = created["id"].as_str().expect("id").to_string();
    assert_eq!(created["name"], "Finance");
    assert_eq!(created["member_count"], 0);

    let (status, listed) = ctx.send("GET", "/api/groups", Some(&admin), None).await;
    assert_eq!(status, StatusCode::OK);
    let names: Vec<&str> = listed
        .as_array()
        .expect("array")
        .iter()
        .filter_map(|group| group["name"].as_str())
        .collect();
    assert!(names.contains(&"Finance"), "{listed:?}");

    let (status, fetched) = ctx
        .send("GET", &format!("/api/groups/{id}"), Some(&admin), None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched["id"], id);

    let (status, updated) = ctx
        .send(
            "PUT",
            &format!("/api/groups/{id}"),
            Some(&admin),
            Some(json!({ "name": "Finance 2026", "description": "Invoices" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{updated:?}");
    assert_eq!(updated["name"], "Finance 2026");
    assert_eq!(updated["description"], "Invoices");

    let (status, _) = ctx
        .send("DELETE", &format!("/api/groups/{id}"), Some(&admin), None)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = ctx
        .send("GET", &format!("/api/groups/{id}"), Some(&admin), None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn only_administrators_reach_the_group_api() {
    let ctx = Ctx::new().await;
    let (user, _) = ctx.user_token().await;

    for (method, uri, body) in [
        ("GET", "/api/groups".to_string(), None),
        (
            "POST",
            "/api/groups".to_string(),
            Some(json!({ "name": "X" })),
        ),
        ("GET", format!("/api/groups/{}", Uuid::new_v4()), None),
        (
            "PUT",
            format!("/api/groups/{}", Uuid::new_v4()),
            Some(json!({ "name": "X" })),
        ),
        ("DELETE", format!("/api/groups/{}", Uuid::new_v4()), None),
        (
            "GET",
            format!("/api/groups/{}/members", Uuid::new_v4()),
            None,
        ),
        (
            "POST",
            format!("/api/groups/{}/members", Uuid::new_v4()),
            Some(json!({ "user_id": Uuid::new_v4() })),
        ),
        (
            "DELETE",
            format!("/api/groups/{}/members/{}", Uuid::new_v4(), Uuid::new_v4()),
            None,
        ),
    ] {
        let (status, _) = ctx.send(method, &uri, Some(&user), body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri}");

        let (status, _) = ctx.send(method, &uri, None, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{method} {uri}");
    }
}

#[tokio::test]
async fn names_are_validated_and_unique() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin_token().await;

    let (status, body) = ctx
        .send(
            "POST",
            "/api/groups",
            Some(&admin),
            Some(json!({ "name": "  " })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body:?}");
    assert_eq!(body["code"], "GROUP_INVALID_NAME");

    let (status, body) = ctx
        .send(
            "POST",
            "/api/groups",
            Some(&admin),
            Some(json!({ "name": "g".repeat(256) })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body:?}");

    ctx.create_group(&admin, "Finance").await;
    let (status, body) = ctx
        .send(
            "POST",
            "/api/groups",
            Some(&admin),
            Some(json!({ "name": "Finance" })),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body:?}");
    assert_eq!(body["code"], "GROUP_DUPLICATE_NAME");
}

#[tokio::test]
async fn members_are_added_listed_and_removed() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin_token().await;
    let (_, user_id) = ctx.user_token().await;
    let group = ctx.create_group(&admin, "Finance").await;
    let id = group["id"].as_str().expect("id").to_string();

    let (status, body) = ctx
        .send(
            "POST",
            &format!("/api/groups/{id}/members"),
            Some(&admin),
            Some(json!({ "user_id": user_id })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body:?}");

    // Adding the same account again changes nothing.
    let (status, _) = ctx
        .send(
            "POST",
            &format!("/api/groups/{id}/members"),
            Some(&admin),
            Some(json!({ "user_id": user_id })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    let (status, members) = ctx
        .send(
            "GET",
            &format!("/api/groups/{id}/members"),
            Some(&admin),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let members = members.as_array().expect("array");
    assert_eq!(members.len(), 1);
    assert_eq!(members[0]["user_id"], user_id.to_string());

    let (status, group) = ctx
        .send("GET", &format!("/api/groups/{id}"), Some(&admin), None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(group["member_count"], 1);

    let (status, _) = ctx
        .send(
            "DELETE",
            &format!("/api/groups/{id}/members/{user_id}"),
            Some(&admin),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = ctx
        .send(
            "DELETE",
            &format!("/api/groups/{id}/members/{user_id}"),
            Some(&admin),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unknown_groups_and_users_are_not_found() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin_token().await;
    let (_, user_id) = ctx.user_token().await;
    let missing = Uuid::new_v4();

    let (status, _) = ctx
        .send("GET", &format!("/api/groups/{missing}"), Some(&admin), None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = ctx
        .send(
            "PUT",
            &format!("/api/groups/{missing}"),
            Some(&admin),
            Some(json!({ "name": "X" })),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = ctx
        .send(
            "DELETE",
            &format!("/api/groups/{missing}"),
            Some(&admin),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = ctx
        .send(
            "GET",
            &format!("/api/groups/{missing}/members"),
            Some(&admin),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, body) = ctx
        .send(
            "POST",
            &format!("/api/groups/{missing}/members"),
            Some(&admin),
            Some(json!({ "user_id": user_id })),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body:?}");
    assert_eq!(body["code"], "GROUP_NOT_FOUND_BY_ID");

    let group = ctx.create_group(&admin, "Finance").await;
    let id = group["id"].as_str().expect("id").to_string();
    let (status, body) = ctx
        .send(
            "POST",
            &format!("/api/groups/{id}/members"),
            Some(&admin),
            Some(json!({ "user_id": Uuid::new_v4() })),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body:?}");
    assert_eq!(body["code"], "GROUP_USER_NOT_FOUND");
}

#[tokio::test]
async fn deleting_a_group_removes_its_memberships() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin_token().await;
    let (_, user_id) = ctx.user_token().await;
    let group = ctx.create_group(&admin, "Finance").await;
    let id = group["id"].as_str().expect("id").to_string();

    let (status, _) = ctx
        .send(
            "POST",
            &format!("/api/groups/{id}/members"),
            Some(&admin),
            Some(json!({ "user_id": user_id })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, _) = ctx
        .send("DELETE", &format!("/api/groups/{id}"), Some(&admin), None)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let remaining: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM group_members WHERE group_id = $1")
            .bind(Uuid::parse_str(&id).unwrap())
            .fetch_one(ctx.ctx.state().db.get_pool())
            .await
            .unwrap();
    assert_eq!(remaining, 0);
}
