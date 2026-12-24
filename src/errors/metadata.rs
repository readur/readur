use axum::http::StatusCode;
use thiserror::Error;
use uuid::Uuid;

use super::{impl_into_response, AppError, ErrorCategory, ErrorSeverity};

/// Errors related to custom document metadata.
#[derive(Error, Debug)]
pub enum MetadataError {
    #[error("Label not found")]
    LabelNotFound,

    #[error("Metadata field not found")]
    FieldNotFound,

    #[error("Document not found")]
    DocumentNotFound,

    #[error("A metadata field named '{name}' already exists")]
    DuplicateFieldName { name: String },

    #[error("Invalid metadata field name: {reason}")]
    InvalidFieldName { reason: String },

    #[error("Description too long: {length} characters (max: {max_length})")]
    DescriptionTooLong { length: usize, max_length: usize },

    #[error("Invalid metadata field options: {reason}")]
    InvalidOptions { reason: String },

    #[error(
        "Removed options are still in use. Documents using them: {documents}, \
         of which no longer carry the field's label: {without_label}"
    )]
    OptionInUse { documents: i64, without_label: i64 },

    #[error("Maximum number of metadata fields ({max}) reached")]
    MaxMetadataFieldsReached { max: i64 },

    #[error("Invalid value for metadata field {field_id}: {reason}")]
    InvalidValue { field_id: Uuid, reason: String },

    #[error("Metadata field {field_id} is listed more than once")]
    DuplicateFieldValue { field_id: Uuid },

    #[error(
        "Metadata field '{name}' ({field_id}) only applies to documents that carry its label. \
         Documents without it: {documents}"
    )]
    FieldNotApplicable {
        field_id: Uuid,
        name: String,
        documents: i64,
    },

    #[error("Too many metadata values in one request (max: {max})")]
    TooManyValues { max: usize },

    #[error("Too many documents in one request (max: {max})")]
    TooManyDocuments { max: usize },

    /// A database failure; the cause is logged, never sent to the client.
    #[error("Internal error while handling document metadata")]
    Internal,
}

