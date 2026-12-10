use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema, TS)]
#[ts(export)]
pub struct SharedLink {
    pub id: Uuid,
    pub document_id: Uuid,
    pub created_by: Uuid,
    pub token: String,
    #[serde(skip_serializing)]
    #[ts(skip)]
    pub password_hash: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub max_views: Option<i32>,
    pub view_count: i32,
    pub is_revoked: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export, optional_fields)]
pub struct CreateSharedLinkRequest {
    pub document_id: Uuid,
    pub password: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub max_views: Option<i32>,
}

#[derive(Debug, Serialize, ToSchema, TS)]
#[ts(export)]
pub struct SharedLinkResponse {
    pub id: Uuid,
    pub document_id: Uuid,
    pub token: String,
    pub url: String,
    pub has_password: bool,
    pub expires_at: Option<DateTime<Utc>>,
    pub max_views: Option<i32>,
    pub view_count: i32,
    pub is_expired: bool,
    pub is_revoked: bool,
    pub created_at: DateTime<Utc>,
}

impl SharedLinkResponse {
    pub fn from_shared_link(link: SharedLink, base_url: &str) -> Self {
        let is_expired = link.expires_at.map_or(false, |exp| exp < Utc::now())
            || link.max_views.map_or(false, |max| link.view_count >= max);

        Self {
            id: link.id,
            document_id: link.document_id,
            token: link.token.clone(),
            url: format!("{}/shared/{}", base_url, link.token),
            has_password: link.password_hash.is_some(),
            expires_at: link.expires_at,
            max_views: link.max_views,
            view_count: link.view_count,
            is_expired,
            is_revoked: link.is_revoked,
            created_at: link.created_at,
        }
    }
}

/// Request body for accessing a password-protected shared link
#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export, optional_fields)]
pub struct SharedLinkPasswordRequest {
    pub password: String,
}

/// Metadata response for public shared link access.
///
/// For a password-protected link the document fields are omitted until the
/// password is verified; the verify endpoint returns them all.
#[derive(Debug, Serialize, ToSchema, TS)]
#[ts(export)]
pub struct SharedDocumentMetadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub filename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub original_filename: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub file_size: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub mime_type: Option<String>,
    pub requires_password: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub created_at: Option<DateTime<Utc>>,
}

impl SharedDocumentMetadata {
    /// Every field, for an unprotected link or after the password is verified.
    pub fn full(document: &crate::models::Document, requires_password: bool) -> Self {
        Self {
            filename: Some(document.filename.clone()),
            original_filename: Some(document.original_filename.clone()),
            file_size: Some(document.file_size),
            mime_type: Some(document.mime_type.clone()),
            requires_password,
            created_at: Some(document.created_at),
        }
    }

    /// Only the fact that a password is needed, for a protected link.
    pub fn locked() -> Self {
        Self {
            filename: None,
            original_filename: None,
            file_size: None,
            mime_type: None,
            requires_password: true,
            created_at: None,
        }
    }
}
