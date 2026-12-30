//! Label types shared by the REST label routes, the MCP label tools and the label queries in
//! `db::labels`, plus the input validation every label write goes through.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::errors::label::LabelError;
use crate::utils::bounds::check_required;

/// Whether a label belongs to one user or is a category shared through group grants.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ToSchema, TS)]
#[ts(export)]
pub enum LabelKind {
    #[serde(rename = "personal")]
    Personal,
    #[serde(rename = "shared")]
    Shared,
}

impl LabelKind {
    /// The stored value.
    pub fn as_str(&self) -> &'static str {
        match self {
            LabelKind::Personal => "personal",
            LabelKind::Shared => "shared",
        }
    }
}

impl std::fmt::Display for LabelKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl TryFrom<String> for LabelKind {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "personal" => Ok(LabelKind::Personal),
            "shared" => Ok(LabelKind::Shared),
            _ => Err(format!("Invalid label kind: {}", value)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema, TS)]
#[ts(export)]
pub struct Label {
    pub id: Uuid,
    /// The owner of a personal label; `None` for a shared label, which has none.
    pub user_id: Option<Uuid>,
    pub name: String,
    pub description: Option<String>,
    pub color: String,
    pub background_color: Option<String>,
    pub icon: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[sqlx(try_from = "String")]
    pub kind: LabelKind,
    #[serde(default)]
    pub document_count: i64,
    #[serde(default)]
    pub source_count: i64,
}

/// A label as the API reports it, with the strongest role the caller holds on it.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct LabelWithRole {
    pub id: Uuid,
    /// The owner of a personal label; `None` for a shared label, which has none.
    pub user_id: Option<Uuid>,
    pub name: String,
    pub description: Option<String>,
    pub color: String,
    pub background_color: Option<String>,
    pub icon: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub kind: LabelKind,
    #[serde(default)]
    pub document_count: i64,
    #[serde(default)]
    pub source_count: i64,
    /// The strongest role the caller holds on a shared label; `None` for a personal label, and
    /// for a shared label the caller holds no grant on.
    pub my_role: Option<crate::models::label_grant::LabelGrantRole>,
}

impl LabelWithRole {
    /// `label` as the caller sees it, holding `my_role` on it.
    pub fn new(label: Label, my_role: Option<crate::models::label_grant::LabelGrantRole>) -> Self {
        Self {
            id: label.id,
            user_id: label.user_id,
            name: label.name,
            description: label.description,
            color: label.color,
            background_color: label.background_color,
            icon: label.icon,
            created_at: label.created_at,
            updated_at: label.updated_at,
            kind: label.kind,
            document_count: label.document_count,
            source_count: label.source_count,
            my_role,
        }
    }
}

#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export, optional_fields)]
pub struct CreateLabel {
    pub name: String,
    pub description: Option<String>,
    #[serde(default = "default_color")]
    #[ts(optional = nullable)]
    pub color: String,
    pub background_color: Option<String>,
    pub icon: Option<String>,
}

/// Colour a label gets when the caller does not pick one.
pub const DEFAULT_LABEL_COLOR: &str = "#0969da";

fn default_color() -> String {
    DEFAULT_LABEL_COLOR.to_string()
}

#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export, optional_fields)]
pub struct UpdateLabel {
    pub name: Option<String>,
    pub description: Option<String>,
    pub color: Option<String>,
    pub background_color: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export, optional_fields)]
pub struct LabelAssignment {
    pub label_ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema, TS, IntoParams)]
#[ts(export, optional_fields)]
pub struct LabelQuery {
    #[serde(default)]
    #[ts(optional = nullable)]
    pub include_counts: bool,
}

#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export, optional_fields)]
pub struct BulkUpdateRequest {
    pub document_ids: Vec<Uuid>,
    pub label_ids: Vec<Uuid>,
    #[serde(default = "default_bulk_mode")]
    #[ts(optional = nullable)]
    pub mode: String, // "replace", "add", or "remove"
}