impl AppError for MetadataError {
    fn status_code(&self) -> StatusCode {
        match self {
            MetadataError::LabelNotFound
            | MetadataError::FieldNotFound
            | MetadataError::DocumentNotFound => StatusCode::NOT_FOUND,
            MetadataError::DuplicateFieldName { .. }
            | MetadataError::OptionInUse { .. }
            | MetadataError::MaxMetadataFieldsReached { .. } => StatusCode::CONFLICT,
            MetadataError::InvalidFieldName { .. }
            | MetadataError::DescriptionTooLong { .. }
            | MetadataError::InvalidOptions { .. }
            | MetadataError::InvalidValue { .. }
            | MetadataError::DuplicateFieldValue { .. }
            | MetadataError::FieldNotApplicable { .. }
            | MetadataError::TooManyValues { .. }
            | MetadataError::TooManyDocuments { .. } => StatusCode::BAD_REQUEST,
            MetadataError::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn user_message(&self) -> String {
        match self {
            MetadataError::LabelNotFound => "Label not found".to_string(),
            MetadataError::FieldNotFound => "Metadata field not found".to_string(),
            MetadataError::DocumentNotFound => "Document not found".to_string(),
            MetadataError::DuplicateFieldName { .. } => {
                "A metadata field with this name already exists".to_string()
            }
            MetadataError::InvalidFieldName { reason } => {
                format!("Invalid metadata field name: {}", reason)
            }
            MetadataError::DescriptionTooLong { max_length, .. } => {
                format!("Description too long (max {} characters)", max_length)
            }
            MetadataError::InvalidOptions { reason } => {
                format!("Invalid metadata field options: {}", reason)
            }
            MetadataError::OptionInUse { .. } => self.to_string(),
            MetadataError::MaxMetadataFieldsReached { max } => {
                format!("Maximum number of metadata fields ({}) reached", max)
            }
            MetadataError::InvalidValue { reason, .. } => {
                format!("Invalid metadata value: {}", reason)
            }
            MetadataError::DuplicateFieldValue { .. } => {
                "A metadata field is listed more than once".to_string()
            }
            MetadataError::FieldNotApplicable {
                name, documents, ..
            } => {
                format!(
                    "Metadata field '{}' only applies to documents that carry its label. \
                     Documents without it: {}",
                    name, documents
                )
            }
            MetadataError::TooManyValues { max } => {
                format!("Too many metadata values in one request (max {})", max)
            }
            MetadataError::TooManyDocuments { max } => {
                format!("Too many documents in one request (max {})", max)
            }
            MetadataError::Internal => {
                "Could not process document metadata. Please try again later.".to_string()
            }
        }
    }

    fn error_code(&self) -> &'static str {
        match self {
            MetadataError::LabelNotFound => "METADATA_LABEL_NOT_FOUND",
            MetadataError::FieldNotFound => "METADATA_FIELD_NOT_FOUND",
            MetadataError::DocumentNotFound => "METADATA_DOCUMENT_NOT_FOUND",
            MetadataError::DuplicateFieldName { .. } => "METADATA_DUPLICATE_FIELD_NAME",
            MetadataError::InvalidFieldName { .. } => "METADATA_INVALID_FIELD_NAME",
            MetadataError::DescriptionTooLong { .. } => "METADATA_DESCRIPTION_TOO_LONG",
            MetadataError::InvalidOptions { .. } => "METADATA_INVALID_OPTIONS",
            MetadataError::OptionInUse { .. } => "METADATA_OPTION_IN_USE",
            MetadataError::MaxMetadataFieldsReached { .. } => "METADATA_MAX_FIELDS_REACHED",
            MetadataError::InvalidValue { .. } => "METADATA_INVALID_VALUE",
            MetadataError::DuplicateFieldValue { .. } => "METADATA_DUPLICATE_FIELD_VALUE",
            MetadataError::FieldNotApplicable { .. } => "METADATA_FIELD_NOT_APPLICABLE",
            MetadataError::TooManyValues { .. } => "METADATA_TOO_MANY_VALUES",
            MetadataError::TooManyDocuments { .. } => "METADATA_TOO_MANY_DOCUMENTS",
            MetadataError::Internal => "METADATA_INTERNAL_ERROR",
        }
    }

    fn error_category(&self) -> ErrorCategory {
        ErrorCategory::Database
    }

    fn error_severity(&self) -> ErrorSeverity {
        match self {
            MetadataError::LabelNotFound
            | MetadataError::FieldNotFound
            | MetadataError::DocumentNotFound
            | MetadataError::DuplicateFieldName { .. } => ErrorSeverity::Expected,
            MetadataError::Internal => ErrorSeverity::Critical,
            _ => ErrorSeverity::Minor,
        }
    }

    fn suggested_action(&self) -> Option<String> {
        match self {
            MetadataError::OptionInUse { .. } => {
                Some("Keep the option or change the documents using it first, including any that no longer carry the field's label".to_string())
            }
            MetadataError::DuplicateFieldName { .. } => Some("Choose a different name".to_string()),
            _ => None,
        }
    }
}

impl_into_response!(MetadataError);

impl MetadataError {
    pub fn duplicate_field_name<S: Into<String>>(name: S) -> Self {
        Self::DuplicateFieldName { name: name.into() }
    }

    pub fn invalid_field_name<S: Into<String>>(reason: S) -> Self {
        Self::InvalidFieldName {
            reason: reason.into(),
        }
    }

    pub fn invalid_options<S: Into<String>>(reason: S) -> Self {
        Self::InvalidOptions {
            reason: reason.into(),
        }
    }

    pub fn invalid_value<S: Into<String>>(field_id: Uuid, reason: S) -> Self {
        Self::InvalidValue {
            field_id,
            reason: reason.into(),
        }
    }
}
