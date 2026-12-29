use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    auth::{AdminUser, AuthUser},
    db::{
        label_grants::{ReplaceGrantsOutcome, LABEL_SHARED_NAME_UNIQUE_INDEX},
        labels::{
            is_label_name_taken, BulkLabelMode, BulkLabelOutcome, LabelAssignOutcome,
            LabelRemoveOutcome, LabelReplaceOutcome,
        },
        unique_violation::violates_unique_constraint,
    },
    errors::label::LabelError,
    models::{
        label::LabelKind,
        label_grant::{LabelGrant, ReplaceLabelGrants},
        User, UserRole,
    },
    utils::bounds::MAX_BULK_IDS,
    AppState,
};

// The label API's request and response types live in `models::label`; re-exported here because
// they are this endpoint group's wire format.
pub use crate::models::label::{
    BulkUpdateRequest, CreateLabel, Label, LabelAssignment, LabelQuery, LabelWithRole, UpdateLabel,
};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(get_labels).post(create_label))
        .route("/shared", post(create_shared_label))
        .route(
            "/{id}",
            get(get_label).put(update_label).delete(delete_label),
        )
        .route(
            "/{id}/grants",
            get(list_label_grants).put(replace_label_grants),
        )
        .route(
            "/documents/{document_id}",
            get(get_document_labels).put(update_document_labels),
        )
        .route(
            "/documents/{document_id}/labels/{label_id}",
            post(add_document_label).delete(remove_document_label),
        )
        .route("/bulk/documents", post(bulk_update_document_labels))
}

/// Why a label may not be put on the caller's own documents.
enum AssignFailure {
    /// The caller can see the label but only as a viewer.
    NeedsContributor,
    /// The caller cannot see the label at all, or it does not exist.
    NotFound,
    /// The check itself failed.
    Internal,
}

/// Fails when one of `label_ids` is not a label the caller may assign: its own, or a shared label
/// it is a contributor of. A label the caller can only view is told apart from one it cannot see,
/// so a caller learns nothing about labels it has no access to.
async fn check_labels_assignable(
    state: &AppState,
    user: &User,
    label_ids: &[Uuid],
) -> Result<(), AssignFailure> {
    let mut unique = label_ids.to_vec();
    unique.sort_unstable();
    unique.dedup();

    let assignable = state
        .db
        .assignable_label_ids(&unique, user.id, user.role)
        .await
        .map_err(|e| {
            tracing::error!("Failed to verify label assignment: {}", e);
            AssignFailure::Internal
        })?;
    if assignable.len() == unique.len() {
        return Ok(());
    }
    if user.role == UserRole::Admin {
        // An administrator may assign every shared label, so whatever is left is not visible.
        return Err(AssignFailure::NotFound);
    }
    let roles = state
        .db
        .effective_label_roles(&unique, user.id, user.role)
        .await
        .map_err(|e| {
            tracing::error!("Failed to verify label assignment: {}", e);
            AssignFailure::Internal
        })?;
    if unique
        .iter()
        .any(|id| !assignable.contains(id) && roles.contains_key(id))
    {
        return Err(AssignFailure::NeedsContributor);
    }
    Err(AssignFailure::NotFound)
}

