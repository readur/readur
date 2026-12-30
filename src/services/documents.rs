//! Document operations shared by the REST document handlers and
//! the MCP tools (`mcp::tools::documents`), so both enforce the same access
//! rules and run the same upload pipeline.
//!
//! Lookups return `Ok(None)` when the caller cannot see the document, so a
//! foreign document is indistinguishable from a missing one.

use std::collections::HashMap;

use anyhow::Result;
use chrono::Utc;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::{
    errors::document::DocumentError,
    ingestion::document_ingestion::{
        DeduplicationPolicy, DocumentIngestionService, IngestionResult, USER_UPLOAD_SOURCE_TYPE,
    },
    models::{
        DocumentFilters, DocumentOcrResponse, DocumentPaginationInfo, DocumentResponse,
        DocumentSortField, DocumentUploadResponse, FileIngestionInfo, PaginatedDocumentsResponse,
        SortOrder, User,
    },
    ocr::{
        priority::user_priority_for_file_size, queue::EnqueueOutcome,
        user_settings::max_upload_bytes,
    },
    services::ingestion_error::categorize_ingestion_error,
    AppState,
};

/// Upload warnings (`DocumentUploadResponse::warnings`). Public so the MCP
/// upload tool can recognise them and tell the model what to do next.
pub const OCR_NOT_QUEUED_WARNING: &str =
    "The document could not be queued for OCR; retry OCR for it.";
pub const LABELS_NOT_APPLIED_WARNING: &str = "The requested labels could not be applied.";
pub const BACKGROUND_OCR_OFF_WARNING: &str =
    "Background OCR is off in your settings, so the document was not queued for OCR; retry OCR for it to process it.";

/// One page of the caller's documents, with labels and OCR progress.
/// Callers validate `filters` first.
pub async fn list_documents(
    state: &AppState,
    user: &User,
    filters: &DocumentFilters,
    sort_by: Option<DocumentSortField>,
    sort_order: Option<SortOrder>,
    limit: i64,
    offset: i64,
) -> Result<PaginatedDocumentsResponse> {
    // Sequential on purpose: running these concurrently would hold two
    // pool connections per list call, doubling pool pressure under load for
    // one round trip of latency.
    let total = state
        .db
        .count_documents_filtered(user.id, user.role, filters)
        .await?;
    let documents = state
        .db
        .list_documents_filtered(
            user.id, user.role, filters, sort_by, sort_order, limit, offset,
        )
        .await?;

    let document_ids: Vec<Uuid> = documents.iter().map(|d| d.document.id).collect();
    let mut labels: HashMap<_, _> = state
        .db
        .get_labels_for_documents(&document_ids, user.id, user.role)
        .await?
        .into_iter()
        .collect();
    // Documents shared with the caller belong to someone else, so a page names their owners.
    let owner_ids: Vec<Uuid> = documents.iter().map(|d| d.document.user_id).collect();
    let mut usernames = state.db.get_usernames_by_ids(&owner_ids).await?;

    let documents = documents
        .into_iter()
        .map(|item| {
            let mut response = DocumentResponse::for_role(item.document, user.role);
            if let Some(labels) = labels.remove(&response.id) {
                response.labels = labels;
            }
            response.username = usernames.get(&response.user_id).cloned();
            response.ocr_progress_current = item.ocr_progress_current;
            response.ocr_progress_total = item.ocr_progress_total;
            response
        })
        .collect();

    Ok(PaginatedDocumentsResponse {
        documents,
        pagination: DocumentPaginationInfo {
            total,
            limit,
            offset,
            has_more: offset.saturating_add(limit) < total,
        },
    })
}

