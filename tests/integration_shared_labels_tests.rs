//! Shared labels (categories) with group grants: who sees a label, who may put it on a document,
//! what a document looks like to the members of a granted group, and what happens when a grant,
//! a group or the label goes away.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{json, Value};
use tower::ServiceExt;
use uuid::Uuid;

use readur::test_utils::{
    document_helpers::create_test_document_with_hash, TestAuthHelper, TestContext,
};

struct Ctx {
    ctx: TestContext,
    auth: TestAuthHelper,
}

struct Account {
    token: String,
    id: Uuid,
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

    async fn admin(&self) -> Account {
        let admin = self.auth.create_admin_user().await;
        let token = self.auth.login_user(&admin.username, "adminpass123").await;
        Account {
            token,
            id: admin.user_response.id,
        }
    }

    async fn user(&self) -> Account {
        let user = self.auth.create_test_user().await;
        let token = self.auth.login_user(&user.username, &user.password).await;
        Account {
            token,
            id: user.user_response.id,
        }
    }

    async fn group(&self, admin: &Account, name: &str, members: &[&Account]) -> Uuid {
        let (status, group) = self
            .send(
                "POST",
                "/api/groups",
                Some(&admin.token),
                Some(json!({ "name": name })),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{group:?}");
        let id: Uuid = group["id"].as_str().unwrap().parse().unwrap();
        for member in members {
            let (status, body) = self
                .send(
                    "POST",
                    &format!("/api/groups/{id}/members"),
                    Some(&admin.token),
                    Some(json!({ "user_id": member.id })),
                )
                .await;
            assert_eq!(status, StatusCode::CREATED, "{body:?}");
        }
        id
    }

    async fn shared_label(&self, admin: &Account, name: &str) -> Uuid {
        let (status, label) = self
            .send(
                "POST",
                "/api/labels/shared",
                Some(&admin.token),
                Some(json!({ "name": name, "color": "#0969da" })),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{label:?}");
        assert_eq!(label["kind"], "shared");
        assert!(label["user_id"].is_null());
        label["id"].as_str().unwrap().parse().unwrap()
    }

    async fn grant(&self, admin: &Account, label: Uuid, group: Uuid, role: &str) {
        let (status, body) = self
            .send(
                "PUT",
                &format!("/api/labels/{label}/grants"),
                Some(&admin.token),
                Some(json!({ "grants": [{ "group_id": group, "role": role }] })),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body:?}");
    }

    async fn document(&self, owner: Uuid) -> Uuid {
        let doc = create_test_document_with_hash(
            owner,
            "invoice.pdf",
            format!("{:064x}", Uuid::new_v4().as_u128()),
        );
        self.ctx.state().db.create_document(doc).await.unwrap().id
    }

    async fn assign(&self, owner: &Account, document: Uuid, label: Uuid) -> StatusCode {
        let (status, _) = self
            .send(
                "POST",
                &format!("/api/labels/documents/{document}/labels/{label}"),
                Some(&owner.token),
                None,
            )
            .await;
        status
    }

    /// The status `GET /api/documents/{document}` answers to `token`.
    async fn document_status(&self, token: &str, document: Uuid) -> StatusCode {
        let (status, _) = self
            .send(
                "GET",
                &format!("/api/documents/{document}"),
                Some(token),
                None,
            )
            .await;
        status
    }
}

#[tokio::test]
async fn members_see_a_shared_label_and_outsiders_do_not() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin().await;
    let member = ctx.user().await;
    let outsider = ctx.user().await;

    let group = ctx.group(&admin, "Finance", &[&member]).await;
    let label = ctx.shared_label(&admin, "Invoices").await;
    ctx.grant(&admin, label, group, "viewer").await;

    let (status, labels) = ctx
        .send("GET", "/api/labels", Some(&member.token), None)
        .await;
    assert_eq!(status, StatusCode::OK);
    let shared = labels
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["id"] == label.to_string())
        .expect("member sees the shared label");
    assert_eq!(shared["kind"], "shared");
    assert_eq!(shared["my_role"], "viewer");

