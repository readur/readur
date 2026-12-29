use std::{fmt::Display, str::FromStr};

use chrono::{DateTime, Utc};
use serde::{de::Error as _, Deserialize, Deserializer, Serialize};
use ts_rs::TS;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::metadata_filter::{
    deserialize_metadata_conditions, validate_metadata_conditions, MetadataCondition,
};
use super::responses::EnhancedDocumentResponse;

/// Maximum length for comma-separated query parameters (DoS protection)
const MAX_COMMA_SEPARATED_LENGTH: usize = 2000;
/// Maximum number of items in a comma-separated list (DoS protection)
const MAX_COMMA_SEPARATED_ITEMS: usize = 50;

/// The most values and bytes a list filter takes. `mime_types` takes more: the library's type
/// groups expand to every matching type in the user's documents, and Office types have long names.
fn list_limits(parameter: &str) -> (usize, usize) {
    match parameter {
        "mime_types" => (200, 8000),
        _ => (MAX_COMMA_SEPARATED_ITEMS, MAX_COMMA_SEPARATED_LENGTH),
    }
}

/// Refuses a list filter with too many values, naming its parameter.
fn check_list_size(parameter: &str, size: usize) -> Result<(), String> {
    let (max_items, _) = list_limits(parameter);
    if size > max_items {
        return Err(format!("{parameter} accepts at most {max_items} values"));
    }
    Ok(())
}

/// Reads a comma-separated string, trimming the items and skipping empty ones; `None` if none are
/// left. A malformed item or a list over the limits is an error (HTTP 400) naming the parameter:
/// dropping or shortening the filter would show documents it was meant to exclude, or hide others.
fn comma_separated<'de, D, T>(parameter: &str, value: D) -> Result<Option<Vec<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr<Err: Display>,
{
    let Some(text) = named(parameter, Option::<String>::deserialize(value))? else {
        return Ok(None);
    };
    let (_, max_bytes) = list_limits(parameter);
    if text.len() > max_bytes {
        return Err(D::Error::custom(format_args!(
            "{parameter} is longer than {max_bytes} bytes"
        )));
    }
    let items: Vec<T> = text
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(|e| D::Error::custom(format_args!("{parameter}: {e}")))?;
    check_list_size(parameter, items.len()).map_err(D::Error::custom)?;
    Ok((!items.is_empty()).then_some(items))
}

/// Names the query parameter in a parse error; serde does not know it for a flattened field.
fn named<T, E: serde::de::Error>(parameter: &str, result: Result<T, E>) -> Result<T, E> {
    result.map_err(|e| E::custom(format_args!("{parameter}: {e}")))
}

// `deserialize_with` takes a path and no arguments, hence one function per name.
fn mime_types<'de, D: Deserializer<'de>>(value: D) -> Result<Option<Vec<String>>, D::Error> {
    comma_separated("mime_types", value)
}

fn label_ids<'de, D: Deserializer<'de>>(value: D) -> Result<Option<Vec<Uuid>>, D::Error> {
    comma_separated("label_ids", value)
}

fn tags<'de, D: Deserializer<'de>>(value: D) -> Result<Option<Vec<String>>, D::Error> {
    comma_separated("tags", value)
}

fn source_ids<'de, D: Deserializer<'de>>(value: D) -> Result<Option<Vec<Uuid>>, D::Error> {
    comma_separated("source_ids", value)
}

fn source_types<'de, D: Deserializer<'de>>(value: D) -> Result<Option<Vec<String>>, D::Error> {
    comma_separated("source_types", value)
}

fn created_from<'de, D: Deserializer<'de>>(value: D) -> Result<Option<DateTime<Utc>>, D::Error> {
    named("created_from", Option::deserialize(value))
}

fn created_to<'de, D: Deserializer<'de>>(value: D) -> Result<Option<DateTime<Utc>>, D::Error> {
    named("created_to", Option::deserialize(value))
}

fn shared_with_me<'de, D: Deserializer<'de>>(value: D) -> Result<Option<bool>, D::Error> {
    let Some(text) = named("shared_with_me", Option::<String>::deserialize(value))? else {
        return Ok(None);
    };
    match text.trim().to_ascii_lowercase().as_str() {
        "" => Ok(None),
        "true" | "1" => Ok(Some(true)),
        "false" | "0" => Ok(Some(false)),
        other => Err(D::Error::custom(format_args!(
            "shared_with_me must be true or false, got {other:?}"
        ))),
    }
}

