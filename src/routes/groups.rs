use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get},
    Router,
};
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    auth::AdminUser,
    db::{
        groups::{AddMemberOutcome, GROUP_NAME_UNIQUE_CONSTRAINT},
        unique_violation::violates_unique_constraint,
    },
    errors::group::GroupError,
    models::group::{AddGroupMember, CreateGroup, Group, GroupMember, UpdateGroup},
    AppState,
};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(list_groups).post(create_group))
        .route(
            "/{id}",
            get(get_group).put(update_group).delete(delete_group),
        )
        .route(
            "/{id}/members",
            get(list_group_members).post(add_group_member),
        )
        .route("/{id}/members/{user_id}", delete(remove_group_member))
}

/// Maps a failed group insert/update to the REST error. Only a unique violation on the name
/// constraint is a client error (409); everything else is a 500.
fn map_group_write_error(e: sqlx::Error, name: &str) -> GroupError {
    if violates_unique_constraint(&e, GROUP_NAME_UNIQUE_CONSTRAINT) {
        return GroupError::duplicate_name(name);
    }
    tracing::error!("Failed to save group: {}", e);
    GroupError::Internal
}

#[utoipa::path(
    get,
    path = "/api/groups",
    tag = "groups",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "List of all groups", body = Vec<Group>),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn list_groups(
    _admin: AdminUser,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Group>>, GroupError> {
    let groups = state.db.list_groups().await.map_err(|e| {
        tracing::error!("Failed to fetch groups: {}", e);
        GroupError::Internal
    })?;
    Ok(Json(groups))
}

#[utoipa::path(
    post,
    path = "/api/groups",
    tag = "groups",
    security(("bearer_auth" = [])),
    request_body = CreateGroup,
    responses(
        (status = 201, description = "Group created successfully", body = Group),
        (status = 400, description = "Bad request - invalid group data"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 409, description = "A group with this name already exists"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn create_group(
    admin: AdminUser,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateGroup>,
) -> Result<(StatusCode, Json<Group>), GroupError> {
    payload.validate()?;
    let name = payload.name.trim().to_string();
    let group = state
        .db
        .create_group(admin.user.id, &payload)
        .await
        .map_err(|e| map_group_write_error(e, &name))?;
    Ok((StatusCode::CREATED, Json(group)))
}

#[utoipa::path(
    get,
    path = "/api/groups/{id}",
    tag = "groups",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Group ID")),
    responses(
        (status = 200, description = "Group information", body = Group),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "Group not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_group(
    _admin: AdminUser,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Group>, GroupError> {
    let group = state
        .db
        .get_group(id)
        .await
        .map_err(|e| {
            tracing::error!("Failed to fetch group: {}", e);
            GroupError::Internal
        })?
        .ok_or_else(|| GroupError::not_found_by_id(id))?;
    Ok(Json(group))
}

#[utoipa::path(
    put,
    path = "/api/groups/{id}",
    tag = "groups",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Group ID")),
    request_body = UpdateGroup,
    responses(
        (status = 200, description = "Group updated successfully", body = Group),
        (status = 400, description = "Bad request - invalid group data"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "Group not found"),
        (status = 409, description = "A group with this name already exists"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn update_group(
    _admin: AdminUser,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateGroup>,
) -> Result<Json<Group>, GroupError> {
    payload.validate()?;
    let name = payload
        .name
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_string();
    let group = state
        .db
        .update_group(id, &payload)
        .await
        .map_err(|e| map_group_write_error(e, &name))?
        .ok_or_else(|| GroupError::not_found_by_id(id))?;
    Ok(Json(group))
}

#[utoipa::path(
    delete,
    path = "/api/groups/{id}",
    tag = "groups",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Group ID")),
    responses(
        (status = 204, description = "Group deleted successfully; its memberships and label grants go with it"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "Group not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn delete_group(
    _admin: AdminUser,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, GroupError> {
    let deleted = state.db.delete_group(id).await.map_err(|e| {
        tracing::error!("Failed to delete group: {}", e);
        GroupError::Internal
    })?;
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(GroupError::not_found_by_id(id))
    }
}

#[utoipa::path(
    get,
    path = "/api/groups/{id}/members",
    tag = "groups",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Group ID")),
    responses(
        (status = 200, description = "The accounts in the group", body = Vec<GroupMember>),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "Group not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn list_group_members(
    _admin: AdminUser,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<GroupMember>>, GroupError> {
    // The group is checked first, so an unknown id is a 404 rather than an empty list.
    state
        .db
        .get_group(id)
        .await
        .map_err(|e| {
            tracing::error!("Failed to fetch group: {}", e);
            GroupError::Internal
        })?
        .ok_or_else(|| GroupError::not_found_by_id(id))?;
    let members = state.db.list_group_members(id).await.map_err(|e| {
        tracing::error!("Failed to fetch group members: {}", e);
        GroupError::Internal
    })?;
    Ok(Json(members))
}

#[utoipa::path(
    post,
    path = "/api/groups/{id}/members",
    tag = "groups",
    security(("bearer_auth" = [])),
    params(("id" = Uuid, Path, description = "Group ID")),
    request_body = AddGroupMember,
    responses(
        (status = 201, description = "Account added to the group"),
        (status = 200, description = "The account was already in the group; nothing changed"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "Group or user not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn add_group_member(
    admin: AdminUser,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(payload): Json<AddGroupMember>,
) -> Result<StatusCode, GroupError> {
    let outcome = state
        .db
        .add_group_member(id, payload.user_id, admin.user.id)
        .await
        .map_err(|e| {
            tracing::error!("Failed to add group member: {}", e);
            GroupError::Internal
        })?;
    match outcome {
        AddMemberOutcome::Added => Ok(StatusCode::CREATED),
        AddMemberOutcome::AlreadyMember => Ok(StatusCode::OK),
        AddMemberOutcome::GroupNotFound => Err(GroupError::not_found_by_id(id)),
        AddMemberOutcome::UserNotFound => Err(GroupError::user_not_found(payload.user_id)),
    }
}

#[utoipa::path(
    delete,
    path = "/api/groups/{id}/members/{user_id}",
    tag = "groups",
    security(("bearer_auth" = [])),
    params(
        ("id" = Uuid, Path, description = "Group ID"),
        ("user_id" = Uuid, Path, description = "User ID")
    ),
    responses(
        (status = 204, description = "Account removed from the group"),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden - Admin access required"),
        (status = 404, description = "Group not found, or the account was not in it"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn remove_group_member(
    _admin: AdminUser,
    State(state): State<Arc<AppState>>,
    Path((id, user_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, GroupError> {
    let removed = state
        .db
        .remove_group_member(id, user_id)
        .await
        .map_err(|e| {
            tracing::error!("Failed to remove group member: {}", e);
            GroupError::Internal
        })?;
    if removed {
        return Ok(StatusCode::NO_CONTENT);
    }
    // Tell a missing group apart from an account that was simply not in it.
    state
        .db
        .get_group(id)
        .await
        .map_err(|e| {
            tracing::error!("Failed to fetch group: {}", e);
            GroupError::Internal
        })?
        .ok_or_else(|| GroupError::not_found_by_id(id))?;
    Err(GroupError::NotFound)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::unique_violation::fake_db_error as db_error;

    #[test]
    fn a_name_clash_is_a_conflict_and_anything_else_is_internal() {
        let clash = db_error("duplicate key", true, Some(GROUP_NAME_UNIQUE_CONSTRAINT));
        assert!(matches!(
            map_group_write_error(clash, "Finance"),
            GroupError::DuplicateName { ref name } if name == "Finance"
        ));

        let other = db_error("duplicate key", true, Some("groups_pkey"));
        assert!(matches!(
            map_group_write_error(other, "Finance"),
            GroupError::Internal
        ));

        let plain = db_error("connection reset", false, None);
        assert!(matches!(
            map_group_write_error(plain, "Finance"),
            GroupError::Internal
        ));
    }
}
