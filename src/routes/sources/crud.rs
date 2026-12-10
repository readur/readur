use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use std::sync::Arc;
use std::time::Duration;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db::unique_violation::is_source_name_taken,
    errors::source::SourceError,
    models::{
        merge_stored_secrets, CreateSource, DocumentResponse, Source, SourceResponse, SourceType,
        SourceWithStats, UpdateSource, User, UserRole,
    },
    services::local_folder_service::{authorize_local_folder_paths, LocalFolderPathError},
    services::s3_service::S3Service,
    services::sources::source_responses_for_user,
    services::webdav::WebDAVConfig,
    utils::outbound::{validate_outbound_url, validate_outbound_url_for_config},
    AppState,
};

use super::config_rules::validate_source_name;
pub use super::config_rules::validate_source_semantics;

/// How long a delete waits for a stopped sync task to exit.
const SYNC_STOP_WAIT: Duration = Duration::from_secs(5);

/// List all sources for the authenticated user
#[utoipa::path(
    get,
    path = "/api/sources",
    tag = "sources",
    security(
        ("bearer_auth" = [])
    ),
    responses(
        (status = 200, description = "List of user sources", body = Vec<SourceResponse>),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn list_sources(
    auth_user: AuthUser,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<SourceResponse>>, SourceError> {
    let responses = source_responses_for_user(&state.db, auth_user.user.id)
        .await
        .map_err(|e| {
            SourceError::connection_failed(format!("Failed to retrieve sources: {}", e))
        })?;

    Ok(Json(responses))
}

/// Create a new source
#[utoipa::path(
    post,
    path = "/api/sources",
    tag = "sources",
    security(
        ("bearer_auth" = [])
    ),
    request_body = CreateSource,
    responses(
        (status = 201, description = "Source created successfully", body = SourceResponse),
        (status = 400, description = "Bad request - invalid source data"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn create_source(
    auth_user: AuthUser,
    State(state): State<Arc<AppState>>,
    Json(mut source_data): Json<CreateSource>,
) -> Result<(StatusCode, Json<SourceResponse>), SourceError> {
    if !source_type_permitted(source_data.source_type, &auth_user.user, &state) {
        return Err(local_folder_forbidden());
    }
    source_data.name =
        validate_source_name(&source_data.name).map_err(SourceError::validation_failed)?;
    source_data.config = validate_source_semantics(&source_data.source_type, &source_data.config)
        .map_err(|validation_error| {
        warn!("Source validation failed: {}", validation_error);
        SourceError::configuration_invalid(validation_error)
    })?;

    authorize_source_config(
        source_data.source_type,
        &source_data.config,
        &auth_user.user,
        &state,
        false,
    )
    .await
    .map_err(|rejection| match rejection {
        ConfigRejection::Forbidden => local_folder_forbidden(),
        ConfigRejection::Invalid(reason) => SourceError::configuration_invalid(reason),
    })?;

    let source = state
        .db
        .create_source(auth_user.user.id, &source_data)
        .await
        .map_err(|e| {
            error!("Failed to create source in database: {}", e);
            if is_source_name_taken(&e) {
                SourceError::duplicate_name(&source_data.name)
            } else {
                SourceError::connection_failed(format!("Database error: {}", e))
            }
        })?;

    let mut response: SourceResponse = source.into();
    // New sources have no documents yet
    response.total_documents = 0;
    response.total_documents_ocr = 0;

    Ok((StatusCode::CREATED, Json(response)))
}

/// Get a specific source by ID with detailed stats
#[utoipa::path(
    get,
    path = "/api/sources/{id}",
    tag = "sources",
    security(
        ("bearer_auth" = [])
    ),
    params(
        ("id" = Uuid, Path, description = "Source ID")
    ),
    responses(
        (status = 200, description = "Source details with stats", body = SourceWithStats),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Source not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_source(
    auth_user: AuthUser,
    Path(source_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<SourceWithStats>, StatusCode> {
    let source = state
        .db
        .get_source(auth_user.user.id, source_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    // Get recent documents for this source
    let recent_documents = state
        .db
        .get_recent_documents_for_source(auth_user.user.id, source_id, 10)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Get document counts
    let (total_documents, total_documents_ocr) = state
        .db
        .count_documents_for_source(auth_user.user.id, source_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Calculate sync progress
    let sync_progress = if source.total_files_pending > 0 {
        Some(
            (source.total_files_synced as f32
                / (source.total_files_synced + source.total_files_pending) as f32)
                * 100.0,
        )
    } else {
        None
    };

    let mut source_response: SourceResponse = source.into();
    source_response.total_documents = total_documents;
    source_response.total_documents_ocr = total_documents_ocr;

    let response = SourceWithStats {
        source: source_response,
        recent_documents: recent_documents
            .into_iter()
            .map(|d| DocumentResponse::for_role(d, auth_user.user.role))
            .collect(),
        sync_progress,
    };

    Ok(Json(response))
}

/// Update a source
#[utoipa::path(
    put,
    path = "/api/sources/{id}",
    tag = "sources",
    security(
        ("bearer_auth" = [])
    ),
    params(
        ("id" = Uuid, Path, description = "Source ID")
    ),
    request_body = UpdateSource,
    responses(
        (status = 200, description = "Source updated successfully", body = SourceResponse),
        (status = 400, description = "Bad request - invalid update data, or a stored credential would be reused for a different server or account"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Source not found"),
        (status = 409, description = "The user already has a source with this name (code SOURCE_DUPLICATE_NAME)"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn update_source(
    auth_user: AuthUser,
    Path(source_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
    Json(mut update_data): Json<UpdateSource>,
) -> Result<Response, StatusCode> {
    info!("Updating source {}", source_id);

    // Check if source exists
    let existing = state
        .db
        .get_source(auth_user.user.id, source_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    // Fields absent from the request are not re-validated, so a stored value
    // from before a rule existed does not block other changes. The config goes
    // first so a refused local folder is a 403 whatever else is wrong.
    if let Some(config) = update_data.config.take() {
        match checked_update_config(&existing, config, &auth_user.user, &state).await {
            Ok(config) => update_data.config = Some(config),
            Err(response) => return Ok(response),
        }
    }
    if let Some(name) = update_data.name.take() {
        let name = validate_source_name(&name).map_err(|reason| {
            info!("Not renaming source {}: {}", source_id, reason);
            StatusCode::BAD_REQUEST
        })?;
        update_data.name = Some(name);
    }

    // A disabled source must not keep syncing; a stop with nothing running is fine.
    if update_data.enabled == Some(false) {
        if let Some(scheduler) = &state.source_scheduler {
            if scheduler.stop_sync(source_id).await.is_ok() {
                info!(
                    "Stopped the running sync of source {} because it is being disabled",
                    source_id
                );
            }
        }
    }

    let source = match state
        .db
        .update_source(auth_user.user.id, source_id, &update_data)
        .await
    {
        Ok(Some(source)) => source,
        // Deleted since the lookup above.
        Ok(None) => return Err(StatusCode::NOT_FOUND),
        Err(e) if is_source_name_taken(&e) => {
            info!(
                "Not renaming source {}: the name is already in use",
                source_id
            );
            let name = update_data.name.as_deref().unwrap_or_default();
            return Ok(SourceError::duplicate_name(name).into_response());
        }
        Err(e) => {
            error!("Failed to update source {} in database: {}", source_id, e);
            return Err(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };

    // Get document counts
    let (total_documents, total_documents_ocr) = state
        .db
        .count_documents_for_source(auth_user.user.id, source_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let mut response: SourceResponse = source.into();
    response.total_documents = total_documents;
    response.total_documents_ocr = total_documents_ocr;

    info!(
        "Successfully updated source {}: {}",
        source_id, response.name
    );
    Ok(Json(response).into_response())
}

/// Delete a source
#[utoipa::path(
    delete,
    path = "/api/sources/{id}",
    tag = "sources",
    security(
        ("bearer_auth" = [])
    ),
    params(
        ("id" = Uuid, Path, description = "Source ID")
    ),
    responses(
        (status = 204, description = "Source deleted successfully"),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Source not found"),
        (status = 409, description = "A sync for the source is still stopping; retry shortly"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn delete_source(
    auth_user: AuthUser,
    Path(source_id): Path<Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<StatusCode, StatusCode> {
    state
        .db
        .get_source(auth_user.user.id, source_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;

    // Stop a running sync and let its task exit before the row goes away;
    // otherwise its remaining files would fail against a missing source.
    if let Some(scheduler) = &state.source_scheduler {
        if !scheduler
            .stop_sync_and_wait(source_id, SYNC_STOP_WAIT)
            .await
        {
            warn!(
                "Not deleting source {}: its sync task is still running",
                source_id
            );
            return Err(StatusCode::CONFLICT);
        }
    }

    let deleted = state
        .db
        .delete_source(auth_user.user.id, source_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

/// The configuration to store when updating `existing`: the incoming one with
/// stored secrets carried over, checked and normalized, then authorized for
/// `user`. A refusal is returned as the response to send.
async fn checked_update_config(
    existing: &Source,
    config: serde_json::Value,
    user: &User,
    state: &AppState,
) -> Result<serde_json::Value, Response> {
    if !source_type_permitted(existing.source_type, user, state) {
        return Err(StatusCode::FORBIDDEN.into_response());
    }
    let merged = merge_stored_secrets(existing.source_type, &existing.config, config)
        .map_err(super::validation::secret_reuse_refused)?;
    let config = validate_source_semantics(&existing.source_type, &merged).map_err(|reason| {
        error!(
            "Config validation failed for source {}: {}",
            existing.id, reason
        );
        StatusCode::BAD_REQUEST.into_response()
    })?;
    authorize_source_config(existing.source_type, &config, user, state, false)
        .await
        .map_err(|rejection| match rejection {
            ConfigRejection::Forbidden => StatusCode::FORBIDDEN.into_response(),
            ConfigRejection::Invalid(reason) => {
                error!("Config rejected for source {}: {}", existing.id, reason);
                StatusCode::BAD_REQUEST.into_response()
            }
        })?;
    Ok(config)
}

/// Whether `user` may use sources of this type at all. Only local folders are
/// restricted; this is the role check of [`authorize_local_folder_paths`] on
/// its own (it runs before that function looks at any folder), so it can come
/// before other validation and a refused user always gets the same 403.
pub fn source_type_permitted(source_type: SourceType, user: &User, state: &AppState) -> bool {
    source_type != SourceType::LocalFolder
        || !matches!(
            authorize_local_folder_paths(
                &[],
                user.role == UserRole::Admin,
                &state.config.security.local_source_allowed_paths,
            ),
            Err(LocalFolderPathError::Forbidden)
        )
}

fn local_folder_forbidden() -> SourceError {
    SourceError::access_denied("local folder", "not permitted for this user")
}

/// Why a source configuration was refused beyond its basic shape.
pub enum ConfigRejection {
    /// The caller may not use this configuration. Carries no detail.
    Forbidden,
    Invalid(String),
}

/// Checks that go beyond deserializing a configuration: local folders must be
/// permitted for `user`, and WebDAV / S3 endpoints must be allowed outbound
/// destinations. `strict` also rejects hosts that cannot be resolved, for
/// callers about to connect right away.
pub async fn authorize_source_config(
    source_type: SourceType,
    config: &serde_json::Value,
    user: &User,
    state: &AppState,
    strict: bool,
) -> Result<(), ConfigRejection> {
    let invalid = || ConfigRejection::Invalid(format!("Invalid {} configuration", source_type));

    let urls = match source_type {
        SourceType::LocalFolder => {
            let cfg: crate::models::LocalFolderSourceConfig =
                serde_json::from_value(config.clone()).map_err(|_| invalid())?;
            return authorize_local_folder_paths(
                &cfg.watch_folders,
                user.role == UserRole::Admin,
                &state.config.security.local_source_allowed_paths,
            )
            .map(|_| ())
            .map_err(|e| match e {
                LocalFolderPathError::Forbidden => ConfigRejection::Forbidden,
                LocalFolderPathError::Invalid(reason) => ConfigRejection::Invalid(reason),
            });
        }
        SourceType::WebDAV => {
            let cfg: crate::models::WebDAVSourceConfig =
                serde_json::from_value(config.clone()).map_err(|_| invalid())?;
            vec![WebDAVConfig::normalize_server_url(&cfg.server_url)]
        }
        SourceType::S3 => {
            let cfg: crate::models::S3SourceConfig =
                serde_json::from_value(config.clone()).map_err(|_| invalid())?;
            S3Service::outbound_urls(&cfg)
        }
    };

    for url in urls {
        let result = if strict {
            validate_outbound_url(&url).await
        } else {
            validate_outbound_url_for_config(&url).await
        };
        result.map_err(|e| ConfigRejection::Invalid(e.to_string()))?;
    }
    Ok(())
}