/// Full metadata for one document: labels, owner username and live OCR
/// progress while it is being processed.
pub async fn get_document(
    state: &AppState,
    user: &User,
    document_id: Uuid,
) -> Result<Option<DocumentResponse>> {
    let Some(document) = state
        .db
        .get_document_by_id(document_id, user.id, user.role)
        .await?
    else {
        return Ok(None);
    };

    // Sequential for the same reason as `list_documents`.
    let labels = state
        .db
        .get_document_labels_for_viewer(document_id, user.id, user.role, document.user_id)
        .await?;
    let owner = state.db.get_user_by_id(document.user_id).await?;
    let username = owner.map(|owner| owner.username);

    let mut response = DocumentResponse::for_role(document, user.role);
    response.labels = labels;
    response.username = username;
    if response.ocr_status.as_deref() == Some("processing") {
        if let Some((current, total)) = ocr_progress(state, document_id).await {
            response.ocr_progress_current = current;
            response.ocr_progress_total = total;
        }
    }
    Ok(Some(response))
}

/// The document's OCR text and status.
pub async fn get_document_ocr(
    state: &AppState,
    user: &User,
    document_id: Uuid,
) -> Result<Option<DocumentOcrResponse>> {
    let Some(document) = state
        .db
        .get_document_by_id(document_id, user.id, user.role)
        .await?
    else {
        return Ok(None);
    };

    let pages_processed = if document.ocr_status.as_deref() == Some("processing") {
        ocr_progress(state, document_id)
            .await
            .and_then(|(current, _)| current)
    } else {
        None
    };

    Ok(Some(DocumentOcrResponse {
        id: document.id,
        filename: document.original_filename,
        has_ocr_text: document.ocr_text.is_some(),
        ocr_text: document.ocr_text,
        ocr_confidence: document.ocr_confidence,
        ocr_status: document.ocr_status,
        ocr_processing_time_ms: document.ocr_processing_time_ms,
        detected_language: None,
        pages_processed,
    }))
}

/// `(progress_current, progress_total)` of an in-flight OCR job. Best effort:
/// a failed lookup only hides the progress bar.
async fn ocr_progress(state: &AppState, document_id: Uuid) -> Option<(Option<i32>, Option<i32>)> {
    sqlx::query_as::<_, (Option<i32>, Option<i32>)>(
        "SELECT progress_current, progress_total FROM ocr_queue WHERE document_id = $1 AND status = 'processing' LIMIT 1",
    )
    .bind(document_id)
    .fetch_optional(&state.db.pool)
    .await
    .ok()
    .flatten()
}

/// Deletes a document and its stored files. Returns `false` when the caller
/// has no such document.
pub async fn delete_document(state: &AppState, user: &User, document_id: Uuid) -> Result<bool> {
    let Some(document) = state
        .db
        .get_owned_document_by_id(document_id, user.id, user.role)
        .await?
    else {
        return Ok(false);
    };

    if !state
        .db
        .delete_document_by_user(
            document_id,
            user.id,
            user.role,
            crate::db::ignored_files::REASON_DELETED_BY_USER,
        )
        .await?
    {
        return Ok(false);
    }

    if let Err(e) = state.file_service.delete_document_files(&document).await {
        // The database row is gone; orphaned files are only wasted space.
        warn!("Failed to delete files for document {}: {}", document_id, e);
    }
    info!("Document deleted successfully: {}", document_id);
    Ok(true)
}

/// A file to ingest on behalf of a user.
#[derive(Debug, Default)]
pub struct UploadRequest {
    pub filename: String,
    pub mime_type: String,
    pub data: Vec<u8>,
    /// Already-validated OCR languages to store as the user's preference.
    pub ocr_languages: Vec<String>,
    /// Legacy single-language preference, used when `ocr_languages` is empty.
    pub ocr_language: Option<String>,
    /// Labels (owned by the uploader) to attach to the document.
    pub label_ids: Vec<Uuid>,
}

/// Validates, stores and ingests an upload, attaches its labels and queues
/// it for OCR.
///
/// A file identical to one the caller already has is rejected with
/// `DocumentError::Conflict` (409), with no labels applied. This is the REST
/// contract the web UI relies on: it treats any success as a new document
/// (marks it new on the Board) and shows the conflict message, which names
/// the existing document, as the reason the file was not uploaded.
pub async fn upload_document(
    state: &AppState,
    user: &User,
    request: UploadRequest,
) -> Result<DocumentUploadResponse, DocumentError> {
    ingest_upload(state, user, request, DeduplicationPolicy::Skip).await
}

