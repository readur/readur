//! Types for the grants that give a group a role on a shared label (category).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::errors::label::LabelError;

/// What a group may do with a shared label and the documents that carry it.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, ToSchema, TS)]
#[ts(export)]
pub enum LabelGrantRole {
    /// Sees the label and the documents that carry it.
    #[serde(rename = "viewer")]
    Viewer,
    /// Also associates own documents with the label, which shares them with the other members.
    #[serde(rename = "contributor")]
    Contributor,
}

impl LabelGrantRole {
    /// The stored value.
    pub fn as_str(&self) -> &'static str {
        match self {
            LabelGrantRole::Viewer => "viewer",
            LabelGrantRole::Contributor => "contributor",
        }
    }

    /// How strong the role is; a member of several groups holds the strongest one.
    pub fn rank(&self) -> u8 {
        match self {
            LabelGrantRole::Viewer => 1,
            LabelGrantRole::Contributor => 2,
        }
    }

    /// The strongest of two roles, if any.
    pub fn strongest(self, other: Self) -> Self {
        if other.rank() > self.rank() {
            other
        } else {
            self
        }
    }
}

impl std::fmt::Display for LabelGrantRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl TryFrom<String> for LabelGrantRole {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "viewer" => Ok(LabelGrantRole::Viewer),
            "contributor" => Ok(LabelGrantRole::Contributor),
            _ => Err(format!("Invalid label grant role: {}", value)),
        }
    }
}

/// One grant: `group_id` holds `role` on the shared label `label_id`.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, ToSchema, TS)]
#[ts(export)]
pub struct LabelGrant {
    pub label_id: Uuid,
    pub group_id: Uuid,
    #[sqlx(try_from = "String")]
    pub role: LabelGrantRole,
    pub created_at: DateTime<Utc>,
}

/// A grant as a request states it.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct LabelGrantInput {
    pub group_id: Uuid,
    pub role: LabelGrantRole,
}

/// The grants a shared label must end up with; they replace the current ones.
#[derive(Debug, Deserialize, ToSchema, TS)]
#[ts(export)]
pub struct ReplaceLabelGrants {
    pub grants: Vec<LabelGrantInput>,
}

impl ReplaceLabelGrants {
    /// Rejects a list that names the same group twice, or no role for a group.
    pub fn validate(&self) -> Result<(), LabelError> {
        let mut seen = std::collections::HashSet::new();
        for grant in &self.grants {
            if !seen.insert(grant.group_id) {
                return Err(LabelError::grant_invalid_role(format!(
                    "Group {} is listed more than once",
                    grant.group_id
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_round_trip_through_their_stored_value() {
        for role in [LabelGrantRole::Viewer, LabelGrantRole::Contributor] {
            assert_eq!(LabelGrantRole::try_from(role.to_string()).unwrap(), role);
        }
        assert!(LabelGrantRole::try_from("manager".to_string()).is_err());
    }

    #[test]
    fn contributor_is_the_strongest_role() {
        assert_eq!(
            LabelGrantRole::Viewer.strongest(LabelGrantRole::Contributor),
            LabelGrantRole::Contributor
        );
        assert_eq!(
            LabelGrantRole::Contributor.strongest(LabelGrantRole::Viewer),
            LabelGrantRole::Contributor
        );
        assert_eq!(
            LabelGrantRole::Viewer.strongest(LabelGrantRole::Viewer),
            LabelGrantRole::Viewer
        );
    }

    #[test]
    fn a_grant_list_must_name_each_group_once() {
        let group = Uuid::new_v4();
        let once = ReplaceLabelGrants {
            grants: vec![LabelGrantInput {
                group_id: group,
                role: LabelGrantRole::Viewer,
            }],
        };
        assert!(once.validate().is_ok());

        let twice = ReplaceLabelGrants {
            grants: vec![
                LabelGrantInput {
                    group_id: group,
                    role: LabelGrantRole::Viewer,
                },
                LabelGrantInput {
                    group_id: group,
                    role: LabelGrantRole::Contributor,
                },
            ],
        };
        assert!(twice.validate().is_err());

        assert!(ReplaceLabelGrants { grants: vec![] }.validate().is_ok());
    }
}
