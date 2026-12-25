use axum::http::StatusCode;
use serde_json::{json, Value};

use readur::test_utils::TestContext;

#[path = "support/metadata.rs"]
mod support;
use support::*;

#[tokio::test]
async fn label_metadata_roundtrip_lists_updates_and_cascades() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;

    let invoice_label = create_label(&ctx, &token, "Factura").await;
    let supplier = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let invoice_date = create_field(&ctx, &token, None, "Fecha factura", "date", None).await;
    let currency = create_field(
        &ctx,
        &token,
        None,
        "Moneda",
        "select",
        Some(vec!["EUR", "USD"]),
    )
    .await;
    let invoice_number = create_field(
        &ctx,
        &token,
        Some(invoice_label),
        "Nº factura",
        "text",
        None,
    )
    .await;
    let amount = create_field(&ctx, &token, Some(invoice_label), "Importe", "number", None).await;
    let nif = create_field(&ctx, &token, Some(invoice_label), "NIF", "text", None).await;

    let (status, fields) = call(&ctx, "GET", "/api/metadata/fields", None, Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    let fields = fields.as_array().unwrap();
    assert_eq!(fields.len(), 6);
    assert_eq!(fields[0]["label_id"], Value::Null);
    assert_eq!(fields[3]["label_id"], json!(invoice_label));

    let metadata = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(metadata["fields"].as_array().unwrap().len(), 3);

    set_labels(&ctx, &token, document_id, &[invoice_label]).await;
    let metadata = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(metadata["fields"].as_array().unwrap().len(), 6);
    assert_eq!(metadata["values"].as_array().unwrap().len(), 0);

    let (status, saved) = set_metadata(
        &ctx,
        &token,
        document_id,
        json!([
            { "field_id": supplier, "value": "ACME" },
            { "field_id": invoice_date, "value": "2026-12-23" },
            { "field_id": currency, "value": "EUR" },
            { "field_id": invoice_number, "value": "F-2026-001" },
            { "field_id": amount, "value": 12.5 },
            { "field_id": nif, "value": "B12345678" }
        ]),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let values = values_by_field(&saved);
    assert_eq!(values.get(&supplier.to_string()), Some(&json!("ACME")));
    assert_eq!(
        values.get(&invoice_date.to_string()),
        Some(&json!("2026-12-23"))
    );
    assert_eq!(values.get(&currency.to_string()), Some(&json!("EUR")));
    assert_eq!(values.get(&amount.to_string()), Some(&json!(12.5)));
    assert_eq!(values.get(&nif.to_string()), Some(&json!("B12345678")));

    let (status, document) = call(
        &ctx,
        "GET",
        &format!("/api/documents/{document_id}"),
        None,
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{document}");
    assert!(document["labels"]
        .as_array()
        .unwrap()
        .iter()
        .any(|label| label["id"] == json!(invoice_label)));

    let (status, error) = set_metadata(
        &ctx,
        &token,
        document_id,
        json!([{ "field_id": amount, "value": "12.5" }]),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(error["code"], "METADATA_INVALID_VALUE");
    let (status, error) = set_metadata(
        &ctx,
        &token,
        document_id,
        json!([{ "field_id": currency, "value": "GBP" }]),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(error["code"], "METADATA_INVALID_VALUE");

    let other_document = create_document(&ctx, user_id).await;
    let (status, error) = set_metadata(
        &ctx,
        &token,
        other_document,
        json!([{ "field_id": amount, "value": 12.5 }]),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(error["code"], "METADATA_FIELD_NOT_APPLICABLE");
    let (status, error) = set_metadata(
        &ctx,
        &token,
        other_document,
        json!([{ "field_id": supplier, "value": "A" }, { "field_id": supplier, "value": "B" }]),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{error}");
    assert_eq!(error["code"], "METADATA_DUPLICATE_FIELD_VALUE");

    // Removing the label hides its fields and values; reattaching restores the stored values.
    set_labels(&ctx, &token, document_id, &[]).await;
    let hidden = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(hidden["fields"].as_array().unwrap().len(), 3);
    assert_eq!(hidden["values"].as_array().unwrap().len(), 3);
    assert!(!values_by_field(&hidden).contains_key(&amount.to_string()));
    set_labels(&ctx, &token, document_id, &[invoice_label]).await;
    let visible = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(visible["fields"].as_array().unwrap().len(), 6);
    assert_eq!(visible["values"].as_array().unwrap().len(), 6);

    // Only the listed value changes.
    let (status, saved) = set_metadata(
        &ctx,
        &token,
        document_id,
        json!([{ "field_id": supplier, "value": "ACME SL" }]),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    let values = values_by_field(&saved);
    assert_eq!(values.len(), 6);
    assert_eq!(values.get(&supplier.to_string()), Some(&json!("ACME SL")));

    // Other users cannot read or change these fields, nor attach a field to a foreign label.
    let (_, other_token) = create_user_and_token(&ctx).await;
    for (method, uri, body) in [
        ("GET", format!("/api/metadata/fields/{supplier}"), None),
        (
            "PUT",
            format!("/api/metadata/fields/{supplier}"),
            Some(json!({ "name": "Robado" })),
        ),
        ("DELETE", format!("/api/metadata/fields/{supplier}"), None),
    ] {
        let (status, error) = call(&ctx, method, &uri, body, Some(&other_token)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}: {error}");
        assert_eq!(error["code"], "METADATA_FIELD_NOT_FOUND");
    }
    let (status, error) = call(
        &ctx,
        "POST",
        "/api/metadata/fields",
        Some(json!({ "label_id": invoice_label, "name": "Robado", "field_type": "text" })),
        Some(&other_token),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{error}");
    assert_eq!(error["code"], "METADATA_LABEL_NOT_FOUND");
    let (status, error) = set_metadata(
        &ctx,
        &other_token,
        document_id,
        json!([{ "field_id": supplier, "value": "Robado" }]),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{error}");
    assert_eq!(error["code"], "METADATA_DOCUMENT_NOT_FOUND");

    // Administrators read the owner's fields and values but cannot edit them.
    let (_, admin_token) = create_admin_and_token(&ctx).await;
    let (status, metadata) = call(
        &ctx,
        "GET",
        &format!("/api/metadata/documents/{document_id}"),
        None,
        Some(&admin_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{metadata}");
    assert_eq!(metadata["fields"].as_array().unwrap().len(), 6);
    let values = values_by_field(&metadata);
    assert_eq!(values.get(&nif.to_string()), Some(&json!("B12345678")));
    let (status, error) = set_metadata(&ctx, &admin_token, document_id, json!([])).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{error}");
    assert_eq!(error["code"], "METADATA_DOCUMENT_NOT_FOUND");

    // Public shared links expose no custom metadata values, although the document has some now.
    let (status, link) = call(
        &ctx,
        "POST",
        "/api/shared/links",
        Some(json!({ "document_id": document_id })),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{link}");
    let share_token = link["token"].as_str().unwrap();
    let (status, shared) = call(
        &ctx,
        "GET",
        &format!("/api/public/shared/{share_token}"),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{shared}");
    let text = shared.to_string();
    assert!(!text.contains("B12345678"));
    assert!(!text.contains("ACME"));

    // Deleting the label cascades its fields and values; deleting a field removes its values.
    let (status, _) = call(
        &ctx,
        "DELETE",
        &format!("/api/labels/{invoice_label}"),
        None,
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let metadata = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(metadata["fields"].as_array().unwrap().len(), 3);
    let values = values_by_field(&metadata);
    assert_eq!(values.len(), 3);
    assert_eq!(values.get(&supplier.to_string()), Some(&json!("ACME SL")));
    let label_fields: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM metadata_fields WHERE label_id = $1")
            .bind(invoice_label)
            .fetch_one(&ctx.state().db.pool)
            .await
            .unwrap();
    assert_eq!(label_fields, 0);

    let (status, _) = call(
        &ctx,
        "DELETE",
        &format!("/api/metadata/fields/{supplier}"),
        None,
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let metadata = document_metadata(&ctx, &token, document_id).await;
    assert_eq!(metadata["fields"].as_array().unwrap().len(), 2);
    let values = values_by_field(&metadata);
    assert_eq!(values.len(), 2);
    assert!(!values.contains_key(&supplier.to_string()));
}

#[tokio::test]
async fn duplicate_field_names_and_user_limits_are_enforced() {
    let ctx = TestContext::new().await;
    let (_, token) = create_user_and_token(&ctx).await;
    let label = create_label(&ctx, &token, "Factura").await;

    let general = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let (status, error) = call(
        &ctx,
        "POST",
        "/api/metadata/fields",
        Some(json!({ "name": "Proveedor", "field_type": "text" })),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["code"], "METADATA_DUPLICATE_FIELD_NAME");

    // The same name is allowed in a label's scope, but not twice in that scope.
    let label_field = create_field(&ctx, &token, Some(label), "Proveedor", "text", None).await;
    let (status, error) = call(
        &ctx,
        "POST",
        "/api/metadata/fields",
        Some(json!({ "label_id": label, "name": "Proveedor", "field_type": "text" })),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["code"], "METADATA_DUPLICATE_FIELD_NAME");

    // Renaming within a scope into an existing name conflicts.
    let (status, response) = call(
        &ctx,
        "PUT",
        &format!("/api/metadata/fields/{general}"),
        Some(json!({ "name": "NIF" })),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    let (status, response) = call(
        &ctx,
        "PUT",
        &format!("/api/metadata/fields/{label_field}"),
        Some(json!({ "name": "NIF" })),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    let importer = create_field(&ctx, &token, Some(label), "Importe", "number", None).await;
    let (status, error) = call(
        &ctx,
        "PUT",
        &format!("/api/metadata/fields/{importer}"),
        Some(json!({ "name": "NIF" })),
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["code"], "METADATA_DUPLICATE_FIELD_NAME");

    // Concurrent creates at one below the limit only let one through, then the next is refused.
    let (limit_user_id, limit_token) = create_user_and_token(&ctx).await;
    sqlx::query(
        "INSERT INTO metadata_fields (user_id, name, field_type) \
         SELECT $1, 'Campo ' || g, 'text' FROM generate_series(1, 199) g",
    )
    .bind(limit_user_id)
    .execute(&ctx.state().db.pool)
    .await
    .unwrap();
    let ((first_status, first_body), (second_status, second_body)) = tokio::join!(
        call(
            &ctx,
            "POST",
            "/api/metadata/fields",
            Some(json!({ "name": "Uno", "field_type": "text" })),
            Some(&limit_token),
        ),
        call(
            &ctx,
            "POST",
            "/api/metadata/fields",
            Some(json!({ "name": "Dos", "field_type": "text" })),
            Some(&limit_token),
        )
    );
    let (created_status, conflict_status, conflict_body) = if first_status == StatusCode::CREATED {
        (first_status, second_status, &second_body)
    } else {
        (second_status, first_status, &first_body)
    };
    assert_eq!(
        created_status,
        StatusCode::CREATED,
        "{first_body} {second_body}"
    );
    assert_eq!(conflict_status, StatusCode::CONFLICT, "{conflict_body}");
    assert_eq!(conflict_body["code"], "METADATA_MAX_FIELDS_REACHED");
    let limit_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM metadata_fields WHERE user_id = $1")
            .bind(limit_user_id)
            .fetch_one(&ctx.state().db.pool)
            .await
            .unwrap();
    assert_eq!(limit_count, 200);

    let (status, error) = call(
        &ctx,
        "POST",
        "/api/metadata/fields",
        Some(json!({ "name": "Uno más", "field_type": "text" })),
        Some(&limit_token),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{error}");
    assert_eq!(error["code"], "METADATA_MAX_FIELDS_REACHED");
}

#[tokio::test]
async fn mcp_metadata_tools_list_read_and_change_values() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let label = create_label(&ctx, &token, "Factura").await;
    let currency = create_field(
        &ctx,
        &token,
        None,
        "Moneda",
        "select",
        Some(vec!["EUR", "USD"]),
    )
    .await;
    let paid = create_field(&ctx, &token, Some(label), "Pagada", "boolean", None).await;
    set_labels(&ctx, &token, document_id, &[label]).await;

    let schema = ctx
        .mcp_call_tool(&token, "list_metadata_schema", json!({}))
        .await;
    assert_eq!(schema["isError"], json!(false), "{schema}");
    let text = schema["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("Factura"), "{schema}");
    assert!(text.contains("applies to label Factura"), "{schema}");
    assert!(text.contains("applies to all documents"), "{schema}");

    let set = ctx
        .mcp_call_tool(
            &token,
            "set_document_metadata",
            json!({
                "document_id": document_id,
                "values": [
                    { "field_id": currency, "value": "EUR" },
                    { "field_id": paid, "value": true }
                ]
            }),
        )
        .await;
    assert_eq!(set["isError"], json!(false), "{set}");
    assert_eq!(
        set["structuredContent"]["values"].as_array().unwrap().len(),
        2
    );

    let get = ctx
        .mcp_call_tool(
            &token,
            "get_document_metadata",
            json!({ "document_id": document_id }),
        )
        .await;
    assert_eq!(get["isError"], json!(false), "{get}");
    let values = values_by_field(&get["structuredContent"]);
    assert_eq!(values.get(&currency.to_string()), Some(&json!("EUR")));
    assert_eq!(values.get(&paid.to_string()), Some(&json!(true)));

    // Invalid value and inapplicable label field are tool errors.
    let bad_value = ctx
        .mcp_call_tool(
            &token,
            "set_document_metadata",
            json!({ "document_id": document_id, "values": [{ "field_id": currency, "value": "GBP" }] }),
        )
        .await;
    assert_eq!(bad_value["isError"], json!(true), "{bad_value}");
    set_labels(&ctx, &token, document_id, &[]).await;
    let not_applicable = ctx
        .mcp_call_tool(
            &token,
            "set_document_metadata",
            json!({ "document_id": document_id, "values": [{ "field_id": paid, "value": true }] }),
        )
        .await;
    assert_eq!(not_applicable["isError"], json!(true), "{not_applicable}");
    set_labels(&ctx, &token, document_id, &[label]).await;

    let (_, other_token) = create_user_and_token(&ctx).await;
    let foreign = ctx
        .mcp_call_tool(
            &other_token,
            "set_document_metadata",
            json!({ "document_id": document_id, "values": [] }),
        )
        .await;
    assert_eq!(foreign["isError"], json!(true), "{foreign}");

    let (_, admin_token) = create_admin_and_token(&ctx).await;
    let admin_read = ctx
        .mcp_call_tool(
            &admin_token,
            "get_document_metadata",
            json!({ "document_id": document_id }),
        )
        .await;
    assert_eq!(admin_read["isError"], json!(false), "{admin_read}");
}

#[tokio::test]
async fn saving_metadata_keeps_values_hidden_by_a_removed_label() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let invoice = create_label(&ctx, &token, "Factura").await;
    let supplier = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let amount = create_field(&ctx, &token, Some(invoice), "Importe", "number", None).await;

    set_labels(&ctx, &token, document_id, &[invoice]).await;
    let both = json!([
        { "field_id": supplier, "value": "ACME" },
        { "field_id": amount, "value": 12.5 }
    ]);
    let (status, saved) = set_metadata(&ctx, &token, document_id, both).await;
    assert_eq!(status, StatusCode::OK, "{saved}");

    // While the label is off the caller cannot see the amount, so a save must not drop it.
    set_labels(&ctx, &token, document_id, &[]).await;
    let visible = json!([{ "field_id": supplier, "value": "ACME SL" }]);
    let (status, saved) = set_metadata(&ctx, &token, document_id, visible).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["values"].as_array().unwrap().len(), 1);

    set_labels(&ctx, &token, document_id, &[invoice]).await;
    let restored = values_by_field(&document_metadata(&ctx, &token, document_id).await);
    assert_eq!(restored.get(&supplier.to_string()), Some(&json!("ACME SL")));
    assert_eq!(restored.get(&amount.to_string()), Some(&json!(12.5)));

    // An empty list changes nothing and returns the current metadata.
    let (status, saved) = set_metadata(&ctx, &token, document_id, json!([])).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(values_by_field(&saved), restored);
}

#[tokio::test]
async fn the_longest_text_value_is_stored_and_filterable_in_any_script() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let notes = create_field(&ctx, &token, None, "Notas", "text", None).await;

    // 2000 varied three-byte characters: 6000 bytes that barely compress.
    let mut state = 7u32;
    let text: String = (0..2000)
        .map(|_| {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            char::from_u32(0x4E00 + (state >> 16) % 20_000).unwrap()
        })
        .collect();
    let values = json!([{ "field_id": notes, "value": text }]);
    let (status, saved) = set_metadata(&ctx, &token, document_id, values).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["values"][0]["value"], json!(text));

    let filters = readur::models::DocumentFilters {
        metadata: Some(vec![readur::models::MetadataCondition {
            field_id: notes,
            op: readur::models::MetadataOp::Contains,
            value: Some(json!(text.chars().take(255).collect::<String>())),
        }]),
        ..Default::default()
    };
    assert!(filters.validate().is_ok());
    let found = ctx
        .state()
        .db
        .count_documents_filtered(user_id, readur::models::UserRole::User, &filters)
        .await
        .unwrap();
    assert_eq!(found, 1);
}

#[tokio::test]
async fn setting_metadata_leaves_the_document_timestamp_alone() {
    let ctx = TestContext::new().await;
    let (user_id, token) = create_user_and_token(&ctx).await;
    let document_id = create_document(&ctx, user_id).await;
    let supplier = create_field(&ctx, &token, None, "Proveedor", "text", None).await;
    let updated_at = || async {
        sqlx::query_scalar::<_, chrono::DateTime<chrono::Utc>>(
            "SELECT updated_at FROM documents WHERE id = $1",
        )
        .bind(document_id)
        .fetch_one(&ctx.state().db.pool)
        .await
        .unwrap()
    };

    // OCR monitoring reads documents.updated_at, so like label edits this must not move it.
    let before = updated_at().await;
    let values = json!([{ "field_id": supplier, "value": "ACME" }]);
    let (status, saved) = set_metadata(&ctx, &token, document_id, values).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(updated_at().await, before);
}

#[tokio::test]
async fn unknown_keys_of_a_field_definition_are_refused() {
    let ctx = TestContext::new().await;
    let (_, token) = create_user_and_token(&ctx).await;
    let label = create_label(&ctx, &token, "Factura").await;
    let field = create_field(&ctx, &token, None, "Importe", "number", None).await;
    let fields = "/api/metadata/fields";
    let one = format!("{fields}/{field}");
    let (_, before) = call(&ctx, "GET", fields, None, Some(&token)).await;

    for (method, uri, body) in [
        (
            "POST",
            fields,
            json!({ "name": "NIF", "field_type": "text", "labelId": label }),
        ),
        ("PUT", &one, json!({ "field_type": "text" })),
        ("PUT", &one, json!({ "name": "Total", "label_id": label })),
    ] {
        let (status, error) = call(&ctx, method, uri, Some(body), Some(&token)).await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{method}: {error}"
        );
    }
    let (_, after) = call(&ctx, "GET", fields, None, Some(&token)).await;
    assert_eq!(after, before);
}

#[tokio::test]
async fn options_the_settings_dialog_cannot_round_trip_are_rejected() {
    let ctx = TestContext::new().await;
    let (_, token) = create_user_and_token(&ctx).await;
    for option in [" EUR", "EUR ", "EUR\nUSD", "EUR\rUSD"] {
        let (status, error) = call(
            &ctx,
            "POST",
            "/api/metadata/fields",
            Some(json!({ "name": "Moneda", "field_type": "select", "options": [option] })),
            Some(&token),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{option:?}: {error}");
        assert_eq!(error["code"], "METADATA_INVALID_OPTIONS");
    }
}