/// Like [`upload_document`], but a file identical to one the caller already
/// has returns that document (status `"duplicate"`) with the requested
/// labels applied to it, instead of an error. For clients that want the
/// upload to be idempotent, such as the MCP `upload_document` tool.
pub async fn upload_document_or_existing(
    state: &AppState,
    user: &User,
    request: UploadRequest,
) -> Result<DocumentUploadResponse, DocumentError> {
    ingest_upload(state, user, request, DeduplicationPolicy::ReturnExisting).await
}

/// The shared upload pipeline; `on_duplicate` decides what an upload of
/// content the caller already has does (`Skip` rejects it, `ReturnExisting`
/// returns the existing document).
async fn ingest_upload(
    state: &AppState,
    user: &User,
    request: UploadRequest,
    on_duplicate: DeduplicationPolicy,
) -> Result<DocumentUploadResponse, DocumentError> {
    let UploadRequest {
        filename,
        mime_type,
        data,
        ocr_languages,
        ocr_language,
        label_ids,
    } = request;

    check_upload_filename(&filename)?;
    let owner_settings = upload_settings(state, user.id).await?;
    check_upload_size_against(
        &filename,
        data.len(),
        max_upload_bytes(state.config.max_file_size_mb, owner_settings.as_ref()),
    )?;
    let queue_ocr = owner_settings
        .as_ref()
        .is_none_or(|settings| settings.enable_background_ocr);

    check_labels_assignable(state, user, &label_ids).await?;

    info!("Uploading document: {} ({} bytes)", filename, data.len());

    let mime_type = stored_upload_mime(&data, &filename, &mime_type);
    let file_info = upload_file_info(user, &filename, &mime_type, &data).await;

    let ingestion_service =
        DocumentIngestionService::new(state.db.clone(), state.file_service.as_ref().clone());
    let ingestion_start = std::time::Instant::now();
    let result = ingestion_service
        .ingest_from_file_info(
            &file_info,
            data,
            user.id,
            on_duplicate,
            USER_UPLOAD_SOURCE_TYPE,
            None,
        )
        .await;

    match result {
        Ok(IngestionResult::Created(document)) => Ok(finish_new_upload(
            state,
            user,
            document,
            &label_ids,
            &ocr_languages,
            ocr_language.as_deref(),
            queue_ocr,
        )
        .await),
        Ok(IngestionResult::ExistingDocument(existing)) => {
            Ok(existing_upload(state, user, existing, &label_ids).await)
        }
        Ok(IngestionResult::Skipped {
            existing_document_id,
            reason,
        }) => Err(rejected_upload(format!(
            "Document upload skipped - {}: {}",
            reason, existing_document_id
        ))),
        Ok(IngestionResult::TrackedAsDuplicate {
            existing_document_id,
        }) => Err(rejected_upload(format!(
            "Document tracked as duplicate: {}",
            existing_document_id
        ))),
        Ok(IngestionResult::Ignored { ignored_file_id }) => {
            Err(ignored_upload(&filename, ignored_file_id))
        }
        Err(e) => {
            warn!(
                "Upload of {} failed after {:?}",
                filename,
                ingestion_start.elapsed()
            );
            Err(categorize_ingestion_error(&e))
        }
    }
}

/// The uploading user's saved settings (`None` when they have never saved any).
async fn upload_settings(
    state: &AppState,
    user_id: Uuid,
) -> Result<Option<crate::models::Settings>, DocumentError> {
    state.db.get_user_settings(user_id).await.map_err(|e| {
        error!("Failed to load settings for upload by {}: {}", user_id, e);
        DocumentError::InternalServerError("Failed to load your settings")
    })
}

/// Rejects an upload larger than the user's limit: their own
/// `max_file_size_mb`, capped by the server's `MAX_FILE_SIZE_MB`.
pub async fn check_upload_size(
    state: &AppState,
    user_id: Uuid,
    filename: &str,
    size: usize,
) -> Result<(), DocumentError> {
    let settings = upload_settings(state, user_id).await?;
    check_upload_size_against(
        filename,
        size,
        max_upload_bytes(state.config.max_file_size_mb, settings.as_ref()),
    )
}

