use axum::{
    body::Body,
    extract::{Path, State},
    http::StatusCode,
    response::{Json, Response},
    routing::{delete, get, post},
    Router,
};
use serde::Deserialize;
use std::sync::Arc;
use tracing::{debug, error, warn};
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    errors::shared_link::SharedLinkError,
    models::shared_link::{
        CreateSharedLinkRequest, SharedDocumentMetadata, SharedLinkPasswordRequest,
        SharedLinkResponse,
    },
    models::UserRole,
    AppState,
};

/// Router for authenticated shared link management
pub fn authenticated_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", post(create_shared_link))
        .route("/", get(list_shared_links))
        .route(
            "/document/{document_id}",
            get(list_shared_links_for_document),
        )
        .route("/{id}", delete(revoke_shared_link))
}

/// Router for public (unauthenticated) shared link access
pub fn public_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/{token}", get(get_shared_document_metadata))
        .route("/{token}/verify", post(verify_shared_link_password))
        .route("/{token}/download", post(download_shared_document))
        .route("/{token}/view", post(view_shared_document))
}

fn generate_token() -> String {
    use base64ct::Encoding;
    use rand::RngExt;
    let bytes: [u8; 32] = rand::rng().random();
    // URL-safe base64 without padding
    base64ct::Base64UrlUnpadded::encode_string(&bytes)
}

fn get_base_url(state: &AppState) -> String {
    // Use the configured public URL or fall back to server address
    state
        .config
        .public_url
        .clone()
        .unwrap_or_else(|| format!("http://{}", state.config.server_address))
}

/// Validate that a shared link is currently accessible (not expired, not revoked, views remaining)
fn validate_shared_link(
    link: &crate::models::shared_link::SharedLink,
) -> Result<(), SharedLinkError> {
    if link.is_revoked {
        return Err(SharedLinkError::Revoked);
    }
    if let Some(expires_at) = link.expires_at {
        if expires_at < chrono::Utc::now() {
            return Err(SharedLinkError::Expired);
        }
    }
    if let Some(max_views) = link.max_views {
        if link.view_count >= max_views {
            return Err(SharedLinkError::MaxViewsReached);
        }
    }
    Ok(())
}

/// Reject a link that could never be opened, or a password that is blank.
fn validate_create_request(payload: &CreateSharedLinkRequest) -> Result<(), SharedLinkError> {
    let invalid = |reason: &str| {
        Err(SharedLinkError::InvalidRequest {
            reason: reason.into(),
        })
    };
    if payload
        .password
        .as_deref()
        .is_some_and(|p| p.trim().is_empty())
    {
        return invalid("password must not be blank; leave it out for a link without a password");
    }
    if payload.max_views.is_some_and(|v| v < 1) {
        return invalid("max_views must be at least 1");
    }
    if payload
        .expires_at
        .is_some_and(|at| at <= chrono::Utc::now())
    {
        return invalid("expires_at must be in the future");
    }
    Ok(())
}

// ─── Authenticated Handlers ────────────────────────────────────────────────