/// Whitelisted columns that document lists and searches can be sorted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum DocumentSortField {
    CreatedAt,
    UpdatedAt,
    Filename,
    FileSize,
    OcrStatus,
    MimeType,
    OcrConfidence,
}

impl DocumentSortField {
    /// Every sortable field, in declaration order.
    pub const ALL: [DocumentSortField; 7] = [
        DocumentSortField::CreatedAt,
        DocumentSortField::UpdatedAt,
        DocumentSortField::Filename,
        DocumentSortField::FileSize,
        DocumentSortField::OcrStatus,
        DocumentSortField::MimeType,
        DocumentSortField::OcrConfidence,
    ];

    /// The `documents` column this field sorts by. Only these static strings
    /// ever reach the ORDER BY clause.
    pub fn sql_column(&self) -> &'static str {
        match self {
            DocumentSortField::CreatedAt => "created_at",
            DocumentSortField::UpdatedAt => "updated_at",
            DocumentSortField::Filename => "original_filename",
            DocumentSortField::FileSize => "file_size",
            DocumentSortField::OcrStatus => "ocr_status",
            DocumentSortField::MimeType => "mime_type",
            DocumentSortField::OcrConfidence => "ocr_confidence",
        }
    }
}

/// Sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum SortOrder {
    Asc,
    Desc,
}

impl SortOrder {
    pub fn sql(&self) -> &'static str {
        match self {
            SortOrder::Asc => "ASC",
            SortOrder::Desc => "DESC",
        }
    }
}

/// OCR statuses accepted by the `ocr_status` filter.
pub const FILTERABLE_OCR_STATUSES: [&str; 4] = ["pending", "processing", "completed", "failed"];

/// Filters shared by the document list and search endpoints.
///
/// The endpoints flatten this struct into their query parameters. A flattened field is only read
/// from a query string if it deserializes from a string, so numbers and booleans do not belong
/// here. All values are passed to SQL as bind parameters only.
#[derive(Debug, Clone, Default, Serialize, Deserialize, ToSchema, TS, IntoParams)]
#[into_params(parameter_in = Query)]
#[ts(export, optional_fields)]
pub struct DocumentFilters {
    /// Filter by OCR status: pending (also matches documents with no status), processing, completed, failed
    pub ocr_status: Option<String>,
    /// Filter by MIME types (comma-separated, matches any), e.g. "application/pdf,image/png"
    #[serde(default, deserialize_with = "mime_types")]
    #[ts(optional = nullable, type = "string")]
    pub mime_types: Option<Vec<String>>,
    /// Filter by label IDs (comma-separated UUIDs, matches any)
    #[serde(default, deserialize_with = "label_ids")]
    #[ts(optional = nullable, type = "string")]
    pub label_ids: Option<Vec<Uuid>>,
    /// Filter by label names (comma-separated, matches any)
    #[serde(default, deserialize_with = "tags")]
    #[ts(optional = nullable, type = "string")]
    pub tags: Option<Vec<String>>,
    /// Filter by source IDs (comma-separated UUIDs, matches any)
    #[serde(default, deserialize_with = "source_ids")]
    #[ts(optional = nullable, type = "string")]
    pub source_ids: Option<Vec<Uuid>>,
    /// Filter by source types (comma-separated); `direct_upload` also matches documents without a source
    #[serde(default, deserialize_with = "source_types")]
    #[ts(optional = nullable, type = "string")]
    pub source_types: Option<Vec<String>>,
    /// Filter by custom metadata: a JSON array of up to 10 `MetadataCondition`s that must all
    /// match, e.g. `[{"field_id":"...","op":"gte","value":1000}]`
    #[serde(default, deserialize_with = "deserialize_metadata_conditions")]
    #[ts(optional = nullable, type = "string")]
    #[param(value_type = Option<String>)]
    pub metadata: Option<Vec<MetadataCondition>>,
    /// Only documents created at or after this RFC 3339 timestamp
    #[serde(default, deserialize_with = "created_from")]
    pub created_from: Option<DateTime<Utc>>,
    /// Only documents created at or before this RFC 3339 timestamp
    #[serde(default, deserialize_with = "created_to")]
    pub created_to: Option<DateTime<Utc>>,
    /// Only documents owned by another account: for a regular user, the ones shared with it
    /// through a shared label
    #[serde(default, deserialize_with = "shared_with_me")]
    #[ts(optional = nullable)]
    pub shared_with_me: Option<bool>,
}