fn default_bulk_mode() -> String {
    "replace".to_string()
}

/// Longest label name, in characters.
pub const MAX_LABEL_NAME_CHARS: usize = 255;
/// Longest label description, in characters.
pub const MAX_LABEL_DESCRIPTION_CHARS: usize = 1000;
/// Most labels one user can own.
pub const MAX_LABELS_PER_USER: i64 = 1000;

/// Icon keys a label may carry. Mirrors the `key`s in `LABEL_ICONS`
/// (`frontend/src/features/labels/labelData.ts`) plus `user`, which older labels stored for the
/// person icon; keep the two in step.
pub const LABEL_ICON_KEYS: [&str; 17] = [
    "star",
    "archive",
    "person",
    "work",
    "briefcase",
    "receipt",
    "scale",
    "medical",
    "dollar",
    "document",
    "label",
    "bug",
    "build",
    "folder",
    "assignment",
    "schedule",
    "user",
];

/// Rejects names that are blank, too long, or contain commas (commas break the comma-separated
/// label filters in search).
pub fn validate_label_name(name: &str) -> Result<(), LabelError> {
    check_required("Name", name, MAX_LABEL_NAME_CHARS).map_err(|reason| {
        LabelError::invalid_name(name.chars().take(32).collect::<String>(), reason)
    })?;
    // URL-encoded values (%2c) are decoded by serde before reaching here
    if name.contains(',') {
        return Err(LabelError::invalid_name(
            name.to_string(),
            "Name cannot contain commas".to_string(),
        ));
    }
    Ok(())
}

/// Colours are `#rrggbb`.
pub fn validate_label_color(color: &str) -> Result<(), LabelError> {
    let digits = color.strip_prefix('#').unwrap_or("");
    if digits.len() != 6 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(LabelError::invalid_color(color));
    }
    Ok(())
}

/// Icons are one of [`LABEL_ICON_KEYS`].
pub fn validate_label_icon(icon: &str) -> Result<(), LabelError> {
    if !LABEL_ICON_KEYS.contains(&icon) {
        return Err(LabelError::invalid_icon(
            icon.chars().take(32).collect::<String>(),
            LABEL_ICON_KEYS.join(", "),
        ));
    }
    Ok(())
}

/// Descriptions are free text up to [`MAX_LABEL_DESCRIPTION_CHARS`] characters.
pub fn validate_label_description(description: &str) -> Result<(), LabelError> {
    let length = description.chars().count();
    if length > MAX_LABEL_DESCRIPTION_CHARS {
        return Err(LabelError::description_too_long(
            length,
            MAX_LABEL_DESCRIPTION_CHARS,
        ));
    }
    Ok(())
}

/// Checks the fields a request carries. Fields it leaves out are not checked, so a label whose
/// stored value predates a rule can still be edited.
fn validate_fields(
    name: Option<&str>,
    description: Option<&str>,
    color: Option<&str>,
    background_color: Option<&str>,
    icon: Option<&str>,
) -> Result<(), LabelError> {
    name.map(validate_label_name).transpose()?;
    description.map(validate_label_description).transpose()?;
    color.map(validate_label_color).transpose()?;
    background_color.map(validate_label_color).transpose()?;
    icon.map(validate_label_icon).transpose()?;
    Ok(())
}

impl CreateLabel {
    pub fn validate(&self) -> Result<(), LabelError> {
        validate_fields(
            Some(&self.name),
            self.description.as_deref(),
            Some(&self.color),
            self.background_color.as_deref(),
            self.icon.as_deref(),
        )
    }
}