pub async fn create_shared_link(
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
    Json(payload): Json<CreateSharedLinkRequest>,
) -> Result<(StatusCode, Json<SharedLinkResponse>), SharedLinkError> {
    let user_id = auth_user.user.id;

    // Rate limit shared link creation per user
    if let Err(retry_after) = state
        .rate_limiters
        .shared_link_creation
        .check(&user_id)
        .await
    {
        warn!("Rate limited shared link creation for user {}", user_id);
        return Err(SharedLinkError::RateLimited {
            retry_after_secs: retry_after,
        });
    }

    validate_create_request(&payload)?;

    // Verify the user owns this document (or is admin)
    let document = state
        .db
        .get_owned_document_by_id(payload.document_id, user_id, auth_user.user.role)
        .await
        .map_err(|e| {
            error!("Failed to fetch document: {}", e);
            SharedLinkError::InternalError {
                message: "Failed to verify document access".into(),
            }
        })?
        .ok_or(SharedLinkError::DocumentNotFound)?;

    let token = generate_token();

    let password_hash = match &payload.password {
        Some(password) => {
            let hash = bcrypt::hash(password, bcrypt::DEFAULT_COST).map_err(|e| {
                error!("Failed to hash password: {}", e);
                SharedLinkError::InternalError {
                    message: "Failed to create shared link".into(),
                }
            })?;
            Some(hash)
        }
        None => None,
    };

    let link = state
        .db
        .create_shared_link(
            payload.document_id,
            user_id,
            &token,
            password_hash.as_deref(),
            payload.expires_at,
            payload.max_views,
        )
        .await
        .map_err(|e| {
            error!("Failed to create shared link: {}", e);
            SharedLinkError::InternalError {
                message: "Failed to create shared link".into(),
            }
        })?;

    let base_url = get_base_url(&state);
    debug!(
        "Created shared link {} for document {}",
        link.id, document.id
    );

    Ok((
        StatusCode::CREATED,
        Json(SharedLinkResponse::from_shared_link(link, &base_url)),
    ))
}

pub async fn list_shared_links(
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
) -> Result<Json<Vec<SharedLinkResponse>>, SharedLinkError> {
    // Admins can see all shared links; regular users see only their own
    let links = if auth_user.user.role == UserRole::Admin {
        state.db.get_all_shared_links().await
    } else {
        state.db.get_shared_links_by_user(auth_user.user.id).await
    }
    .map_err(|e| {
        error!("Failed to fetch shared links: {}", e);
        SharedLinkError::InternalError {
            message: "Failed to list shared links".into(),
        }
    })?;

    let base_url = get_base_url(&state);
    let responses: Vec<SharedLinkResponse> = links
        .into_iter()
        .map(|l| SharedLinkResponse::from_shared_link(l, &base_url))
        .collect();

    Ok(Json(responses))
}

pub async fn list_shared_links_for_document(
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
    Path(document_id): Path<Uuid>,
) -> Result<Json<Vec<SharedLinkResponse>>, SharedLinkError> {
    // Only the owner (or an administrator) sees a document's shared links.
    state
        .db
        .get_owned_document_by_id(document_id, auth_user.user.id, auth_user.user.role)
        .await
        .map_err(|e| {
            error!("Failed to fetch document: {}", e);
            SharedLinkError::InternalError {
                message: "Failed to verify document access".into(),
            }
        })?
        .ok_or(SharedLinkError::DocumentNotFound)?;

    // Admins see all links for the document; regular users see only their own
    let links = if auth_user.user.role == UserRole::Admin {
        state.db.get_all_shared_links_by_document(document_id).await
    } else {
        state
            .db
            .get_shared_links_by_document(document_id, auth_user.user.id)
            .await
    }
    .map_err(|e| {
        error!("Failed to fetch shared links: {}", e);
        SharedLinkError::InternalError {
            message: "Failed to list shared links".into(),
        }
    })?;

    let base_url = get_base_url(&state);
    let responses: Vec<SharedLinkResponse> = links
        .into_iter()
        .map(|l| SharedLinkResponse::from_shared_link(l, &base_url))
        .collect();

    Ok(Json(responses))
}