fn check_upload_size_against(
    filename: &str,
    size: usize,
    max_bytes: u64,
) -> Result<(), DocumentError> {
    if size as u64 > max_bytes {
        let msg = format!(
            "File '{}' size ({} bytes) exceeds maximum allowed size ({} bytes / {}MB)",
            filename,
            size,
            max_bytes,
            max_bytes / (1024 * 1024)
        );
        warn!("{}", msg);
        return Err(DocumentError::PayloadTooLarge(msg));
    }
    Ok(())
}

/// Post-ingestion steps for a newly stored upload: language preference,
/// OCR queueing and labels. Infallible by design (see the comment inside).
async fn finish_new_upload(
    state: &AppState,
    user: &User,
    document: crate::models::Document,
    label_ids: &[Uuid],
    ocr_languages: &[String],
    ocr_language: Option<&str>,
    queue_ocr: bool,
) -> DocumentUploadResponse {
    info!("Document uploaded successfully: {}", document.id);
    // The document is stored at this point, so nothing below may fail
    // the upload: a retry would only hit deduplication and never queue
    // OCR. Queue OCR first, then label; report failures as warnings.
    store_language_preference(state, user, ocr_languages, ocr_language).await;

    // The owner's enable_background_ocr setting decides whether it is queued
    let mut warnings: Vec<String> = if queue_ocr {
        queue_upload_for_ocr(state, &document)
            .await
            .into_iter()
            .collect()
    } else {
        info!(
            "Background OCR is off for {}; {} not queued",
            user.id, document.id
        );
        vec![BACKGROUND_OCR_OFF_WARNING.to_string()]
    };
    warnings.extend(attach_labels(state, user, document.id, label_ids).await);

    DocumentUploadResponse {
        id: document.id,
        filename: document.filename,
        file_size: document.file_size,
        mime_type: document.mime_type,
        status: "success".to_string(),
        message: "Document uploaded successfully".to_string(),
        warnings,
    }
}

/// Rejects an upload filename that no storage backend should accept
/// (control characters, path separators, reserved names, ...), so every
/// backend gets the same check, not only local storage.
fn check_upload_filename(filename: &str) -> Result<(), DocumentError> {
    crate::utils::security::validate_filename(filename)
        .map(|_| ())
        .map_err(|e| DocumentError::BadRequest(format!("Invalid filename: {}", e)))
}

/// The MIME type to store for an upload: detected from its bytes (falling
/// back to the declared type when the bytes are not recognised), and never
/// an active content type. When detection says active content (e.g. a text
/// file that starts with markup) but the client declared a safe-inline type,
/// the declared type is kept: it is served with `nosniff` and never executes.
/// Otherwise active content is stored as `application/octet-stream`.
fn stored_upload_mime(data: &[u8], filename: &str, declared: &str) -> String {
    use crate::utils::security::{is_active_content_mime, is_safe_inline_mime};
    let detected =
        crate::mime_detection::detect_mime_from_content(data, filename, Some(declared)).mime_type;
    if !is_active_content_mime(&detected) {
        return detected;
    }
    if is_safe_inline_mime(declared) {
        return declared.to_string();
    }
    warn!(
        "Upload {:?} has active content type {:?} (declared {:?}); storing as application/octet-stream",
        filename, detected, declared
    );
    "application/octet-stream".to_string()
}

/// Describes an uploaded file for ingestion, including any metadata that
/// can be extracted from its content.
async fn upload_file_info(
    user: &User,
    filename: &str,
    mime_type: &str,
    data: &[u8],
) -> FileIngestionInfo {
    let now = Utc::now();
    let virtual_path = format!("upload/{}", filename);
    let mut file_info = FileIngestionInfo {
        relative_path: virtual_path.clone(),
        full_path: virtual_path.clone(),
        #[allow(deprecated)]
        path: virtual_path,
        name: filename.to_string(),
        size: data.len() as i64,
        mime_type: mime_type.to_string(),
        last_modified: Some(now),
        etag: format!("{}-{}", data.len(), now.timestamp()),
        is_directory: false,
        created_at: Some(now),
        permissions: None,
        owner: Some(user.username.clone()),
        group: None,
        metadata: None,
    };
    match crate::metadata_extraction::extract_content_metadata(data, mime_type, filename).await {
        Ok(metadata) => file_info.metadata = metadata,
        Err(e) => warn!("Failed to extract metadata from {}: {}", filename, e),
    }

    file_info
}

