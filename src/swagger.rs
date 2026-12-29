use axum::Router;
use std::sync::Arc;
use utoipa::openapi::security::{Http, HttpAuthScheme, SecurityScheme};
use utoipa::{Modify, OpenApi};
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    models::label::{
        BulkUpdateRequest as LabelBulkUpdateRequest, CreateLabel, Label, LabelAssignment,
        LabelQuery, UpdateLabel,
    },
    models::metadata::{
        BulkUpdateDocumentMetadataRequest, BulkUpdateDocumentMetadataResponse, CreateMetadataField,
        DocumentMetadataResponse, DocumentMetadataValue, DocumentMetadataValueInput, MetadataField,
        MetadataFieldType, UpdateDocumentMetadataRequest, UpdateMetadataField,
    },
    models::source::{
        WebDAVConnectionResult, WebDAVCrawlEstimate, WebDAVSyncStatus, WebDAVTestConnection,
    },
    models::{
        BulkDeleteResponse, CreateNotification, CreateProcessedImage, CreateSource, CreateUser,
        DayCount, DocumentDuplicatesResponse, DocumentFilters, DocumentListResponse,
        DocumentOcrResponse, DocumentOperationResponse, DocumentResponse, DocumentSortField,
        EnhancedDocumentResponse, FacetItem, HighlightRange, IgnoredFileResponse,
        IgnoredFilesQuery, LocalFolderSourceConfig, LoginRequest, LoginResponse, MetadataCondition,
        MetadataFieldFacet, MetadataOp, MonthCount, Notification, NotificationSummary,
        PaginationInfo, ProcessedImage, S3SourceConfig, SearchFacetsResponse, SearchMode,
        SearchRequest, SearchResponse, SearchSnippet, SettingsResponse, SortOrder, Source,
        SourceArrivals, SourceResponse, SourceWithStats, UpdateSettings, UpdateSource, UpdateUser,
        UserResponse, WebDAVSourceConfig,
    },
    routes::{
        documents::BulkDeleteRequest,
        metrics::{
            DatabaseMetrics, DocumentMetrics, GeneralSystemMetrics, OcrMetrics, SystemMetrics,
            UserMetrics,
        },
    },
    AppState,
};

