use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::{auth::AuthUser, errors::metadata::MetadataError, AppState};

pub use crate::models::metadata::{
    BulkUpdateDocumentMetadataRequest, BulkUpdateDocumentMetadataResponse, CreateMetadataField,
    DocumentMetadataResponse, MetadataField, UpdateDocumentMetadataRequest, UpdateMetadataField,
};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/fields",
            get(list_metadata_fields).post(create_metadata_field),
        )
        .route(
            "/fields/{id}",
            get(get_metadata_field)
                .put(update_metadata_field)
                .delete(delete_metadata_field),
        )
        .route(
            "/documents/{document_id}",
            get(get_document_metadata).patch(update_document_metadata),
        )
        .route("/bulk/documents", post(bulk_update_document_metadata))
}

#[utoipa::path(
    get,
    path = "/api/metadata/fields",
    tag = "metadata",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "The user's metadata fields, including those scoped to shared labels", body = Vec<MetadataField>),
    )
)]
pub async fn list_metadata_fields(
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
) -> Result<Json<Vec<MetadataField>>, MetadataError> {
    state
        .db
        .list_metadata_fields(auth_user.user.id, auth_user.user.role)
        .await
        .map(Json)
}

#[utoipa::path(
    post,
    path = "/api/metadata/fields",
    tag = "metadata",
    security(("bearer_auth" = [])),
    request_body = CreateMetadataField,
    responses(
        (status = 201, description = "Metadata field created", body = MetadataField),
        (status = 400, description = "Invalid metadata field"),
        (status = 404, description = "Label not found; a shared label can only scope fields for an administrator"),
        (status = 409, description = "Duplicate name or limit reached"),
        (status = 422, description = "Body lacks a required field, has an unknown one, or one of the wrong type"),
    )
)]
pub async fn create_metadata_field(
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
    Json(payload): Json<CreateMetadataField>,
) -> Result<(StatusCode, Json<MetadataField>), MetadataError> {
    payload.validate()?;
    let field = state
        .db
        .create_metadata_field(auth_user.user.id, auth_user.user.role, &payload)
        .await?
        .ok_or(MetadataError::LabelNotFound)?;
    Ok((StatusCode::CREATED, Json(field)))
}

#[utoipa::path(
    get,
    path = "/api/metadata/fields/{id}",
    tag = "metadata",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Metadata field ID")),
    responses(
        (status = 200, description = "Metadata field details", body = MetadataField),
        (status = 404, description = "Metadata field not found"),
    )
)]
pub async fn get_metadata_field(
    Path(field_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
) -> Result<Json<MetadataField>, MetadataError> {
    state
        .db
        .get_metadata_field_for_user(field_id, auth_user.user.id, auth_user.user.role)
        .await?
        .map(Json)
        .ok_or(MetadataError::FieldNotFound)
}

#[utoipa::path(
    put,
    path = "/api/metadata/fields/{id}",
    tag = "metadata",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Metadata field ID")),
    request_body = UpdateMetadataField,
    responses(
        (status = 200, description = "Metadata field updated", body = MetadataField),
        (status = 400, description = "Invalid metadata field"),
        (status = 404, description = "Metadata field not found"),
        (status = 409, description = "Duplicate name or option in use"),
        (status = 422, description = "Body has an unknown field, such as `field_type` or `label_id`, or one of the wrong type"),
    )
)]
pub async fn update_metadata_field(
    Path(field_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
    Json(payload): Json<UpdateMetadataField>,
) -> Result<Json<MetadataField>, MetadataError> {
    payload.validate()?;
    state
        .db
        .update_metadata_field(field_id, auth_user.user.id, auth_user.user.role, &payload)
        .await
        .map(Json)
}

#[utoipa::path(
    delete,
    path = "/api/metadata/fields/{id}",
    tag = "metadata",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Metadata field ID")),
    responses(
        (status = 204, description = "Metadata field deleted"),
        (status = 404, description = "Metadata field not found"),
    )
)]
pub async fn delete_metadata_field(
    Path(field_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
) -> Result<StatusCode, MetadataError> {
    if state
        .db
        .delete_metadata_field_for_user(field_id, auth_user.user.id, auth_user.user.role)
        .await?
    {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(MetadataError::FieldNotFound)
    }
}

#[utoipa::path(
    get,
    path = "/api/metadata/documents/{document_id}",
    tag = "metadata",
    security(("bearer_auth" = [])),
    params(("document_id" = Uuid, Path, description = "Document ID")),
    responses(
        (status = 200, description = "Applicable fields and stored values", body = DocumentMetadataResponse),
        (status = 404, description = "Document not found or not visible"),
    )
)]
pub async fn get_document_metadata(
    Path(document_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
) -> Result<Json<DocumentMetadataResponse>, MetadataError> {
    let document = state
        .db
        .get_document_by_id(document_id, auth_user.user.id, auth_user.user.role)
        .await
        .map_err(|e| {
            tracing::error!("Failed to load document for metadata: {}", e);
            MetadataError::Internal
        })?
        .ok_or(MetadataError::DocumentNotFound)?;
    let metadata = state
        .db
        .get_document_metadata_for_owner(document.user_id, document_id)
        .await?;
    Ok(Json(metadata))
}

#[utoipa::path(
    patch,
    path = "/api/metadata/documents/{document_id}",
    tag = "metadata",
    security(("bearer_auth" = [])),
    params(("document_id" = Uuid, Path, description = "Document ID")),
    request_body = UpdateDocumentMetadataRequest,
    responses(
        (status = 200, description = "Applicable fields and stored values after the update", body = DocumentMetadataResponse),
        (status = 400, description = "Invalid value or field not applicable; nothing was changed"),
        (status = 404, description = "Document not found or not editable, or metadata field not found; nothing was changed"),
        (status = 422, description = "Body lacks a required field, has an unknown one, or one of the wrong type"),
    )
)]
pub async fn update_document_metadata(
    Path(document_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
    Json(payload): Json<UpdateDocumentMetadataRequest>,
) -> Result<Json<DocumentMetadataResponse>, MetadataError> {
    state
        .db
        .update_document_metadata_for_user(
            document_id,
            auth_user.user.id,
            auth_user.user.role,
            &payload.values,
        )
        .await
        .map(Json)
}

#[utoipa::path(
    post,
    path = "/api/metadata/bulk/documents",
    tag = "metadata",
    security(("bearer_auth" = [])),
    request_body = BulkUpdateDocumentMetadataRequest,
    responses(
        (status = 200, description = "Values changed on every listed document", body = BulkUpdateDocumentMetadataResponse),
        (status = 400, description = "Invalid value, field not applicable to every document, or too many documents; nothing was changed"),
        (status = 404, description = "Document not found or not editable, or metadata field not found; nothing was changed"),
        (status = 422, description = "Body lacks a required field, has an unknown one, or one of the wrong type"),
    )
)]
pub async fn bulk_update_document_metadata(
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
    Json(payload): Json<BulkUpdateDocumentMetadataRequest>,
) -> Result<Json<BulkUpdateDocumentMetadataResponse>, MetadataError> {
    let documents_updated = state
        .db
        .bulk_update_document_metadata_for_user(
            &payload.document_ids,
            auth_user.user.id,
            auth_user.user.role,
            &payload.values,
        )
        .await?;
    Ok(Json(BulkUpdateDocumentMetadataResponse {
        documents_updated,
    }))
}