/// Fails an upload whose labels are not all ones the caller may assign: its own, or shared labels
/// it is a contributor of. A label it can see but only as a viewer is reported apart from one it
/// cannot see at all, so a caller learns nothing about labels it has no access to.
async fn check_labels_assignable(
    state: &AppState,
    user: &User,
    label_ids: &[Uuid],
) -> Result<(), DocumentError> {
    let assignable = state
        .db
        .assignable_label_ids(label_ids, user.id, user.role)
        .await
        .map_err(|e| {
            error!("Failed to verify upload labels: {}", e);
            DocumentError::InternalServerError("Failed to verify labels")
        })?;
    if assignable.len() == label_ids.len() {
        return Ok(());
    }
    let roles = state
        .db
        .effective_label_roles(label_ids, user.id, user.role)
        .await
        .map_err(|e| {
            error!("Failed to verify upload labels: {}", e);
            DocumentError::InternalServerError("Failed to verify labels")
        })?;
    if label_ids
        .iter()
        .any(|id| !assignable.contains(id) && roles.contains_key(id))
    {
        return Err(DocumentError::BadRequest(
            "One or more labels require the contributor role".to_string(),
        ));
    }
    Err(DocumentError::BadRequest(
        "One or more labels were not found".to_string(),
    ))
}

/// An upload identical to one of the caller's documents: return that
/// document, still applying any requested labels to it.
async fn existing_upload(
    state: &AppState,
    user: &User,
    existing: crate::models::Document,
    label_ids: &[Uuid],
) -> DocumentUploadResponse {
    warn!("Duplicate document upload attempted: {}", existing.id);
    let warnings = attach_labels(state, user, existing.id, label_ids)
        .await
        .into_iter()
        .collect();
    DocumentUploadResponse {
        id: existing.id,
        filename: existing.filename,
        file_size: existing.file_size,
        mime_type: existing.mime_type,
        status: "duplicate".to_string(),
        message: "Document already exists".to_string(),
        warnings,
    }
}

/// The conflict reported for an ingestion that stored nothing.
fn rejected_upload(msg: String) -> DocumentError {
    info!("{}", msg);
    DocumentError::Conflict(msg)
}

/// Uploads are never checked against the ignored-files list
/// (`USER_UPLOAD_SOURCE_TYPE`), so an upload reported as ignored is an
/// ingestion bug.
fn ignored_upload(filename: &str, ignored_file_id: Uuid) -> DocumentError {
    error!(
        "Upload of {} was reported as ignored ({})",
        filename, ignored_file_id
    );
    DocumentError::InternalServerError("Failed to ingest document")
}

/// Queues a new upload for OCR, returning a warning if that failed.
async fn queue_upload_for_ocr(
    state: &AppState,
    document: &crate::models::Document,
) -> Option<String> {
    match state
        .queue_service
        .enqueue_document(
            document.id,
            user_priority_for_file_size(document.file_size),
            document.file_size,
        )
        .await
    {
        // A brand-new document cannot already have a job, but if it does
        // its OCR will run all the same.
        Ok(EnqueueOutcome::Queued(_) | EnqueueOutcome::AlreadyQueued) => {
            info!("Document {} enqueued for OCR processing", document.id);
            None
        }
        Err(e) => {
            error!("Failed to enqueue document {} for OCR: {}", document.id, e);
            Some(OCR_NOT_QUEUED_WARNING.to_string())
        }
    }
}

