use super::*;

#[tokio::test]
async fn shared_label_metadata_fields_are_managed_by_admins_and_filled_by_owners() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin().await;
    let owner = ctx.user().await;
    let viewer = ctx.user().await;

    let contributors = ctx.group(&admin, "Contributors", &[&owner]).await;
    let viewers = ctx.group(&admin, "Viewers", &[&viewer]).await;
    let label = ctx.shared_label(&admin, "Invoices").await;
    ctx.grant_all(
        &admin,
        label,
        &[(contributors, "contributor"), (viewers, "viewer")],
    )
    .await;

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
async fn deleting_the_admin_that_created_a_shared_metadata_field_keeps_it() {
    let ctx = Ctx::new().await;
    let admin = ctx.admin().await;
    let other_admin = ctx.admin().await;
    let owner = ctx.user().await;
    let group = ctx.group(&admin, "Contributors", &[&owner]).await;
    let label = ctx.shared_label(&admin, "Invoices").await;
    ctx.grant(&admin, label, group, "contributor").await;

    let body = json!({ "name": "Supplier", "field_type": "text", "label_id": label });
    let (status, field) = ctx
        .send(
            "POST",
            "/api/metadata/fields",
            Some(&admin.token),
            Some(body.clone()),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{field:?}");
    assert!(field["user_id"].is_null(), "{field:?}");
    let field_id = field["id"].as_str().unwrap().to_string();

    // Shared-label fields are unique per label, whoever the administrator is.
    let (status, _) = ctx
        .send(
            "POST",
            "/api/metadata/fields",
            Some(&other_admin.token),
            Some(body),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);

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

    ctx.ctx.state.db.delete_user(admin.id).await.unwrap();

    let (status, fields) = ctx
        .send("GET", "/api/metadata/fields", Some(&owner.token), None)
        .await;
    assert_eq!(status, StatusCode::OK, "{fields:?}");
    assert!(fields
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["id"] == field_id.as_str()));

    let (status, read) = ctx
        .send(
            "GET",
            &format!("/api/metadata/documents/{document}"),
            Some(&owner.token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{read:?}");
    assert!(read["values"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["field_id"] == field_id.as_str() && v["value"] == "ACME"));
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