    let (status, labels) = ctx
        .send("GET", "/api/labels", Some(&outsider.token), None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        !labels
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["id"] == label.to_string()),
        "an outsider must not see the shared label: {labels:?}"
    );

    let (status, _) = ctx
        .send(
            "GET",
            &format!("/api/labels/{label}"),
            Some(&outsider.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_contributor_shares_a_document_with_the_group() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin().await;
    let owner = ctx.user().await;
    let viewer = ctx.user().await;
    let outsider = ctx.user().await;

    let contributors = ctx.group(&admin, "Contributors", &[&owner]).await;
    let viewers = ctx.group(&admin, "Viewers", &[&viewer]).await;
    let label = ctx.shared_label(&admin, "Invoices").await;
    ctx.grant(&admin, label, contributors, "contributor").await;

    // The owner's own personal label stays private.
    let (status, personal) = ctx
        .send(
            "POST",
            "/api/labels",
            Some(&owner.token),
            Some(json!({ "name": "Private", "color": "#0969da" })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{personal:?}");
    let personal_id: Uuid = personal["id"].as_str().unwrap().parse().unwrap();

    let document = ctx.document(owner.id).await;
    assert_eq!(
        ctx.assign(&owner, document, personal_id).await,
        StatusCode::CREATED
    );

    // Before the shared label is on it, nobody else can read the document.
    let (status, _) = ctx
        .send(
            "GET",
            &format!("/api/documents/{document}"),
            Some(&viewer.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // The second grant makes the viewers a group of the label too.
    let (status, body) = ctx
        .send(
            "PUT",
            &format!("/api/labels/{label}/grants"),
            Some(&admin.token),
            Some(json!({ "grants": [
                { "group_id": contributors, "role": "contributor" },
                { "group_id": viewers, "role": "viewer" }
            ] })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body:?}");

    assert_eq!(
        ctx.assign(&owner, document, label).await,
        StatusCode::CREATED
    );

    // A viewer reads the document, and sees only the shared label on it.
    let (status, doc) = ctx
        .send(
            "GET",
            &format!("/api/documents/{document}"),
            Some(&viewer.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{doc:?}");
    let label_ids: Vec<String> = doc["labels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["id"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(label_ids, vec![label.to_string()]);

    let (status, listed) = ctx
        .send("GET", "/api/documents", Some(&viewer.token), None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        listed["documents"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["id"] == document.to_string()),
        "{listed:?}"
    );

    // The shared-with-me filter returns the documents owned by someone else.
    let (status, shared) = ctx
        .send(
            "GET",
            "/api/documents?shared_with_me=true",
            Some(&viewer.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(shared["documents"]
        .as_array()
        .unwrap()
        .iter()
        .any(|d| d["id"] == document.to_string()));
    let (status, own) = ctx
        .send(
            "GET",
            "/api/documents?shared_with_me=true",
            Some(&owner.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!own["documents"]
        .as_array()
        .unwrap()
        .iter()
        .any(|d| d["id"] == document.to_string()));

    // An outsider still cannot read it.
    let (status, _) = ctx
        .send(
            "GET",
            &format!("/api/documents/{document}"),
            Some(&outsider.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Taking the shared label off hides the document again.
    let (status, _) = ctx
        .send(
            "DELETE",
            &format!("/api/labels/documents/{document}/labels/{label}"),
            Some(&owner.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = ctx
        .send(
            "GET",
            &format!("/api/documents/{document}"),
            Some(&viewer.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn only_contributors_may_assign_a_shared_label() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin().await;
    let owner = ctx.user().await;
    let viewer = ctx.user().await;
    let outsider = ctx.user().await;

    let contributors = ctx.group(&admin, "Contributors", &[&owner]).await;
    let viewers = ctx.group(&admin, "Viewers", &[&viewer]).await;
    let label = ctx.shared_label(&admin, "Invoices").await;
    ctx.grant(&admin, label, contributors, "contributor").await;
    ctx.grant(&admin, label, viewers, "viewer").await;

    let document = ctx.document(owner.id).await;

    // A viewer of the label may not put it on a document.
    let (status, _) = ctx
        .send(
            "POST",
            &format!("/api/labels/documents/{document}/labels/{label}"),
            Some(&viewer.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Someone who cannot see the label learns nothing about it.
    let (status, _) = ctx
        .send(
            "POST",
            &format!("/api/labels/documents/{document}/labels/{label}"),
            Some(&outsider.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Replacing and bulk-assigning follow the same rule.
    let (status, _) = ctx
        .send(
            "PUT",
            &format!("/api/labels/documents/{document}"),
            Some(&viewer.token),
            Some(json!({ "label_ids": [label] })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = ctx
        .send(
            "POST",
            "/api/labels/bulk/documents",
            Some(&viewer.token),
            Some(json!({ "document_ids": [document], "label_ids": [label], "mode": "add" })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // The contributor may.
    assert_eq!(
        ctx.assign(&owner, document, label).await,
        StatusCode::CREATED
    );
}

#[tokio::test]
async fn a_viewer_cannot_change_a_shared_document() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin().await;
    let owner = ctx.user().await;
    let viewer = ctx.user().await;

    let contributors = ctx.group(&admin, "Contributors", &[&owner]).await;
    let viewers = ctx.group(&admin, "Viewers", &[&viewer]).await;
    let label = ctx.shared_label(&admin, "Invoices").await;
    ctx.grant(&admin, label, contributors, "contributor").await;
    ctx.grant(&admin, label, viewers, "viewer").await;

    let document = ctx.document(owner.id).await;
    assert_eq!(
        ctx.assign(&owner, document, label).await,
        StatusCode::CREATED
    );

    for (method, uri, body) in [
        ("DELETE", format!("/api/documents/{document}"), None),
        (
            "POST",
            format!("/api/documents/{document}/ocr/retry"),
            Some(json!({ "language": null, "languages": null })),
        ),
        (
            "POST",
            "/api/shared/links".to_string(),
            Some(json!({ "document_id": document })),
        ),
        ("GET", format!("/api/documents/{document}/debug"), None),
        ("GET", format!("/api/documents/{document}/validate"), None),
    ] {
        let (status, _) = ctx.send(method, &uri, Some(&viewer.token), body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}");
    }

    // Reading the metadata of a shared document works; changing it does not.
    let (status, metadata) = ctx
        .send(
            "GET",
            &format!("/api/metadata/documents/{document}"),
            Some(&viewer.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{metadata:?}");
    let (status, _) = ctx
        .send(
            "PATCH",
            &format!("/api/metadata/documents/{document}"),
            Some(&viewer.token),
            Some(json!({ "values": [] })),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn shared_label_metadata_fields_are_managed_by_admins_and_filled_by_owners() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin().await;
    let owner = ctx.user().await;
    let viewer = ctx.user().await;

    let contributors = ctx.group(&admin, "Contributors", &[&owner]).await;
    let viewers = ctx.group(&admin, "Viewers", &[&viewer]).await;
    let label = ctx.shared_label(&admin, "Invoices").await;
    ctx.grant(&admin, label, contributors, "contributor").await;
    ctx.grant(&admin, label, viewers, "viewer").await;

    // Only an administrator may scope a metadata field to a shared label.
    let field_body = json!({ "name": "Supplier", "field_type": "text", "label_id": label });
    let (status, _) = ctx
        .send(
            "POST",
            "/api/metadata/fields",
            Some(&owner.token),
            Some(field_body.clone()),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, field) = ctx
        .send(
            "POST",
            "/api/metadata/fields",
            Some(&admin.token),
            Some(field_body),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{field:?}");
    let field_id = field["id"].as_str().unwrap().to_string();

    let document = ctx.document(owner.id).await;
    assert_eq!(
        ctx.assign(&owner, document, label).await,
        StatusCode::CREATED
    );
    let (status, saved) = ctx
        .send(
            "PATCH",
            &format!("/api/metadata/documents/{document}"),
            Some(&owner.token),
            Some(json!({ "values": [{ "field_id": field_id, "value": "ACME" }] })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{saved:?}");

    // A viewer reads the document's metadata, including the shared label's field and value.
    let (status, read) = ctx
        .send(
            "GET",
            &format!("/api/metadata/documents/{document}"),
            Some(&viewer.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{read:?}");
    assert!(read["fields"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["id"] == field_id.as_str()));
    assert!(read["values"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["field_id"] == field_id.as_str() && v["value"] == "ACME"));

    // The field is listed for administrators and for members of a granted group.
    for token in [&admin.token, &viewer.token, &owner.token] {
        let (status, fields) = ctx
            .send("GET", "/api/metadata/fields", Some(token), None)
            .await;
        assert_eq!(status, StatusCode::OK, "{fields:?}");
        assert!(fields
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["id"] == field_id.as_str()));
    }
}

#[tokio::test]
async fn a_contributor_edits_all_metadata_of_a_shared_document() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin().await;
    let owner = ctx.user().await;
    let contributor = ctx.user().await;
    let viewer = ctx.user().await;

    let contributors = ctx
        .group(&admin, "Contributors", &[&owner, &contributor])
        .await;
    let viewers = ctx.group(&admin, "Viewers", &[&viewer]).await;
    let label = ctx.shared_label(&admin, "Invoices").await;
    let (status, body) = ctx
        .send(
            "PUT",
            &format!("/api/labels/{label}/grants"),
            Some(&admin.token),
            Some(json!({ "grants": [
                { "group_id": contributors, "role": "contributor" },
                { "group_id": viewers, "role": "viewer" }
            ] })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body:?}");

    let document = ctx.document(owner.id).await;
    assert_eq!(
        ctx.assign(&owner, document, label).await,
        StatusCode::CREATED
    );

    // One general field of the owner and one field of the shared label.
    let (status, field) = ctx
        .send(
            "POST",
            "/api/metadata/fields",
            Some(&owner.token),
            Some(json!({ "name": "Owner field", "field_type": "text" })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{field:?}");
    let owner_field = field["id"].as_str().unwrap().to_string();
    let (status, field) = ctx
        .send(
            "POST",
            "/api/metadata/fields",
            Some(&admin.token),
            Some(json!({ "name": "Shared field", "field_type": "text", "label_id": label })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{field:?}");
    let shared_field = field["id"].as_str().unwrap().to_string();

    let values = json!({ "values": [
        { "field_id": owner_field, "value": "Owner A" },
        { "field_id": shared_field, "value": "Shared A" }
    ] });
    let (status, saved) = ctx
        .send(
            "PATCH",
            &format!("/api/metadata/documents/{document}"),
            Some(&contributor.token),
            Some(values.clone()),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{saved:?}");
    for (field, value) in [(&owner_field, "Owner A"), (&shared_field, "Shared A")] {
        assert!(saved["values"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["field_id"] == field.as_str() && v["value"] == value));
    }

    // Bulk changes work for the contributor; a viewer can change nothing.
    let bulk = json!({ "document_ids": [document], "values": [
        { "field_id": shared_field, "value": "Shared B" }
    ] });
    let (status, changed) = ctx
        .send(
            "POST",
            "/api/metadata/bulk/documents",
            Some(&contributor.token),
            Some(bulk.clone()),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{changed:?}");
    assert_eq!(changed["documents_updated"], 1);
    let (status, _) = ctx
        .send(
            "PATCH",
            &format!("/api/metadata/documents/{document}"),
            Some(&viewer.token),
            Some(values),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = ctx
        .send(
            "POST",
            "/api/metadata/bulk/documents",
            Some(&viewer.token),
            Some(bulk),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Removing the contributor from its group revokes the permission.
    let (status, _) = ctx
        .send(
            "DELETE",
            &format!("/api/groups/{contributors}/members/{}", contributor.id),
            Some(&admin.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = ctx
        .send(
            "PATCH",
            &format!("/api/metadata/documents/{document}"),
            Some(&contributor.token),
            Some(json!({ "values": [{ "field_id": shared_field, "value": "Shared C" }] })),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn only_administrators_manage_shared_labels_and_grants() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin().await;
    let user = ctx.user().await;
    let group = ctx.group(&admin, "Finance", &[&user]).await;
    let label = ctx.shared_label(&admin, "Invoices").await;
    ctx.grant(&admin, label, group, "viewer").await;

    let (status, _) = ctx
        .send(
            "POST",
            "/api/labels/shared",
            Some(&user.token),
            Some(json!({ "name": "Secret", "color": "#0969da" })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) = ctx
        .send(
            "GET",
            &format!("/api/labels/{label}/grants"),
            Some(&user.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) = ctx
        .send(
            "PUT",
            &format!("/api/labels/{label}/grants"),
            Some(&user.token),
            Some(json!({ "grants": [] })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // A member may see the shared label but not change or delete it.
    let (status, body) = ctx
        .send(
            "PUT",
            &format!("/api/labels/{label}"),
            Some(&user.token),
            Some(json!({ "name": "Renamed" })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body:?}");
    assert_eq!(body["code"], "LABEL_SHARED_ADMIN_ONLY");

    let (status, _) = ctx
        .send(
            "DELETE",
            &format!("/api/labels/{label}"),
            Some(&user.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // An administrator may.
    let (status, body) = ctx
        .send(
            "PUT",
            &format!("/api/labels/{label}"),
            Some(&admin.token),
            Some(json!({ "name": "Invoices 2026" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body:?}");
    assert_eq!(body["name"], "Invoices 2026");
    assert_eq!(body["kind"], "shared");
}

#[tokio::test]
async fn grants_must_name_existing_groups_once() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin().await;
    let label = ctx.shared_label(&admin, "Invoices").await;
    let group = ctx.group(&admin, "Finance", &[]).await;

    let (status, body) = ctx
        .send(
            "PUT",
            &format!("/api/labels/{label}/grants"),
            Some(&admin.token),
            Some(json!({ "grants": [{ "group_id": Uuid::new_v4(), "role": "viewer" }] })),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body:?}");
    assert_eq!(body["code"], "LABEL_GRANT_GROUP_NOT_FOUND");

    let (status, body) = ctx
        .send(
            "PUT",
            &format!("/api/labels/{label}/grants"),
            Some(&admin.token),
            Some(json!({ "grants": [
                { "group_id": group, "role": "viewer" },
                { "group_id": group, "role": "contributor" }
            ] })),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body:?}");
    assert_eq!(body["code"], "LABEL_GRANT_INVALID_ROLE");

    // A personal label has no grants.
    let (status, personal) = ctx
        .send(
            "POST",
            "/api/labels",
            Some(&admin.token),
            Some(json!({ "name": "Mine", "color": "#0969da" })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{personal:?}");
    let personal_id = personal["id"].as_str().unwrap();
    let (status, _) = ctx
        .send(
            "GET",
            &format!("/api/labels/{personal_id}/grants"),
            Some(&admin.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_owner_keeps_its_published_label_after_losing_the_contributor_role() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin().await;
    let owner = ctx.user().await;

    let contributors = ctx.group(&admin, "Contributors", &[&owner]).await;
    let viewers = ctx.group(&admin, "Viewers", &[&owner]).await;
    let label = ctx.shared_label(&admin, "Invoices").await;
    ctx.grant(&admin, label, contributors, "contributor").await;

    let document = ctx.document(owner.id).await;
    assert_eq!(
        ctx.assign(&owner, document, label).await,
        StatusCode::CREATED
    );

    // The administrator moves the owner to viewer only.
    ctx.grant(&admin, label, viewers, "viewer").await;

    // Replacing the labels keeps the shared label that was already on the document.
    let (status, personal) = ctx
        .send(
            "POST",
            "/api/labels",
            Some(&owner.token),
            Some(json!({ "name": "Mine", "color": "#0969da" })),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{personal:?}");
    let personal_id: Uuid = personal["id"].as_str().unwrap().parse().unwrap();

    let (status, body) = ctx
        .send(
            "PUT",
            &format!("/api/labels/documents/{document}"),
            Some(&owner.token),
            Some(json!({ "label_ids": [label, personal_id] })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body:?}");

    // But a shared label the owner only views cannot be put on the document for the first time.
    let other = ctx.shared_label(&admin, "Contracts").await;
    ctx.grant(&admin, other, viewers, "viewer").await;
    let (status, _) = ctx
        .send(
            "PUT",
            &format!("/api/labels/documents/{document}"),
            Some(&owner.token),
            Some(json!({ "label_ids": [other] })),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn removing_a_grant_a_group_or_the_label_revokes_visibility() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin().await;
    let owner = ctx.user().await;
    let viewer = ctx.user().await;

    let contributors = ctx.group(&admin, "Contributors", &[&owner]).await;
    let viewers = ctx.group(&admin, "Viewers", &[&viewer]).await;
    let label = ctx.shared_label(&admin, "Invoices").await;
    ctx.grant(&admin, label, contributors, "contributor").await;
    ctx.grant(&admin, label, viewers, "viewer").await;

    let document = ctx.document(owner.id).await;
    assert_eq!(
        ctx.assign(&owner, document, label).await,
        StatusCode::CREATED
    );

    assert_eq!(
        ctx.document_status(&viewer.token, document).await,
        StatusCode::OK
    );

    // The grant goes, the document goes.
    let (status, _) = ctx
        .send(
            "PUT",
            &format!("/api/labels/{label}/grants"),
            Some(&admin.token),
            Some(json!({ "grants": [{ "group_id": contributors, "role": "contributor" }] })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        ctx.document_status(&viewer.token, document).await,
        StatusCode::NOT_FOUND
    );

    // Grant it again, then delete the group.
    ctx.grant(&admin, label, viewers, "viewer").await;
    assert_eq!(
        ctx.document_status(&viewer.token, document).await,
        StatusCode::OK
    );
    let (status, _) = ctx
        .send(
            "DELETE",
            &format!("/api/groups/{viewers}"),
            Some(&admin.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        ctx.document_status(&viewer.token, document).await,
        StatusCode::NOT_FOUND
    );

    // A new group of the same viewer sees the document until the label is deleted.
    let viewers = ctx.group(&admin, "Viewers again", &[&viewer]).await;
    ctx.grant(&admin, label, viewers, "viewer").await;
    assert_eq!(
        ctx.document_status(&viewer.token, document).await,
        StatusCode::OK
    );
    let (status, _) = ctx
        .send(
            "DELETE",
            &format!("/api/labels/{label}"),
            Some(&admin.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        ctx.document_status(&viewer.token, document).await,
        StatusCode::NOT_FOUND
    );
}
