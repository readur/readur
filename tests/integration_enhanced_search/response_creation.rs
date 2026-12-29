use chrono::Utc;
use readur::models::{EnhancedDocumentResponse, HighlightRange, SearchSnippet};
use uuid::Uuid;

#[test]
fn test_enhanced_document_response_creation() {
    let doc_id = Uuid::new_v4();
    let now = Utc::now();

    let snippets = vec![SearchSnippet {
        text: "This is a test snippet".to_string(),
        start_offset: 0,
        end_offset: 22,
        highlight_ranges: vec![HighlightRange { start: 10, end: 14 }],
    }];

    let response = EnhancedDocumentResponse {
        id: doc_id,
        user_id: Uuid::new_v4(),
        username: Some("alice".to_string()),
        filename: "test.pdf".to_string(),
        original_filename: "test.pdf".to_string(),
        file_size: 1024,
        mime_type: "application/pdf".to_string(),
        tags: vec!["test".to_string()],
        created_at: now,
        updated_at: now,
        labels: vec![],
        source_id: None,
        source_type: None,
        ocr_progress_current: None,
        ocr_progress_total: None,
        has_ocr_text: true,
        ocr_confidence: Some(85.5),
        ocr_word_count: Some(50),
        ocr_processing_time_ms: Some(1500),
        ocr_status: Some("completed".to_string()),
        search_rank: Some(0.75),
        snippets,
    };

    assert_eq!(response.id, doc_id);
    assert_eq!(response.filename, "test.pdf");
    assert_eq!(response.search_rank, Some(0.75));
    assert!(response.has_ocr_text);
    assert_eq!(response.snippets.len(), 1);
    assert_eq!(response.snippets[0].text, "This is a test snippet");
}