#[derive(OpenApi)]
#[openapi(
    paths(
        // Auth endpoints
        crate::routes::auth::register,
        crate::routes::auth::login,
        crate::routes::auth::me,
        crate::routes::auth::oidc_login,
        crate::routes::auth::oidc_callback,
        // Document endpoints
        crate::routes::documents::crud::upload_document,
        crate::routes::documents::crud::list_documents,
        crate::routes::documents::crud::get_document_by_id,
        crate::routes::documents::crud::delete_document,
        crate::routes::documents::bulk::bulk_delete_documents,
        crate::routes::documents::crud::download_document,
        crate::routes::documents::crud::view_document,
        crate::routes::documents::debug::get_document_thumbnail,
        crate::routes::documents::ocr::get_document_ocr,
        crate::routes::documents::debug::get_processed_image,
        crate::routes::documents::ocr::retry_ocr,
        crate::routes::documents::ocr::cancel_ocr,
        crate::routes::documents::debug::get_document_debug_info,
        crate::routes::documents::failed::get_failed_ocr_documents,
        crate::routes::documents::failed::view_failed_document,
        crate::routes::documents::bulk::delete_low_confidence_documents,
        crate::routes::documents::bulk::delete_failed_ocr_documents,
        crate::routes::documents::crud::get_user_duplicates,
        // Labels endpoints
        crate::routes::labels::get_labels,
        crate::routes::labels::create_label,
        crate::routes::labels::get_label,
        crate::routes::labels::update_label,
        crate::routes::labels::delete_label,
        crate::routes::labels::get_document_labels,
        crate::routes::labels::update_document_labels,
        crate::routes::labels::add_document_label,
        crate::routes::labels::remove_document_label,
        crate::routes::labels::bulk_update_document_labels,
        crate::routes::labels::create_shared_label,
        crate::routes::labels::list_label_grants,
        crate::routes::labels::replace_label_grants,
        // Groups endpoints
        crate::routes::groups::list_groups,
        crate::routes::groups::create_group,
        crate::routes::groups::get_group,
        crate::routes::groups::update_group,
        crate::routes::groups::delete_group,
        crate::routes::groups::list_group_members,
        crate::routes::groups::add_group_member,
        crate::routes::groups::remove_group_member,
        // Document metadata endpoints
        crate::routes::metadata::list_metadata_fields,
        crate::routes::metadata::create_metadata_field,
        crate::routes::metadata::get_metadata_field,
        crate::routes::metadata::update_metadata_field,
        crate::routes::metadata::delete_metadata_field,
        crate::routes::metadata::get_document_metadata,
        crate::routes::metadata::update_document_metadata,
        crate::routes::metadata::bulk_update_document_metadata,
        // Search endpoints
        crate::routes::search::search_documents,
        crate::routes::search::enhanced_search_documents,
        crate::routes::search::get_search_facets,
        crate::routes::search::search_timeline,
        // Settings endpoints
        crate::routes::settings::get_settings,
        crate::routes::settings::update_settings,
        // User endpoints
        crate::routes::users::list_users,
        crate::routes::users::create_user,
        crate::routes::users::get_user,
        crate::routes::users::update_user,
        crate::routes::users::delete_user,
        // Queue endpoints
        crate::routes::queue::get_queue_stats,
        crate::routes::queue::requeue_failed,
        crate::routes::queue::enqueue_pending_documents,
        crate::routes::queue::get_ocr_status,
        crate::routes::queue::pause_ocr_processing,
        crate::routes::queue::resume_ocr_processing,
        // Metrics endpoints
        crate::routes::metrics::get_system_metrics,
        crate::routes::prometheus_metrics::get_prometheus_metrics,
        // Notifications endpoints
        crate::routes::notifications::get_notifications,
        crate::routes::notifications::get_notification_summary,
        crate::routes::notifications::mark_notification_read,
        crate::routes::notifications::mark_all_notifications_read,
        crate::routes::notifications::delete_notification,
        // Sources endpoints
        crate::routes::sources::crud::list_sources,
        crate::routes::sources::arrivals::get_source_arrivals,
        crate::routes::sources::crud::create_source,
        crate::routes::sources::crud::get_source,
        crate::routes::sources::crud::update_source,
        crate::routes::sources::crud::delete_source,
        crate::routes::sources::sync::trigger_sync,
        crate::routes::sources::sync::stop_sync,
        crate::routes::sources::deep_scan::trigger_deep_scan,
        crate::routes::sources::progress_ws::sync_progress_websocket,
        crate::routes::sources::sync::get_sync_status,
        crate::routes::sources::validation::test_connection,
        crate::routes::sources::validation::validate_source,
        crate::routes::sources::estimation::estimate_crawl,
        crate::routes::sources::estimation::estimate_crawl_with_config,
        crate::routes::sources::validation::test_connection_with_config,
        // WebDAV endpoints
        crate::routes::webdav::start_webdav_sync,
        crate::routes::webdav::cancel_webdav_sync,
        crate::routes::webdav::get_webdav_sync_status,
        crate::routes::webdav::test_webdav_connection,
        crate::routes::webdav::estimate_webdav_crawl,
        // OCR endpoints
        crate::routes::ocr::get_available_languages,
        crate::ocr::api::health_check,
        // Ignored files endpoints
        crate::routes::ignored_files::list_ignored_files,
        crate::routes::ignored_files::get_ignored_file,
        crate::routes::ignored_files::delete_ignored_file,
        crate::routes::ignored_files::bulk_delete_ignored_files,
        crate::routes::ignored_files::get_ignored_files_stats,
        // Session endpoints
        crate::routes::auth::get_auth_config,
        crate::routes::auth::logout,
        crate::routes::auth::change_password,
        crate::routes::auth::oidc_exchange,
        // OCR retry endpoints
        crate::routes::documents_ocr_retry::bulk_retry_ocr,
        crate::routes::documents_ocr_retry::get_document_retry_history,
        crate::routes::documents_ocr_retry::get_ocr_retry_stats,
        crate::routes::documents_ocr_retry::get_retry_recommendations,
        crate::routes::documents::failed::get_failed_documents,
        // Source error endpoints
        crate::routes::source_errors::list_source_failures,
        crate::routes::source_errors::get_failure_stats,
        crate::routes::source_errors::get_retry_candidates,
        crate::routes::source_errors::get_source_failure,
        crate::routes::source_errors::retry_source_failure,
        crate::routes::source_errors::exclude_source_failure,
        crate::routes::source_errors::resolve_source_failure,
        crate::routes::source_errors::list_source_type_failures,
        crate::routes::source_errors::get_source_type_stats,
        // WebDAV scan failure endpoints
        crate::routes::webdav_scan_failures::list_scan_failures,
        crate::routes::webdav_scan_failures::get_scan_failure,
        crate::routes::webdav_scan_failures::retry_scan_failure,
        crate::routes::webdav_scan_failures::exclude_scan_failure,
        crate::routes::webdav_scan_failures::get_retry_candidates,
        // Settings and user watch directories
        crate::routes::settings::get_server_configuration,
        crate::routes::users::get_user_watch_directory,
        crate::routes::users::create_user_watch_directory,
        crate::routes::users::delete_user_watch_directory,
        // Health check
        crate::health_check,
    ),
    components(
        schemas(
            CreateUser, LoginRequest, LoginResponse, UserResponse, UpdateUser,
            DocumentResponse, SearchRequest, SearchResponse, EnhancedDocumentResponse,
            SettingsResponse, UpdateSettings, SearchMode, SearchSnippet, HighlightRange,
            DocumentSortField, SortOrder, DocumentFilters, MonthCount, SourceArrivals, DayCount,
            MetadataCondition, MetadataOp,
            FacetItem, MetadataFieldFacet, SearchFacetsResponse, Notification,
            NotificationSummary, CreateNotification,
            Source, SourceResponse, CreateSource, UpdateSource, SourceWithStats,
            WebDAVSourceConfig, LocalFolderSourceConfig, S3SourceConfig,
            WebDAVCrawlEstimate, WebDAVTestConnection, WebDAVConnectionResult, WebDAVSyncStatus,
            ProcessedImage, CreateProcessedImage, IgnoredFileResponse, IgnoredFilesQuery,
            crate::routes::ignored_files::BulkDeleteIgnoredFilesRequest,
            crate::routes::ignored_files::IgnoredFilesStats,
            crate::routes::ignored_files::SourceTypeCount,
            SystemMetrics, DatabaseMetrics, OcrMetrics, DocumentMetrics, UserMetrics, GeneralSystemMetrics,
            // Labels schemas
            Label, CreateLabel, UpdateLabel, LabelAssignment, LabelQuery, LabelBulkUpdateRequest,
            crate::models::label::LabelWithRole,
            crate::models::label_grant::LabelGrant,
            crate::models::label_grant::LabelGrantInput,
            crate::models::label_grant::LabelGrantRole,
            crate::models::label_grant::ReplaceLabelGrants,
            // Groups schemas
            crate::models::group::Group,
            crate::models::group::GroupMember,
            crate::models::group::CreateGroup,
            crate::models::group::UpdateGroup,
            crate::models::group::AddGroupMember,
            // Document metadata schemas
            MetadataField, MetadataFieldType, CreateMetadataField, UpdateMetadataField,
            DocumentMetadataResponse, DocumentMetadataValue, DocumentMetadataValueInput,
            UpdateDocumentMetadataRequest, BulkUpdateDocumentMetadataRequest,
            BulkUpdateDocumentMetadataResponse,
            // Document schemas
            BulkDeleteRequest, DocumentListResponse, DocumentOcrResponse, DocumentOperationResponse,
            BulkDeleteResponse, PaginationInfo, DocumentDuplicatesResponse, crate::routes::documents::RetryOcrRequest,
            crate::routes::documents::RetryOcrResponse,
            crate::routes::documents::CancelOcrResponse,
            // OCR schemas
            crate::models::AvailableLanguagesResponse, crate::models::LanguageInfo,
            crate::ocr::api::OcrHealthResponse, crate::errors::ApiErrorBody,
            // Sync progress schemas
            crate::services::sync_progress_tracker::SyncProgressInfo
        )
    ),
    tags(
        (name = "auth", description = "Authentication endpoints"),
        (name = "documents", description = "Document management endpoints"),
        (name = "labels", description = "Document labeling and categorization endpoints"),
        (name = "groups", description = "User group management endpoints"),
        (name = "metadata", description = "Custom document metadata endpoints"),
        (name = "search", description = "Document search endpoints"),
        (name = "settings", description = "User settings endpoints"),
        (name = "users", description = "User management endpoints"),
        (name = "queue", description = "OCR queue management endpoints"),
        (name = "metrics", description = "System metrics and monitoring endpoints"),
        (name = "notifications", description = "User notification endpoints"),
        (name = "sources", description = "Document source management endpoints"),
        (name = "webdav", description = "WebDAV synchronization endpoints"),
        (name = "ignored_files", description = "Ignored files management endpoints"),
        (name = "ocr", description = "OCR service management endpoints"),
        (name = "health", description = "Health check endpoint"),
    ),
    modifiers(&SecurityAddon),
    info(
        title = "Readur API",
        version = "2.9.0",
        description = "Document management and OCR processing API",
        contact(
            name = "Readur Team",
            email = "support@readur.dev"
        )
    ),
    // Every path already carries its full prefix ("/api/...", "/metrics"),
    // so the server is the site root: a "/api" server made Swagger UI call
    // "/api/api/...".
    servers(
        (url = "/", description = "This Readur server")
    )
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(Http::new(HttpAuthScheme::Bearer)),
            )
        }
    }
}

pub fn create_swagger_router() -> Router<Arc<AppState>> {
    SwaggerUi::new("/swagger-ui")
        .url("/api-docs/openapi.json", ApiDoc::openapi())
        .into()
}