impl DocumentFilters {
    /// Validates filter values that have a closed set of allowed values.
    pub fn validate(&self) -> Result<(), String> {
        if let Some(status) = self.ocr_status.as_deref() {
            if !FILTERABLE_OCR_STATUSES.contains(&status) {
                return Err(format!(
                    "Invalid ocr_status filter; expected one of: {}",
                    FILTERABLE_OCR_STATUSES.join(", ")
                ));
            }
        }
        if let (Some(from), Some(to)) = (self.created_from, self.created_to) {
            if from > to {
                return Err("created_from must not be later than created_to".to_string());
            }
        }
        if let Some(conditions) = self.metadata.as_deref() {
            validate_metadata_conditions(conditions)?;
        }
        self.check_list_sizes()
    }

    /// Query strings are already checked when parsed; this holds callers that build filters
    /// directly (MCP).
    fn check_list_sizes(&self) -> Result<(), String> {
        fn count<T>(v: &Option<Vec<T>>) -> usize {
            v.as_ref().map_or(0, Vec::len)
        }
        let lists = [
            ("mime_types", count(&self.mime_types)),
            ("label_ids", count(&self.label_ids)),
            ("tags", count(&self.tags)),
            ("source_ids", count(&self.source_ids)),
            ("source_types", count(&self.source_types)),
        ];
        lists
            .into_iter()
            .try_for_each(|(parameter, size)| check_list_size(parameter, size))
    }

    /// True when at least one filter is set.
    pub fn is_active(&self) -> bool {
        fn non_empty<T>(v: &Option<Vec<T>>) -> bool {
            v.as_ref().is_some_and(|v| !v.is_empty())
        }
        self.ocr_status.is_some()
            || non_empty(&self.mime_types)
            || non_empty(&self.label_ids)
            || non_empty(&self.tags)
            || non_empty(&self.source_ids)
            || non_empty(&self.source_types)
            || non_empty(&self.metadata)
            || self.created_from.is_some()
            || self.created_to.is_some()
            || self.shared_with_me == Some(true)
    }
}

#[derive(Debug, Default, Serialize, Deserialize, ToSchema, TS, IntoParams)]
#[ts(export, optional_fields)]
pub struct SearchRequest {
    /// Search query text (searches both document content and OCR-extracted text)
    #[serde(default)]
    #[ts(optional = nullable)]
    pub query: String,
    /// Maximum number of results to return (default: 25)
    pub limit: Option<i64>,
    /// Number of results to skip for pagination (default: 0)
    pub offset: Option<i64>,
    /// Whether to include text snippets with search matches (default: true)
    pub include_snippets: Option<bool>,
    /// Approximate length of text snippets in bytes, 1 to 2000 (default: 200)
    pub snippet_length: Option<i32>,
    /// Search algorithm to use (default: simple)
    pub search_mode: Option<SearchMode>,
    /// Column to sort by. When omitted, enhanced search orders by relevance and
    /// basic search orders newest first.
    pub sort_by: Option<DocumentSortField>,
    /// Sort direction (default: desc)
    pub sort_order: Option<SortOrder>,
    #[serde(flatten)]
    #[param(ignore)]
    pub filters: DocumentFilters,
}

#[derive(Debug, Default, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
pub enum SearchMode {
    /// Simple text search with basic word matching
    #[default]
    #[serde(rename = "simple")]
    Simple,
    /// Exact phrase matching
    #[serde(rename = "phrase")]
    Phrase,
    /// Word-level fuzzy matching: finds documents containing a word (or run
    /// of words) spelled like the query, ranked by how close it is. The
    /// cutoff is the user's fuzzy search threshold; see `FuzzyThreshold`.
    #[serde(rename = "fuzzy")]
    Fuzzy,
    /// Boolean search: `AND` / `&` / adjacency, `OR` / `|`, `NOT` / `!` /
    /// leading `-` (keywords in any case), `( )` grouping, "quoted phrases",
    /// `word:*` / `word*` prefixes and `<->` / `<N>` followed-by. Parsed by
    /// `db::documents::boolean_to_tsquery`; malformed input never errors.
    #[serde(rename = "boolean")]
    Boolean,
}

/// The cutoff of fuzzy search: the minimum pg_trgm `word_similarity` between
/// the query and the closest stretch of a document's text. 1.0 only accepts
/// the query's exact spelling; lower values let more spelling differences
/// through. Comes from the user's `fuzzy_search_threshold` setting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuzzyThreshold(f32);

