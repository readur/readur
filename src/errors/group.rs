use axum::http::StatusCode;
use thiserror::Error;
use uuid::Uuid;

use super::{impl_into_response, AppError, ErrorCategory, ErrorSeverity};

/// Errors related to group management operations
#[derive(Error, Debug)]
pub enum GroupError {
    #[error("Group not found")]
    NotFound,

    #[error("Group with ID {id} not found")]
    NotFoundById { id: Uuid },

    #[error("Group with name '{name}' already exists")]
    DuplicateName { name: String },

    #[error("Group name '{name}' is invalid: {reason}")]
    InvalidName { name: String, reason: String },

    #[error("Group description too long: {length} characters (max: {max_length})")]
    DescriptionTooLong { length: usize, max_length: usize },

    #[error("User {user_id} not found")]
    UserNotFound { user_id: Uuid },

    /// A database failure; the cause is logged, never sent to the client.
    #[error("Internal error while saving the group")]
    Internal,
}

impl AppError for GroupError {
    fn status_code(&self) -> StatusCode {
        match self {
            GroupError::NotFound | GroupError::NotFoundById { .. } => StatusCode::NOT_FOUND,
            GroupError::DuplicateName { .. } => StatusCode::CONFLICT,
            GroupError::InvalidName { .. } => StatusCode::BAD_REQUEST,
            GroupError::DescriptionTooLong { .. } => StatusCode::BAD_REQUEST,
            GroupError::UserNotFound { .. } => StatusCode::NOT_FOUND,
            GroupError::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn user_message(&self) -> String {
        match self {
            GroupError::NotFound | GroupError::NotFoundById { .. } => "Group not found".to_string(),
            GroupError::DuplicateName { .. } => "A group with this name already exists".to_string(),
            GroupError::InvalidName { reason, .. } => format!("Invalid group name: {}", reason),
            GroupError::DescriptionTooLong { max_length, .. } => {
                format!("Description too long (max {} characters)", max_length)
            }
            GroupError::UserNotFound { .. } => "User not found".to_string(),
            GroupError::Internal => "Could not save the group. Please try again later.".to_string(),
        }
    }

    fn error_code(&self) -> &'static str {
        match self {
            GroupError::NotFound => "GROUP_NOT_FOUND",
            GroupError::NotFoundById { .. } => "GROUP_NOT_FOUND_BY_ID",
            GroupError::DuplicateName { .. } => "GROUP_DUPLICATE_NAME",
            GroupError::InvalidName { .. } => "GROUP_INVALID_NAME",
            GroupError::DescriptionTooLong { .. } => "GROUP_DESCRIPTION_TOO_LONG",
            GroupError::UserNotFound { .. } => "GROUP_USER_NOT_FOUND",
            GroupError::Internal => "GROUP_INTERNAL_ERROR",
        }
    }

    fn error_category(&self) -> ErrorCategory {
        ErrorCategory::Database
    }

    fn error_severity(&self) -> ErrorSeverity {
        match self {
            GroupError::NotFound
            | GroupError::NotFoundById { .. }
            | GroupError::DuplicateName { .. }
            | GroupError::UserNotFound { .. } => ErrorSeverity::Expected,
            _ => ErrorSeverity::Minor,
        }
    }

    fn suppression_key(&self) -> Option<String> {
        match self {
            GroupError::NotFound => Some("group_not_found".to_string()),
            GroupError::DuplicateName { name } => Some(format!("group_duplicate_{}", name)),
            _ => None,
        }
    }

    fn suggested_action(&self) -> Option<String> {
        match self {
            GroupError::DuplicateName { .. } => {
                Some("Please choose a different name for the group".to_string())
            }
            GroupError::DescriptionTooLong { max_length, .. } => Some(format!(
                "Shorten description to {} characters or less",
                max_length
            )),
            _ => None,
        }
    }
}

impl_into_response!(GroupError);

/// Convenience methods for creating common group errors
impl GroupError {
    pub fn not_found_by_id(id: Uuid) -> Self {
        Self::NotFoundById { id }
    }

    pub fn duplicate_name<S: Into<String>>(name: S) -> Self {
        Self::DuplicateName { name: name.into() }
    }

    pub fn invalid_name<S: Into<String>>(name: S, reason: S) -> Self {
        Self::InvalidName {
            name: name.into(),
            reason: reason.into(),
        }
    }

    pub fn description_too_long(length: usize, max_length: usize) -> Self {
        Self::DescriptionTooLong { length, max_length }
    }

    pub fn user_not_found(user_id: Uuid) -> Self {
        Self::UserNotFound { user_id }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_variant_maps_to_a_status_and_a_stable_code() {
        let cases = [
            (
                GroupError::NotFound,
                StatusCode::NOT_FOUND,
                "GROUP_NOT_FOUND",
            ),
            (
                GroupError::not_found_by_id(Uuid::nil()),
                StatusCode::NOT_FOUND,
                "GROUP_NOT_FOUND_BY_ID",
            ),
            (
                GroupError::duplicate_name("Finance"),
                StatusCode::CONFLICT,
                "GROUP_DUPLICATE_NAME",
            ),
            (
                GroupError::invalid_name("x", "y"),
                StatusCode::BAD_REQUEST,
                "GROUP_INVALID_NAME",
            ),
            (
                GroupError::description_too_long(10, 5),
                StatusCode::BAD_REQUEST,
                "GROUP_DESCRIPTION_TOO_LONG",
            ),
            (
                GroupError::user_not_found(Uuid::nil()),
                StatusCode::NOT_FOUND,
                "GROUP_USER_NOT_FOUND",
            ),
            (
                GroupError::Internal,
                StatusCode::INTERNAL_SERVER_ERROR,
                "GROUP_INTERNAL_ERROR",
            ),
        ];
        for (error, status, code) in cases {
            assert_eq!(error.status_code(), status);
            assert_eq!(error.error_code(), code);
            assert!(!error.user_message().is_empty());
        }
    }
}