pub async fn revoke_shared_link(
    State(state): State<Arc<AppState>>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, SharedLinkError> {
    // Admins can revoke any link; regular users can only revoke their own
    let revoked = if auth_user.user.role == UserRole::Admin {
        state.db.admin_revoke_shared_link(id).await
    } else {
        state.db.revoke_shared_link(id, auth_user.user.id).await
    }
    .map_err(|e| {
        error!("Failed to revoke shared link: {}", e);
        SharedLinkError::InternalError {
            message: "Failed to revoke shared link".into(),
        }
    })?;

    if revoked {
        debug!("Revoked shared link {}", id);
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(SharedLinkError::NotFound)
    }
}

// ─── Public (Unauthenticated) Handlers ─────────────────────────────────────

pub async fn get_shared_document_metadata(
    State(state): State<Arc<AppState>>,
    client_ip: crate::utils::client_ip::ClientIp,
    Path(token): Path<String>,
) -> Result<Json<SharedDocumentMetadata>, SharedLinkError> {
    // Rate limit public access per IP
    let client_ip = client_ip.or_unspecified();
    if let Err(retry_after) = state
        .rate_limiters
        .shared_link_public
        .check(&client_ip)
        .await
    {
        return Err(SharedLinkError::RateLimited {
            retry_after_secs: retry_after,
        });
    }

    let link = state
        .db
        .get_shared_link_by_token(&token)
        .await
        .map_err(|e| {
            error!("Failed to fetch shared link: {}", e);
            SharedLinkError::InternalError {
                message: "Failed to access shared link".into(),
            }
        })?
        .ok_or(SharedLinkError::NotFound)?;

    validate_shared_link(&link)?;

    // A protected link reveals nothing about its document here; the verify
    // endpoint, which is rate limited per password attempt, returns it.
    if link.password_hash.is_some() {
        return Ok(Json(SharedDocumentMetadata::locked()));
    }

    let document = shared_document(&state, &link).await?;
    Ok(Json(SharedDocumentMetadata::full(&document, false)))
}

async fn shared_document(
    state: &AppState,
    link: &crate::models::shared_link::SharedLink,
) -> Result<crate::models::Document, SharedLinkError> {
    state
        .db
        .get_document_by_id_unfiltered(link.document_id)
        .await
        .map_err(|e| {
            error!("Failed to fetch document for shared link: {}", e);
            SharedLinkError::InternalError {
                message: "Failed to access shared document".into(),
            }
        })?
        .ok_or(SharedLinkError::DocumentNotFound)
}

/// Password payload for download/view (POST body instead of query param to avoid logging secrets)
#[derive(Debug, Deserialize)]
pub struct PasswordPayload {
    pub password: Option<String>,
}

pub async fn verify_shared_link_password(
    State(state): State<Arc<AppState>>,
    client_ip: crate::utils::client_ip::ClientIp,
    Path(token): Path<String>,
    Json(payload): Json<SharedLinkPasswordRequest>,
) -> Result<Json<SharedDocumentMetadata>, SharedLinkError> {
    // Rate limit password verification attempts per IP
    let client_ip = client_ip.or_unspecified();
    if let Err(retry_after) = state
        .rate_limiters
        .shared_link_password
        .check(&client_ip)
        .await
    {
        warn!(
            "Rate limited shared link password attempt from {}",
            client_ip
        );
        return Err(SharedLinkError::RateLimited {
            retry_after_secs: retry_after,
        });
    }

    let link = state
        .db
        .get_shared_link_by_token(&token)
        .await
        .map_err(|e| {
            error!("Failed to fetch shared link: {}", e);
            SharedLinkError::InternalError {
                message: "Failed to access shared link".into(),
            }
        })?
        .ok_or(SharedLinkError::NotFound)?;

    validate_shared_link(&link)?;

    let password_hash = link
        .password_hash
        .as_ref()
        .ok_or(SharedLinkError::NotFound)?;

    let valid = bcrypt::verify(&payload.password, password_hash).map_err(|e| {
        error!("Failed to verify password: {}", e);
        SharedLinkError::InternalError {
            message: "Failed to verify password".into(),
        }
    })?;

    if !valid {
        return Err(SharedLinkError::InvalidPassword);
    }

    let document = shared_document(&state, &link).await?;
    Ok(Json(SharedDocumentMetadata::full(&document, true)))
}

pub async fn download_shared_document(
    State(state): State<Arc<AppState>>,
    client_ip: crate::utils::client_ip::ClientIp,
    Path(token): Path<String>,
    Json(payload): Json<PasswordPayload>,
) -> Result<Response<Body>, SharedLinkError> {
    serve_shared_document(&state, client_ip, &token, payload, false).await
}

pub async fn view_shared_document(
    State(state): State<Arc<AppState>>,
    client_ip: crate::utils::client_ip::ClientIp,
    Path(token): Path<String>,
    Json(payload): Json<PasswordPayload>,
) -> Result<Response<Body>, SharedLinkError> {
    serve_shared_document(&state, client_ip, &token, payload, true).await
}

async fn serve_shared_document(
    state: &Arc<AppState>,
    client_ip: crate::utils::client_ip::ClientIp,
    token: &str,
    payload: PasswordPayload,
    prefer_inline: bool,
) -> Result<Response<Body>, SharedLinkError> {
    // Rate limit public access per IP (general limit + password-specific limit if password provided)
    let client_ip = client_ip.or_unspecified();
    if let Err(retry_after) = state
        .rate_limiters
        .shared_link_public
        .check(&client_ip)
        .await
    {
        warn!("Rate limited shared link access from {}", client_ip);
        return Err(SharedLinkError::RateLimited {
            retry_after_secs: retry_after,
        });
    }
    if payload.password.is_some() {
        if let Err(retry_after) = state
            .rate_limiters
            .shared_link_password
            .check(&client_ip)
            .await
        {
            warn!(
                "Rate limited shared link password attempt from {}",
                client_ip
            );
            return Err(SharedLinkError::RateLimited {
                retry_after_secs: retry_after,
            });
        }
    }

    let link = state
        .db
        .get_shared_link_by_token(token)
        .await
        .map_err(|e| {
            error!("Failed to fetch shared link: {}", e);
            SharedLinkError::InternalError {
                message: "Failed to access shared link".into(),
            }
        })?
        .ok_or(SharedLinkError::NotFound)?;

    validate_shared_link(&link)?;
    verify_password_if_required(&link, payload.password.as_deref())?;

    let consumed = state
        .db
        .consume_shared_link_view(link.id)
        .await
        .map_err(|e| {
            error!("Failed to record shared link view: {}", e);
            SharedLinkError::InternalError {
                message: "Failed to access shared link".into(),
            }
        })?;
    if !consumed {
        return Err(SharedLinkError::MaxViewsReached);
    }

    let document = state
        .db
        .get_document_by_id_unfiltered(link.document_id)
        .await
        .map_err(|e| {
            error!("Failed to fetch document: {}", e);
            SharedLinkError::InternalError {
                message: "Failed to access shared document".into(),
            }
        })?
        .ok_or(SharedLinkError::DocumentNotFound)?;

    let file_data = state
        .file_service
        .read_file(&document.file_path)
        .await
        .map_err(|e| {
            error!("Failed to read document file: {}", e);
            SharedLinkError::InternalError {
                message: "Failed to read document file".into(),
            }
        })?;

    crate::http_security::user_content_response(
        &document.mime_type,
        &document.original_filename,
        prefer_inline,
        file_data,
    )
    .map_err(|e| {
        error!("Failed to build response: {}", e);
        SharedLinkError::InternalError {
            message: "Failed to serve document".into(),
        }
    })
}

fn verify_password_if_required(
    link: &crate::models::shared_link::SharedLink,
    password: Option<&str>,
) -> Result<(), SharedLinkError> {
    if let Some(hash) = &link.password_hash {
        let password = password.ok_or(SharedLinkError::PasswordRequired)?;
        let valid = bcrypt::verify(password, hash).map_err(|e| {
            error!("Failed to verify password: {}", e);
            SharedLinkError::InternalError {
                message: "Failed to verify password".into(),
            }
        })?;
        if !valid {
            return Err(SharedLinkError::InvalidPassword);
        }
    }
    Ok(())
}