impl FuzzyThreshold {
    /// Used when the user has no setting (or an unusable one). Admits a
    /// one-letter slip in a medium-length word ("invoce" scores about 0.57
    /// against "invoice") while keeping unrelated text out (a long English
    /// document scores about 0.3 against an absent word by chance).
    pub const DEFAULT: f32 = 0.5;
    /// The lowest cutoff applied. Below this nearly every long document
    /// shares enough letter triples with any query to match, so smaller
    /// settings are raised to it.
    pub const MIN: f32 = 0.1;
    /// The highest cutoff: the query's exact spelling.
    pub const MAX: f32 = 1.0;

    /// The cutoff for a stored setting. A missing, non-finite or out-of-range
    /// value (the settings API only accepts 0.0..=1.0) falls back to
    /// `DEFAULT`; values below `MIN` are raised to it.
    pub fn from_setting(setting: Option<f32>) -> Self {
        match setting {
            Some(value) if value.is_finite() && (0.0..=Self::MAX).contains(&value) => {
                Self(value.max(Self::MIN))
            }
            _ => Self(Self::DEFAULT),
        }
    }

    pub fn value(self) -> f32 {
        self.0
    }

    /// The text `pg_trgm.word_similarity_threshold` is set to.
    pub fn setting(self) -> String {
        self.0.to_string()
    }

    /// The cutoff as Postgres holds it once `setting` is applied: a double
    /// parsed from that text (not the widened `f32`, which differs in the
    /// low digits, e.g. 0.57).
    pub fn cutoff(self) -> f64 {
        self.setting().parse().unwrap_or(f64::from(self.0))
    }
}

