//! Types for user groups: named sets of accounts an administrator manages, used to grant access
//! to shared labels (categories).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::group::GroupError;
use crate::utils::bounds::{check_required, check_text};

/// Longest group name, in characters.
pub const MAX_GROUP_NAME_CHARS: usize = 255;
/// Longest group description, in characters.
pub const MAX_GROUP_DESCRIPTION_CHARS: usize = 1000;

/// A group, with how many accounts it has (zero for queries that do not count them).
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema, TS)]
#[ts(export)]
pub struct Group {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    /// The administrator who created it; `None` once that account is gone.
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[sqlx(default)]
    #[serde(default)]
    pub member_count: i64,
}

/// One account in a group, as the member list reports it.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema, TS)]
#[ts(export)]
pub struct GroupMember {
    pub group_id: Uuid,
    pub user_id: Uuid,
    pub username: String,
    pub email: String,
    pub is_active: bool,
    pub added_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export, optional_fields)]
pub struct CreateGroup {
    pub name: String,
    pub description: Option<String>,
}

/// Fields to change; what is left out stays as it is. An empty description clears it.
#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export, optional_fields)]
pub struct UpdateGroup {
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct AddGroupMember {
    pub user_id: Uuid,
}

/// Group names are not blank, at most [`MAX_GROUP_NAME_CHARS`] characters long and free of
/// control characters.
pub fn validate_group_name(name: &str) -> Result<(), GroupError> {
    check_required("Name", name, MAX_GROUP_NAME_CHARS).map_err(|reason| {
        GroupError::invalid_name(name.chars().take(32).collect::<String>(), reason)
    })?;
    if !check_text(name, MAX_GROUP_NAME_CHARS) {
        return Err(GroupError::invalid_name(
            name.chars().take(32).collect::<String>(),
            "Name cannot contain control characters".to_string(),
        ));
    }
    Ok(())
}

/// Descriptions are free text up to [`MAX_GROUP_DESCRIPTION_CHARS`] characters.
pub fn validate_group_description(description: &str) -> Result<(), GroupError> {
    if !check_text(description, MAX_GROUP_DESCRIPTION_CHARS) {
        return Err(GroupError::description_too_long(
            description.chars().count(),
            MAX_GROUP_DESCRIPTION_CHARS,
        ));
    }
    Ok(())
}

impl CreateGroup {
    pub fn validate(&self) -> Result<(), GroupError> {
        validate_group_name(&self.name)?;
        if let Some(description) = self.description.as_deref() {
            validate_group_description(description)?;
        }
        Ok(())
    }
}

impl UpdateGroup {
    pub fn validate(&self) -> Result<(), GroupError> {
        if let Some(name) = self.name.as_deref() {
            validate_group_name(name)?;
        }
        if let Some(description) = self.description.as_deref() {
            validate_group_description(description)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create(name: &str, description: Option<&str>) -> CreateGroup {
        CreateGroup {
            name: name.to_string(),
            description: description.map(str::to_string),
        }
    }

    #[test]
    fn names_must_be_present_and_bounded() {
        assert!(create("Finance", None).validate().is_ok());
        assert!(create("  ", None).validate().is_err());
        assert!(create(&"g".repeat(MAX_GROUP_NAME_CHARS), None)
            .validate()
            .is_ok());
        assert!(create(&"g".repeat(MAX_GROUP_NAME_CHARS + 1), None)
            .validate()
            .is_err());
    }

    #[test]
    fn names_reject_control_characters_but_allow_spaces() {
        assert!(create("Cost\u{0007} centre", None).validate().is_err());
        assert!(create("Cost centre", None).validate().is_ok());
    }

    #[test]
    fn descriptions_are_bounded() {
        assert!(create("g", Some(&"d".repeat(MAX_GROUP_DESCRIPTION_CHARS)))
            .validate()
            .is_ok());
        assert!(
            create("g", Some(&"d".repeat(MAX_GROUP_DESCRIPTION_CHARS + 1)))
                .validate()
                .is_err()
        );
    }

    #[test]
    fn update_only_checks_the_fields_it_carries() {
        let update = UpdateGroup {
            name: None,
            description: Some("d".to_string()),
        };
        assert!(update.validate().is_ok());
        let update = UpdateGroup {
            name: Some(" ".to_string()),
            description: None,
        };
        assert!(update.validate().is_err());
    }
}