fn assign_failure_status(failure: AssignFailure, not_found: StatusCode) -> StatusCode {
    match failure {
        AssignFailure::NeedsContributor => StatusCode::FORBIDDEN,
        AssignFailure::NotFound => not_found,
        AssignFailure::Internal => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

/// Maps a failed shared-label insert/update to the REST error. Only a unique violation on the
/// shared-name index is a client error (409); everything else is a 500.
fn map_shared_label_write_error(e: sqlx::Error, name: &str) -> LabelError {
    if violates_unique_constraint(&e, LABEL_SHARED_NAME_UNIQUE_INDEX) {
        return LabelError::duplicate_name(name);
    }
    tracing::error!("Failed to save shared label: {}", e);
    LabelError::Internal
}

#[utoipa::path(
    get,
    path = "/api/labels",
    tag = "labels",
    security(("bearer_auth" = [])),
    params(LabelQuery),
    responses(
        (status = 200, description = "The caller's labels and the shared labels it has a grant on", body = Vec<LabelWithRole>),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_labels(
    Query(query): Query<LabelQuery>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
) -> Result<Json<Vec<LabelWithRole>>, StatusCode> {
    let user = &auth_user.user;
    let labels = state
        .db
        .list_labels(user.id, query.include_counts, user.role)
        .await
        .map_err(|e| {
            tracing::error!("Failed to fetch labels: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    let ids: Vec<Uuid> = labels.iter().map(|label| label.id).collect();
    let roles = state
        .db
        .effective_label_roles(&ids, user.id, user.role)
        .await
        .map_err(|e| {
            tracing::error!("Failed to fetch label roles: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(Json(
        labels
            .into_iter()
            .map(|label| {
                let role = roles.get(&label.id).copied();
                LabelWithRole::new(label, role)
            })
            .collect(),
    ))
}

#[utoipa::path(
    post,
    path = "/api/labels",
    tag = "labels",
    security(("bearer_auth" = [])),
    request_body = CreateLabel,
    responses(
        (status = 201, description = "Label created successfully", body = Label),
        (status = 400, description = "Invalid input"),
        (status = 409, description = "A label with this name already exists, or the label limit is reached"),
    )
)]
pub async fn create_label(
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
    Json(payload): Json<CreateLabel>,
) -> Result<(StatusCode, Json<Label>), LabelError> {
    payload.validate()?;
    state.db.ensure_label_capacity(auth_user.user.id).await?;

    let label = state
        .db
        .create_label(auth_user.user.id, &payload)
        .await
        .map_err(|e| {
            tracing::error!("Failed to create label: {}", e);
            if is_label_name_taken(&e) {
                LabelError::duplicate_name(payload.name.clone())
            } else {
                LabelError::Internal
            }
        })?;

    Ok((StatusCode::CREATED, Json(label)))
}

#[utoipa::path(
    post,
    path = "/api/labels/shared",
    tag = "labels",
    security(("bearer_auth" = [])),
    request_body = CreateLabel,
    responses(
        (status = 201, description = "Shared label created successfully; it grants nothing until groups are added to it", body = Label),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 409, description = "A shared label with this name already exists"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn create_shared_label(
    admin: AdminUser,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateLabel>,
) -> Result<(StatusCode, Json<Label>), LabelError> {
    payload.validate()?;
    let name = payload.name.clone();
    let label = state
        .db
        .create_shared_label(admin.user.id, &payload)
        .await
        .map_err(|e| map_shared_label_write_error(e, &name))?;
    Ok((StatusCode::CREATED, Json(label)))
}

#[utoipa::path(
    get,
    path = "/api/labels/{id}",
    tag = "labels",
    security(("bearer_auth" = [])),
    params(
        ("id" = Uuid, Path, description = "Label ID")
    ),
    responses(
        (status = 200, description = "Label details", body = LabelWithRole),
        (status = 404, description = "Label not found"),
    )
)]
pub async fn get_label(
    Path(label_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
) -> Result<Json<LabelWithRole>, StatusCode> {
    let user = &auth_user.user;
    let label = state
        .db
        .get_label_for_user(label_id, user.id, user.role)
        .await
        .map_err(|e| {
            tracing::error!("Failed to fetch label: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::NOT_FOUND)?;

    let role = if label.kind == LabelKind::Shared {
        state
            .db
            .effective_label_role(label.id, user.id, user.role)
            .await
            .map_err(|e| {
                tracing::error!("Failed to fetch label role: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?
    } else {
        None
    };
    Ok(Json(LabelWithRole::new(label, role)))
}

#[utoipa::path(
    put,
    path = "/api/labels/{id}",
    tag = "labels",
    security(("bearer_auth" = [])),
    params(
        ("id" = Uuid, Path, description = "Label ID")
    ),
    request_body = UpdateLabel,
    responses(
        (status = 200, description = "Label updated successfully", body = Label),
        (status = 404, description = "Label not found"),
        (status = 400, description = "Invalid input"),
        (status = 403, description = "Forbidden - a shared label can only be changed by an administrator"),
        (status = 409, description = "A label with this name already exists"),
    )
)]
pub async fn update_label(
    Path(label_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
    Json(payload): Json<UpdateLabel>,
) -> Result<Json<Label>, LabelError> {
    payload.validate()?;
    let user = &auth_user.user;

    let name = payload.name.clone().unwrap_or_default();
    match state.db.update_label(label_id, user.id, &payload).await {
        Ok(Some(label)) => return Ok(Json(label)),
        Ok(None) => {}
        Err(e) => {
            tracing::error!("Failed to update label: {}", e);
            return Err(if is_label_name_taken(&e) {
                LabelError::duplicate_name(name)
            } else {
                LabelError::Internal
            });
        }
    }

    // Not a personal label of the caller: a shared label only an administrator may change.
    let visible = state
        .db
        .user_may_see_label(label_id, user.id, user.role)
        .await
        .map_err(|e| {
            tracing::error!("Failed to check label visibility: {}", e);
            LabelError::Internal
        })?;
    if !visible {
        return Err(LabelError::NotFound);
    }
    if user.role != UserRole::Admin {
        return Err(LabelError::SharedLabelAdminOnly);
    }
    let label = state
        .db
        .update_shared_label(label_id, &payload)
        .await
        .map_err(|e| map_shared_label_write_error(e, &name))?
        .ok_or(LabelError::NotFound)?;
    Ok(Json(label))
}

#[utoipa::path(
    delete,
    path = "/api/labels/{id}",
    tag = "labels",
    security(("bearer_auth" = [])),
    params(
        ("id" = Uuid, Path, description = "Label ID")
    ),
    responses(
        (status = 204, description = "Label deleted successfully"),
        (status = 404, description = "Label not found"),
        (status = 403, description = "Forbidden - a shared label can only be deleted by an administrator"),
    )
)]
pub async fn delete_label(
    Path(label_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
) -> Result<StatusCode, LabelError> {
    let user = &auth_user.user;
    let deleted = state
        .db
        .delete_label_for_user(label_id, user.id)
        .await
        .map_err(|e| {
            tracing::error!("Failed to delete label: {}", e);
            LabelError::Internal
        })?;
    if deleted {
        return Ok(StatusCode::NO_CONTENT);
    }

    // Not a personal label of the caller: a shared label only an administrator may delete.
    let visible = state
        .db
        .user_may_see_label(label_id, user.id, user.role)
        .await
        .map_err(|e| {
            tracing::error!("Failed to check label visibility: {}", e);
            LabelError::Internal
        })?;
    if !visible {
        return Err(LabelError::NotFound);
    }
    if user.role != UserRole::Admin {
        return Err(LabelError::SharedLabelAdminOnly);
    }
    let deleted = state.db.delete_shared_label(label_id).await.map_err(|e| {
        tracing::error!("Failed to delete shared label: {}", e);
        LabelError::Internal
    })?;
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(LabelError::NotFound)
    }
}

#[utoipa::path(
    get,
    path = "/api/labels/{id}/grants",
    tag = "labels",
    security(("bearer_auth" = [])),
    params(
        ("id" = Uuid, Path, description = "Shared label ID")
    ),
    responses(
        (status = 200, description = "The groups the shared label grants a role to", body = Vec<LabelGrant>),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "Shared label not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn list_label_grants(
    _admin: AdminUser,
    Path(label_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<LabelGrant>>, LabelError> {
    if !state.db.is_shared_label(label_id).await.map_err(|e| {
        tracing::error!("Failed to check shared label: {}", e);
        LabelError::Internal
    })? {
        return Err(LabelError::NotFound);
    }
    let grants = state.db.list_label_grants(label_id).await.map_err(|e| {
        tracing::error!("Failed to fetch label grants: {}", e);
        LabelError::Internal
    })?;
    Ok(Json(grants))
}

#[utoipa::path(
    put,
    path = "/api/labels/{id}/grants",
    tag = "labels",
    security(("bearer_auth" = [])),
    params(
        ("id" = Uuid, Path, description = "Shared label ID")
    ),
    request_body = ReplaceLabelGrants,
    responses(
        (status = 200, description = "The grants the shared label now has", body = Vec<LabelGrant>),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "Shared label or group not found; nothing was changed"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn replace_label_grants(
    _admin: AdminUser,
    Path(label_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<ReplaceLabelGrants>,
) -> Result<Json<Vec<LabelGrant>>, LabelError> {
    payload.validate()?;
    let outcome = state
        .db
        .replace_label_grants(label_id, &payload.grants)
        .await
        .map_err(|e| {
            tracing::error!("Failed to replace label grants: {}", e);
            LabelError::Internal
        })?;
    match outcome {
        ReplaceGrantsOutcome::Replaced(grants) => Ok(Json(grants)),
        ReplaceGrantsOutcome::LabelNotFound => Err(LabelError::NotFound),
        ReplaceGrantsOutcome::GroupNotFound(missing) => Err(LabelError::grant_group_not_found(
            missing.first().copied().unwrap_or_default(),
        )),
    }
}

#[utoipa::path(
    get,
    path = "/api/labels/documents/{document_id}",
    tag = "labels",
    security(("bearer_auth" = [])),
    params(
        ("document_id" = Uuid, Path, description = "Document ID")
    ),
    responses(
        (status = 200, description = "Document labels; the owner and administrators see all of them, anyone else only the shared labels they have a grant on", body = Vec<Label>),
        (status = 404, description = "Document not found"),
    )
)]
pub async fn get_document_labels(
    Path(document_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
) -> Result<Json<Vec<Label>>, StatusCode> {
    let labels = state
        .db
        .get_document_labels_for_user(document_id, auth_user.user.id, auth_user.user.role)
        .await
        .map_err(|e| {
            tracing::error!("Failed to fetch document labels: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    labels.map(Json).ok_or(StatusCode::NOT_FOUND)
}

#[utoipa::path(
    put,
    path = "/api/labels/documents/{document_id}",
    tag = "labels",
    security(("bearer_auth" = [])),
    params(
        ("document_id" = Uuid, Path, description = "Document ID")
    ),
    request_body = LabelAssignment,
    responses(
        (status = 200, description = "Document labels updated", body = Vec<Label>),
        (status = 404, description = "Document not found"),
        (status = 400, description = "One or more labels not found"),
        (status = 403, description = "A label requires the contributor role"),
    )
)]
pub async fn update_document_labels(
    Path(document_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
    Json(payload): Json<LabelAssignment>,
) -> Result<Json<Vec<Label>>, StatusCode> {
    if payload.label_ids.len() > MAX_BULK_IDS {
        return Err(StatusCode::BAD_REQUEST);
    }
    // Labels already on the caller's own document may stay even when the caller only views them:
    // a member demoted after publishing can still edit the rest of the labels on its document.
    let current: Vec<Uuid> = match state
        .db
        .get_owned_document_by_id(document_id, auth_user.user.id, auth_user.user.role)
        .await
    {
        Ok(Some(document)) => state
            .db
            .get_document_labels_for_viewer(
                document_id,
                auth_user.user.id,
                auth_user.user.role,
                document.user_id,
            )
            .await
            .map_err(|e| {
                tracing::error!("Failed to fetch document labels: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?
            .into_iter()
            .map(|label| label.id)
            .collect(),
        Ok(None) => Vec::new(),
        Err(e) => {
            tracing::error!("Failed to fetch document: {}", e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    let new_labels: Vec<Uuid> = payload
        .label_ids
        .iter()
        .copied()
        .filter(|id| !current.contains(id))
        .collect();
    if let Err(failure) = check_labels_assignable(&state, &auth_user.user, &new_labels).await {
        return Err(assign_failure_status(failure, StatusCode::BAD_REQUEST));
    }
    let outcome = state
        .db
        .replace_document_labels_for_user(
            document_id,
            &payload.label_ids,
            auth_user.user.id,
            auth_user.user.role,
        )
        .await
        .map_err(|e| {
            tracing::error!("Failed to update document labels: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    match outcome {
        LabelReplaceOutcome::Replaced(labels) => Ok(Json(labels)),
        LabelReplaceOutcome::DocumentNotFound => Err(StatusCode::NOT_FOUND),
        LabelReplaceOutcome::LabelNotFound => Err(StatusCode::BAD_REQUEST),
    }
}

#[utoipa::path(
    post,
    path = "/api/labels/documents/{document_id}/labels/{label_id}",
    tag = "labels",
    security(("bearer_auth" = [])),
    params(
        ("document_id" = Uuid, Path, description = "Document ID"),
        ("label_id" = Uuid, Path, description = "Label ID")
    ),
    responses(
        (status = 201, description = "Label added to document"),
        (status = 200, description = "The label was already on the document; nothing changed"),
        (status = 404, description = "Document or label not found"),
        (status = 403, description = "The label requires the contributor role"),
    )
)]
pub async fn add_document_label(
    Path((document_id, label_id)): Path<(Uuid, Uuid)>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
) -> Result<StatusCode, StatusCode> {
    if let Err(failure) = check_labels_assignable(&state, &auth_user.user, &[label_id]).await {
        return Err(assign_failure_status(failure, StatusCode::NOT_FOUND));
    }
    let outcome = state
        .db
        .add_document_label_for_user(
            document_id,
            label_id,
            auth_user.user.id,
            auth_user.user.role,
        )
        .await
        .map_err(|e| {
            tracing::error!("Failed to add document label: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    match outcome {
        LabelAssignOutcome::Added => Ok(StatusCode::CREATED),
        LabelAssignOutcome::AlreadyAssigned => Ok(StatusCode::OK),
        LabelAssignOutcome::DocumentNotFound | LabelAssignOutcome::LabelNotFound => {
            Err(StatusCode::NOT_FOUND)
        }
    }
}

#[utoipa::path(
    delete,
    path = "/api/labels/documents/{document_id}/labels/{label_id}",
    tag = "labels",
    security(("bearer_auth" = [])),
    params(
        ("document_id" = Uuid, Path, description = "Document ID"),
        ("label_id" = Uuid, Path, description = "Label ID")
    ),
    responses(
        (status = 204, description = "Label removed from document"),
        (status = 404, description = "Document not found or label not assigned"),
    )
)]
pub async fn remove_document_label(
    Path((document_id, label_id)): Path<(Uuid, Uuid)>,
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
) -> Result<StatusCode, StatusCode> {
    let outcome = state
        .db
        .remove_document_label_for_user(document_id, label_id, auth_user.user.id)
        .await
        .map_err(|e| {
            tracing::error!("Failed to remove document label: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    match outcome {
        LabelRemoveOutcome::Removed => Ok(StatusCode::NO_CONTENT),
        LabelRemoveOutcome::NotAssigned | LabelRemoveOutcome::DocumentNotFound => {
            Err(StatusCode::NOT_FOUND)
        }
    }
}

#[utoipa::path(
    post,
    path = "/api/labels/bulk/documents",
    tag = "labels",
    security(("bearer_auth" = [])),
    request_body = BulkUpdateRequest,
    responses(
        (status = 200, description = "Bulk operation completed"),
        (status = 400, description = "Invalid input"),
        (status = 403, description = "A label requires the contributor role"),
    )
)]
pub async fn bulk_update_document_labels(
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
    Json(payload): Json<BulkUpdateRequest>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let mode = BulkLabelMode::parse(&payload.mode).ok_or(StatusCode::BAD_REQUEST)?;
    if payload.document_ids.len() > MAX_BULK_IDS || payload.label_ids.len() > MAX_BULK_IDS {
        return Err(StatusCode::BAD_REQUEST);
    }
    // Taking a label off the caller's own documents only needs ownership: a member who lost the
    // contributor role must still be able to unpublish its own documents.
    if mode != BulkLabelMode::Remove {
        if let Err(failure) =
            check_labels_assignable(&state, &auth_user.user, &payload.label_ids).await
        {
            return Err(assign_failure_status(failure, StatusCode::BAD_REQUEST));
        }
    }

    let outcome = state
        .db
        .bulk_update_document_labels_for_user(
            &payload.document_ids,
            &payload.label_ids,
            mode,
            auth_user.user.id,
            auth_user.user.role,
        )
        .await
        .map_err(|e| {
            tracing::error!("Failed to bulk update document labels: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    match outcome {
        BulkLabelOutcome::Updated => Ok(Json(serde_json::json!({
            "message": format!("Labels {}d successfully", payload.mode),
            "documents_updated": payload.document_ids.len()
        }))),
        BulkLabelOutcome::DocumentNotFound | BulkLabelOutcome::LabelNotFound => {
            Err(StatusCode::BAD_REQUEST)
        }
    }
}