impl Default for FuzzyThreshold {
    fn default() -> Self {
        Self(Self::DEFAULT)
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct SearchResponse {
    pub documents: Vec<EnhancedDocumentResponse>,
    pub total: i64,
    pub query_time_ms: u64,
    pub suggestions: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct FacetItem {
    pub value: String,
    pub count: i64,
}

/// Values present on documents for one filterable metadata field (`select` or `boolean`).
#[derive(Debug, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct MetadataFieldFacet {
    pub field_id: Uuid,
    pub field_name: String,
    pub field_type: crate::models::metadata::MetadataFieldType,
    /// The label this field belongs to; null for a general field.
    #[serde(default)]
    pub label_id: Option<Uuid>,
    /// Name of that label, when the field belongs to one.
    #[serde(default)]
    pub label_name: Option<String>,
    pub values: Vec<FacetItem>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct SearchFacetsResponse {
    pub mime_types: Vec<FacetItem>,
    pub tags: Vec<FacetItem>,
    /// The caller's `select` and `boolean` metadata fields with the values in use.
    #[serde(default)]
    pub metadata_fields: Vec<MetadataFieldFacet>,
}

/// Number of search matches created in one UTC calendar month
/// (`GET /api/search/timeline`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct MonthCount {
    /// UTC calendar month, `YYYY-MM`
    #[schema(example = "2026-09")]
    pub month: String,
    pub count: i64,
}

#[cfg(test)]
mod sort_filter_tests {
    use super::*;
    use axum::extract::Query;
    use axum::http::Uri;

    fn parse(qs: &str) -> Result<SearchRequest, String> {
        let uri: Uri = format!("/api/search?{}", qs).parse().unwrap();
        Query::<SearchRequest>::try_from_uri(&uri)
            .map(|q| q.0)
            .map_err(|e| e.to_string())
    }

    #[test]
    fn parses_every_sort_field_and_order() {
        let names = [
            ("created_at", DocumentSortField::CreatedAt),
            ("updated_at", DocumentSortField::UpdatedAt),
            ("filename", DocumentSortField::Filename),
            ("file_size", DocumentSortField::FileSize),
            ("ocr_status", DocumentSortField::OcrStatus),
            ("mime_type", DocumentSortField::MimeType),
            ("ocr_confidence", DocumentSortField::OcrConfidence),
        ];
        assert_eq!(names.len(), DocumentSortField::ALL.len());
        for (name, field) in names {
            for (dir, order) in [("asc", SortOrder::Asc), ("desc", SortOrder::Desc)] {
                let req = parse(&format!("query=ab&sort_by={}&sort_order={}", name, dir)).unwrap();
                assert_eq!(req.sort_by, Some(field));
                assert_eq!(req.sort_order, Some(order));
            }
        }
    }

    #[test]
    fn rejects_unknown_sort_by() {
        assert!(parse("query=ab&sort_by=file_path").is_err());
        assert!(parse("query=ab&sort_by=created_at%3B%20DROP%20TABLE%20documents").is_err());
        assert!(parse("query=ab&sort_by=CREATED_AT").is_err());
    }

    #[test]
    fn rejects_unknown_sort_order() {
        assert!(parse("query=ab&sort_order=sideways").is_err());
        assert!(parse("query=ab&sort_order=ASC").is_err());
    }

    #[test]
    fn parses_uuid_lists() {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        let req = parse(&format!("label_ids={},%20{}&source_ids={}", a, b, b)).unwrap();
        assert_eq!(req.filters.label_ids, Some(vec![a, b]));
        assert_eq!(req.filters.source_ids, Some(vec![b]));
        assert!(req.filters.is_active());
    }

    #[test]
    fn rejects_invalid_uuid_in_lists() {
        let a = Uuid::new_v4();
        assert!(parse(&format!("label_ids={},not-a-uuid", a)).is_err());
        assert!(parse("source_ids=123").is_err());
    }

    #[test]
    fn oversized_lists_are_refused_by_name_and_never_cut() {
        let id = Uuid::new_v4().to_string();
        for (parameter, item) in [
            ("mime_types", "a/b"),
            ("label_ids", &id),
            ("tags", "tax"),
            ("source_ids", &id),
            ("source_types", "s3"),
        ] {
            let list = |items: usize| format!("{parameter}={}", vec![item; items].join(","));
            let (max_items, max_bytes) = list_limits(parameter);
            let filters = parse(&list(max_items)).unwrap().filters;
            assert!(filters.is_active(), "{parameter}");
            assert!(filters.validate().is_ok(), "{parameter}");

            let long = format!("{parameter}={}", "x".repeat(max_bytes + 1));
            for query in [list(max_items + 1), long] {
                let error = parse(&query).unwrap_err();
                assert!(error.contains(parameter), "{error}");
            }
        }
        assert_eq!(parse("tags=%20,,").unwrap().filters.tags, None);
    }

    #[test]
    fn parses_filters_and_dates() {
        let req = parse(
            "source_types=direct_upload,webdav&mime_types=application/pdf&ocr_status=completed\
             &created_from=2026-01-01T00:00:00Z&created_to=2026-02-01T00:00:00Z",
        )
        .unwrap();
        let filters = req.filters;
        assert_eq!(
            filters.source_types,
            Some(vec!["direct_upload".to_string(), "webdav".to_string()])
        );
        assert_eq!(
            filters.mime_types,
            Some(vec!["application/pdf".to_string()])
        );
        assert_eq!(
            filters.created_from.unwrap().to_rfc3339(),
            "2026-01-01T00:00:00+00:00"
        );
        assert!(filters.validate().is_ok());
    }

    #[test]
    fn parses_the_shared_with_me_flag() {
        let req = parse("query=ab&shared_with_me=true").unwrap();
        assert_eq!(req.filters.shared_with_me, Some(true));
        assert!(req.filters.is_active());
        assert_eq!(
            parse("query=ab&shared_with_me=0")
                .unwrap()
                .filters
                .shared_with_me,
            Some(false)
        );
        assert!(!parse("query=ab&shared_with_me=false")
            .unwrap()
            .filters
            .is_active());
        assert_eq!(
            parse("query=ab&shared_with_me=")
                .unwrap()
                .filters
                .shared_with_me,
            None
        );
        for bad in ["maybe", "yes", "2"] {
            let error = parse(&format!("query=ab&shared_with_me={bad}")).unwrap_err();
            assert!(error.contains("shared_with_me"), "{error}");
        }
    }

    #[test]
    fn a_malformed_filter_is_named_in_the_error() {
        for parameter in ["label_ids", "source_ids", "created_from", "created_to"] {
            let error = parse(&format!("{parameter}=nope")).unwrap_err();
            assert!(error.contains(parameter), "{error}");
        }
    }

    #[test]
    fn validate_rejects_unknown_ocr_status_and_inverted_range() {
        let bad_status = DocumentFilters {
            ocr_status: Some("done".to_string()),
            ..Default::default()
        };
        assert!(bad_status.validate().is_err());
        for status in FILTERABLE_OCR_STATUSES {
            let ok = DocumentFilters {
                ocr_status: Some(status.to_string()),
                ..Default::default()
            };
            assert!(ok.validate().is_ok());
        }
        let inverted = DocumentFilters {
            created_from: Some("2026-02-01T00:00:00Z".parse().unwrap()),
            created_to: Some("2026-01-01T00:00:00Z".parse().unwrap()),
            ..Default::default()
        };
        assert!(inverted.validate().is_err());
    }

    #[test]
    fn validate_caps_every_filter_list() {
        let strings = |n: usize| Some((0..n).map(|i| format!("v{i}")).collect::<Vec<_>>());
        let ids = |n: usize| Some((0..n).map(|_| Uuid::new_v4()).collect::<Vec<_>>());
        let with = |parameter: &str, n: usize| {
            let mut filters = DocumentFilters::default();
            match parameter {
                "mime_types" => filters.mime_types = strings(n),
                "tags" => filters.tags = strings(n),
                "source_types" => filters.source_types = strings(n),
                "label_ids" => filters.label_ids = ids(n),
                "source_ids" => filters.source_ids = ids(n),
                _ => unreachable!(),
            }
            filters
        };
        for (parameter, max) in [
            ("mime_types", 200),
            ("tags", 50),
            ("source_types", 50),
            ("label_ids", 50),
            ("source_ids", 50),
        ] {
            assert!(with(parameter, max).validate().is_ok(), "{parameter}");
            assert!(with(parameter, max + 1).validate().is_err(), "{parameter}");
        }
    }

    #[test]
    fn empty_request_has_no_filters() {
        let req = parse("query=hello").unwrap();
        assert!(!req.filters.is_active());
        assert_eq!(req.sort_by, None);
    }

    #[test]
    fn metadata_conditions_are_filters_of_their_own() {
        let field = Uuid::new_v4();
        let list = format!(r#"[{{"field_id":"{field}","op":"gte","value":1000}}]"#);
        let query: String = url::form_urlencoded::byte_serialize(list.as_bytes()).collect();
        let filters = parse(&format!("metadata={query}&limit=5")).unwrap().filters;
        let conditions = filters.metadata.as_deref().unwrap();
        assert_eq!(conditions.len(), 1);
        assert_eq!(conditions[0].field_id, field);
        assert!(filters.is_active());
        assert!(filters.validate().is_ok());

        let none = parse("metadata=%5B%5D").unwrap().filters;
        assert!(!none.is_active());
        for malformed in [
            "metadata=",
            "metadata=nope",
            "metadata=null",
            "metadata=%7B%7D",
        ] {
            assert!(parse(malformed).is_err(), "{malformed}");
        }
    }

    #[test]
    fn numbers_outside_the_filters_still_parse() {
        let req = parse("limit=5&offset=10&include_snippets=false&tags=a,b").unwrap();
        assert_eq!((req.limit, req.offset), (Some(5), Some(10)));
        assert_eq!(req.include_snippets, Some(false));
        assert_eq!(req.filters.tags.unwrap(), ["a", "b"]);
        assert!(parse("limit=five").is_err());
    }
}

#[cfg(test)]
mod fuzzy_threshold_tests {
    use super::FuzzyThreshold;

    #[test]
    fn missing_or_unusable_settings_fall_back_to_the_default() {
        for setting in [
            None,
            Some(f32::NAN),
            Some(f32::INFINITY),
            Some(-0.1),
            Some(1.01),
        ] {
            assert_eq!(
                FuzzyThreshold::from_setting(setting).value(),
                FuzzyThreshold::DEFAULT,
                "{setting:?}"
            );
        }
        assert_eq!(FuzzyThreshold::default().value(), FuzzyThreshold::DEFAULT);
    }

    #[test]
    fn valid_settings_are_kept_and_tiny_ones_raised_to_the_floor() {
        assert_eq!(FuzzyThreshold::from_setting(Some(0.7)).value(), 0.7);
        assert_eq!(FuzzyThreshold::from_setting(Some(1.0)).value(), 1.0);
        assert_eq!(
            FuzzyThreshold::from_setting(Some(FuzzyThreshold::MIN)).value(),
            FuzzyThreshold::MIN
        );
        for tiny in [0.0, 0.05] {
            assert_eq!(
                FuzzyThreshold::from_setting(Some(tiny)).value(),
                FuzzyThreshold::MIN,
                "{tiny}"
            );
        }
    }
}
