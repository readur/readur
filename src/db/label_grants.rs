use std::collections::HashMap;

use anyhow::Result;
use sqlx::Row;
use uuid::Uuid;

use super::sanitize::ToDb;
use super::Database;
use crate::models::label_grant::{LabelGrant, LabelGrantInput, LabelGrantRole};
use crate::models::UserRole;

/// Outcome of replacing a shared label's grants.
#[derive(Debug, Clone)]
pub enum ReplaceGrantsOutcome {
    /// The label now grants exactly these roles.
    Replaced(Vec<LabelGrant>),
    /// No shared label has that id.
    LabelNotFound,
    /// Some listed group does not exist; nothing was changed.
    GroupNotFound,
}

impl Database {
    /// The grants of a shared label, by group name.
    pub async fn list_label_grants(&self, label_id: Uuid) -> Result<Vec<LabelGrant>> {
        let grants = sqlx::query_as::<_, LabelGrant>(
            r#"
            SELECT g.label_id, g.group_id, g.role, g.created_at
            FROM label_grants g
            JOIN groups grp ON grp.id = g.group_id
            WHERE g.label_id = $1
            ORDER BY grp.name
            "#,
        )
        .bind(label_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(grants)
    }

    /// Replaces the grants of a shared label with `grants`, all or nothing.
    ///
    /// One transaction locks the label row (`FOR UPDATE`, so concurrent replacements run one
    /// after the other) and the listed groups (`FOR KEY SHARE`, so none can be deleted before the
    /// commit). Call [`ReplaceLabelGrants::validate`](crate::models::label_grant::ReplaceLabelGrants::validate)
    /// first: a group listed twice is not accepted here either.
    pub async fn replace_label_grants(
        &self,
        label_id: Uuid,
        grants: &[LabelGrantInput],
    ) -> Result<ReplaceGrantsOutcome> {
        let mut tx = self.pool.begin().await?;

        let is_shared = sqlx::query_scalar::<_, i32>(
            "SELECT 1 FROM labels WHERE id = $1 AND kind = 'shared' FOR UPDATE",
        )
        .bind(label_id)
        .fetch_optional(&mut *tx)
        .await?
        .is_some();
        if !is_shared {
            return Ok(ReplaceGrantsOutcome::LabelNotFound);
        }

        let group_ids: Vec<Uuid> = grants.iter().map(|grant| grant.group_id).collect();
        let existing_groups = sqlx::query_scalar::<_, Uuid>(
            "SELECT id FROM groups WHERE id = ANY($1) ORDER BY id FOR KEY SHARE",
        )
        .bind(&group_ids)
        .fetch_all(&mut *tx)
        .await?;
        if existing_groups.len() != group_ids.len() {
            return Ok(ReplaceGrantsOutcome::GroupNotFound);
        }

        sqlx::query("DELETE FROM label_grants WHERE label_id = $1")
            .bind(label_id)
            .execute(&mut *tx)
            .await?;
        for grant in grants {
            sqlx::query("INSERT INTO label_grants (label_id, group_id, role) VALUES ($1, $2, $3)")
                .bind(label_id)
                .bind(grant.group_id)
                .bind(grant.role.to_string().for_db())
                .execute(&mut *tx)
                .await?;
        }

        let stored = sqlx::query_as::<_, LabelGrant>(
            "SELECT label_id, group_id, role, created_at FROM label_grants WHERE label_id = $1 ORDER BY group_id",
        )
        .bind(label_id)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;

        Ok(ReplaceGrantsOutcome::Replaced(stored))
    }

    /// The strongest role `user_id` holds on a shared label through its groups; `None` when it
    /// holds none. Administrators hold every role.
    pub async fn effective_label_role(
        &self,
        label_id: Uuid,
        user_id: Uuid,
        role: UserRole,
    ) -> Result<Option<LabelGrantRole>> {
        if role == UserRole::Admin {
            return Ok(Some(LabelGrantRole::Contributor));
        }
        let row = sqlx::query(
            r#"
            SELECT
                EXISTS (
                    SELECT 1 FROM label_grants g
                    JOIN group_members m ON m.group_id = g.group_id
                    WHERE g.label_id = $1 AND m.user_id = $2 AND g.role = 'contributor'
                ) AS contributor,
                EXISTS (
                    SELECT 1 FROM label_grants g
                    JOIN group_members m ON m.group_id = g.group_id
                    WHERE g.label_id = $1 AND m.user_id = $2 AND g.role = 'viewer'
                ) AS viewer
            "#,
        )
        .bind(label_id)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(role_from_flags(row.get("contributor"), row.get("viewer")))
    }

    /// [`Database::effective_label_role`] for many labels at once; labels the user holds no role
    /// on are absent. Administrators hold every role on every shared label.
    pub async fn effective_label_roles(
        &self,
        label_ids: &[Uuid],
        user_id: Uuid,
        role: UserRole,
    ) -> Result<HashMap<Uuid, LabelGrantRole>> {
        if label_ids.is_empty() {
            return Ok(HashMap::new());
        }
        if role == UserRole::Admin {
            return Ok(label_ids
                .iter()
                .map(|id| (*id, LabelGrantRole::Contributor))
                .collect());
        }
        let rows = sqlx::query(
            r#"
            SELECT g.label_id,
                   bool_or(g.role = 'contributor') AS contributor,
                   bool_or(g.role = 'viewer') AS viewer
            FROM label_grants g
            JOIN group_members m ON m.group_id = g.group_id
            JOIN labels l ON l.id = g.label_id AND l.kind = 'shared'
            WHERE g.label_id = ANY($1) AND m.user_id = $2
            GROUP BY g.label_id
            "#,
        )
        .bind(label_ids)
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .iter()
            .filter_map(|row| {
                role_from_flags(row.get("contributor"), row.get("viewer"))
                    .map(|role| (row.get("label_id"), role))
            })
            .collect())
    }

    /// Which of `label_ids` the user may put on its own documents: the labels it owns, and the
    /// shared labels it is a contributor of. Administrators may use every shared label.
    pub async fn assignable_label_ids(
        &self,
        label_ids: &[Uuid],
        user_id: Uuid,
        role: UserRole,
    ) -> Result<Vec<Uuid>> {
        if label_ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids = sqlx::query_scalar::<_, Uuid>(
            r#"
            SELECT l.id FROM labels l
            WHERE l.id = ANY($1)
              AND (
                l.user_id = $2
                OR (l.kind = 'shared' AND (
                    $3
                    OR EXISTS (
                        SELECT 1 FROM label_grants g
                        JOIN group_members m ON m.group_id = g.group_id
                        WHERE g.label_id = l.id AND m.user_id = $2 AND g.role = 'contributor'
                    )
                ))
              )
            "#,
        )
        .bind(label_ids)
        .bind(user_id)
        .bind(role == UserRole::Admin)
        .fetch_all(&self.pool)
        .await?;
        Ok(ids)
    }
}

/// The strongest role the flags of one row say the user holds.
fn role_from_flags(contributor: bool, viewer: bool) -> Option<LabelGrantRole> {
    if contributor {
        Some(LabelGrantRole::Contributor)
    } else if viewer {
        Some(LabelGrantRole::Viewer)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contributor_wins_over_viewer() {
        assert_eq!(
            role_from_flags(true, true),
            Some(LabelGrantRole::Contributor)
        );
        assert_eq!(
            role_from_flags(true, false),
            Some(LabelGrantRole::Contributor)
        );
        assert_eq!(role_from_flags(false, true), Some(LabelGrantRole::Viewer));
        assert_eq!(role_from_flags(false, false), None);
    }
}