/// Attaches the requested labels, returning a warning instead of an error
/// on failure: by now the document is stored and must stay that way.
async fn attach_labels(
    state: &AppState,
    user: &User,
    document_id: Uuid,
    label_ids: &[Uuid],
) -> Option<String> {
    let result = state
        .db
        .add_labels_to_document(document_id, label_ids, user.id, user.role)
        .await;
    result.err().map(|e| {
        error!("Failed to label document {}: {}", document_id, e);
        LABELS_NOT_APPLIED_WARNING.to_string()
    })
}

/// Stores the OCR languages an upload or retry asked for as the user's
/// preference. Failures are logged, not returned: the document is already
/// stored and queued.
async fn store_language_preference(
    state: &AppState,
    user: &User,
    languages: &[String],
    language: Option<&str>,
) {
    if let Some(primary) = languages.first() {
        store_preferred_languages(state, user, languages, primary).await;
    } else if let Some(lang) = language {
        match state.db.update_user_ocr_language(user.id, lang).await {
            Ok(_) => info!("Updated user {} OCR language to: {}", user.id, lang),
            Err(e) => warn!("Failed to update user OCR language to {}: {}", lang, e),
        }
    }
}

/// Stores a multi-language OCR preference with `primary` first, if the
/// combination is valid.
async fn store_preferred_languages(
    state: &AppState,
    user: &User,
    languages: &[String],
    primary: &str,
) {
    let health_checker = crate::ocr::health::OcrHealthChecker::new();
    if let Err(e) = health_checker.validate_preferred_languages(languages) {
        warn!(
            "Invalid language combination provided, not updating user settings: {}",
            e
        );
        return;
    }
    save_preferred_languages(state, user, languages, primary).await;
}

/// Saves an already validated multi-language OCR preference.
async fn save_preferred_languages(
    state: &AppState,
    user: &User,
    languages: &[String],
    primary: &str,
) {
    let update = crate::models::UpdateSettings::language_update(
        languages.to_vec(),
        primary.to_string(),
        primary.to_string(),
    );
    match state.db.create_or_update_settings(user.id, &update).await {
        Ok(_) => info!(
            "Updated user {} preferred languages to: {:?}",
            user.id, languages
        ),
        Err(e) => warn!(
            "Failed to update user preferred languages to {:?}: {}",
            languages, e
        ),
    }
}

/// Outcome of a manual OCR retry.
#[derive(Debug, serde::Serialize)]
pub struct OcrRetryOutcome {
    /// False when OCR was already running, so nothing was queued.
    pub queued: bool,
    pub message: String,
}

/// Queues a document for another OCR pass, optionally storing new OCR
/// languages as the user's preference first. Invalid languages are a
/// `BadRequest`; a missing or foreign document is `NotFound`.
pub async fn retry_document_ocr(
    state: &AppState,
    user: &User,
    document_id: Uuid,
    languages: Option<&[String]>,
    language: Option<&str>,
) -> Result<OcrRetryOutcome, DocumentError> {
    let document = state
        .db
        .get_owned_document_by_id(document_id, user.id, user.role)
        .await
        .map_err(|e| {
            error!("Database error getting document {}: {}", document_id, e);
            DocumentError::InternalServerError("Failed to load document")
        })?
        .ok_or(DocumentError::NotFound)?;

    // No early return on the document's own `ocr_status`: 'processing' can
    // be stale (a worker died mid-job), and a retried 'failed' document stays
    // 'failed' until a worker claims it. Only the queue knows whether a job
    // is active, and the enqueue below asks it atomically.
    let health_checker = crate::ocr::health::OcrHealthChecker::new();
    if let Some(languages) = languages {
        health_checker
            .validate_preferred_languages(languages)
            .map_err(|e| {
                warn!(
                    "Invalid OCR languages {:?} for document {}: {}",
                    languages, document_id, e
                );
                DocumentError::BadRequest(format!("Invalid OCR languages: {}", e))
            })?;
        if let Some(primary) = languages.first() {
            save_preferred_languages(state, user, languages, primary).await;
        }
    } else if let Some(lang) = language {
        health_checker.validate_language(lang).map_err(|e| {
            warn!(
                "Invalid OCR language '{}' for document {}: {}",
                lang, document_id, e
            );
            DocumentError::BadRequest(format!("Invalid OCR language '{}': {}", lang, e))
        })?;
        store_language_preference(state, user, &[], Some(lang)).await;
    }

    let outcome = state
        .queue_service
        .enqueue_document(
            document.id,
            user_priority_for_file_size(document.file_size),
            document.file_size,
        )
        .await
        .map_err(|e| {
            error!("Failed to queue document {} for OCR: {}", document_id, e);
            DocumentError::InternalServerError("Failed to queue document for OCR")
        })?;
    if outcome == EnqueueOutcome::AlreadyQueued {
        return Ok(OcrRetryOutcome {
            queued: false,
            message: "The document is already queued for OCR".to_string(),
        });
    }
    info!("Document {} queued for OCR retry", document_id);
    Ok(OcrRetryOutcome {
        queued: true,
        message: "Document queued for OCR processing".to_string(),
    })
}