impl UpdateLabel {
    pub fn validate(&self) -> Result<(), LabelError> {
        validate_fields(
            self.name.as_deref(),
            self.description.as_deref(),
            self.color.as_deref(),
            self.background_color.as_deref(),
            self.icon.as_deref(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create(name: &str, color: &str) -> CreateLabel {
        CreateLabel {
            name: name.to_string(),
            description: None,
            color: color.to_string(),
            background_color: None,
            icon: None,
        }
    }

    #[test]
    fn create_label_rejects_blank_and_comma_names() {
        assert!(create("Invoices", "#0969da").validate().is_ok());
        assert!(create("  ", "#0969da").validate().is_err());
        assert!(create("a,b", "#0969da").validate().is_err());
    }

    #[test]
    fn colors_must_be_hex_triplets() {
        assert!(create("Invoices", "0969da").validate().is_err());
        assert!(create("Invoices", "#0969d").validate().is_err());
        let update = UpdateLabel {
            name: None,
            description: None,
            color: None,
            background_color: Some("blue".to_string()),
            icon: None,
        };
        assert!(update.validate().is_err());
    }

    fn update_with(icon: Option<&str>, description: Option<&str>) -> UpdateLabel {
        UpdateLabel {
            name: None,
            description: description.map(str::to_string),
            color: None,
            background_color: None,
            icon: icon.map(str::to_string),
        }
    }

    #[test]
    fn colors_must_be_real_hex() {
        for bad in ["#zzzzzz", "#;}</x>", "#12345", "#1234567", "#12345é", ""] {
            assert!(create("n", bad).validate().is_err(), "{bad}");
        }
        assert!(create("n", "#A1b2C3").validate().is_ok());
        assert!(create("n", "#abc").validate().is_err());
    }

    #[test]
    fn icons_must_be_known_keys() {
        for bad in ["constructor", "__proto__", "toString", "", &"x".repeat(101)] {
            assert!(validate_label_icon(bad).is_err(), "{bad}");
        }
        assert!(validate_label_icon("user").is_ok());
        assert!(validate_label_icon("star").is_ok());
        let mut label = create("n", "#0969da");
        label.icon = Some("constructor".to_string());
        assert!(label.validate().is_err());
        assert!(update_with(Some("__proto__"), None).validate().is_err());
        assert!(update_with(None, None).validate().is_ok());
    }

    #[test]
    fn name_and_description_lengths_are_capped_in_characters() {
        assert!(create(&"é".repeat(255), "#0969da").validate().is_ok());
        assert!(create(&"é".repeat(256), "#0969da").validate().is_err());
        let mut label = create("n", "#0969da");
        label.description = Some("é".repeat(1000));
        assert!(label.validate().is_ok());
        label.description = Some("é".repeat(1001));
        assert!(label.validate().is_err());
        assert!(update_with(None, Some(&"d".repeat(1001)))
            .validate()
            .is_err());
    }

    #[test]
    fn icon_keys_match_the_frontend_icon_list() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/frontend/src/features/labels/labelData.ts"
        );
        let source = std::fs::read_to_string(path).expect("labelData.ts is readable");
        let start = source
            .find("export const LABEL_ICONS")
            .expect("LABEL_ICONS");
        let list = &source[start..];
        let list = &list[..list.find("\n];").expect("end of LABEL_ICONS")];

        let mut frontend: Vec<&str> = list
            .split("key: '")
            .skip(1)
            .filter_map(|rest| rest.split('\'').next())
            .collect();
        frontend.sort_unstable();
        let mut server: Vec<&str> = LABEL_ICON_KEYS
            .iter()
            .copied()
            .filter(|k| *k != "user")
            .collect();
        server.sort_unstable();
        assert_eq!(server, frontend, "LABEL_ICON_KEYS and LABEL_ICONS disagree");
    }

    #[test]
    fn label_kinds_round_trip_through_their_stored_value() {
        for kind in [LabelKind::Personal, LabelKind::Shared] {
            assert_eq!(LabelKind::try_from(kind.to_string()).unwrap(), kind);
        }
        assert!(LabelKind::try_from("system".to_string()).is_err());
    }
}