/// Outcome of a request to cancel a document's OCR.
#[derive(Debug, serde::Serialize)]
pub struct OcrCancelOutcome {
    /// False when the document had no queued or running OCR job.
    pub cancelled: bool,
    /// True when a worker was already running the cancelled job; it is
    /// stopped and its result is discarded.
    pub was_running: bool,
    /// The document's `ocr_status` after the request: 'failed' (reason
    /// 'cancelled') for a document with no OCR text, 'completed' for a
    /// document whose earlier OCR text is kept, or, with nothing to cancel,
    /// whatever it already was.
    pub document_status: Option<String>,
    pub message: String,
}

/// What a cancel tells the caller, for each state it can leave behind.
fn cancel_message(
    was_running: bool,
    document: crate::ocr::queue::CancelledDocument,
) -> &'static str {
    use crate::ocr::queue::CancelledDocument::{Failed, KeptCompleted};
    match (was_running, document) {
        (false, Failed) => {
            "Queued OCR was cancelled; the document is now 'failed' (reason 'cancelled') and can be retried"
        }
        (true, Failed) => {
            "Running OCR was stopped and its result discarded; the document is now 'failed' (reason 'cancelled') and can be retried"
        }
        (false, KeptCompleted) => {
            "Queued re-OCR was cancelled; the document keeps its existing OCR text (status 'completed')"
        }
        (true, KeptCompleted) => {
            "Running re-OCR was stopped and its result discarded; the document keeps its existing OCR text (status 'completed')"
        }
    }
}

/// Cancels a document's queued or running OCR, stopping a running worker.
/// A document without OCR text is left 'failed' (reason 'cancelled') so it
/// can be retried; a document whose earlier OCR completed keeps its text and
/// stays 'completed'. The outcome reports which. A missing or foreign
/// document is `NotFound`.
pub async fn cancel_document_ocr(
    state: &AppState,
    user: &User,
    document_id: Uuid,
) -> Result<OcrCancelOutcome, DocumentError> {
    let document = state
        .db
        .get_owned_document_by_id(document_id, user.id, user.role)
        .await
        .map_err(|e| {
            error!("Database error getting document {}: {}", document_id, e);
            DocumentError::InternalServerError("Failed to load document")
        })?
        .ok_or(DocumentError::NotFound)?;

    let outcome = state
        .queue_service
        .cancel_document(document.id)
        .await
        .map_err(|e| {
            error!("Failed to cancel OCR for document {}: {}", document_id, e);
            DocumentError::InternalServerError("Failed to cancel OCR")
        })?;
    Ok(match outcome {
        crate::ocr::queue::CancelOutcome::Cancelled {
            was_running,
            document: left,
        } => OcrCancelOutcome {
            cancelled: true,
            was_running,
            document_status: Some(left.ocr_status().to_string()),
            message: cancel_message(was_running, left).to_string(),
        },
        crate::ocr::queue::CancelOutcome::NothingToCancel => OcrCancelOutcome {
            cancelled: false,
            was_running: false,
            document_status: document.ocr_status,
            message: "The document has no queued or running OCR to cancel".to_string(),
        },
    })
}
