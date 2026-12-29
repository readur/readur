use std::collections::HashMap;

use anyhow::Result;
use sqlx::Row;
use uuid::Uuid;

use super::sanitize::ToDb;
use super::Database;
use crate::models::label::{CreateLabel, Label, UpdateLabel};
use crate::models::label_grant::{LabelGrant, LabelGrantInput, LabelGrantRole};
use crate::models::UserRole;

/// The unique index that keeps shared label names unique
/// (`migrations/20261228000001_shared_labels_and_groups.sql`).
pub const LABEL_SHARED_NAME_UNIQUE_INDEX: &str = "idx_labels_shared_name_unique";

/// Columns a shared-label query returns, in the order [`Label`] reads them.
const SHARED_LABEL_COLUMNS: &str =
    "id, user_id, name, description, color, background_color, icon, \
     created_at, updated_at, kind, 0::bigint as document_count, 0::bigint as source_count";

/// Outcome of replacing a shared label's grants.
#[derive(Debug, Clone)]
pub enum ReplaceGrantsOutcome {
    /// The label now grants exactly these roles.
    Replaced(Vec<LabelGrant>),
    /// No shared label has that id.
    LabelNotFound,
    /// These listed groups do not exist; nothing was changed.
    GroupNotFound(Vec<Uuid>),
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
        let missing: Vec<Uuid> = group_ids
            .iter()
            .copied()
            .filter(|id| !existing_groups.contains(id))
            .collect();
        if !missing.is_empty() {
            return Ok(ReplaceGrantsOutcome::GroupNotFound(missing));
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

    /// Inserts a shared label: a category with no owner, created by `created_by`. A name another
    /// shared label already has fails with an error whose constraint is
    /// [`LABEL_SHARED_NAME_UNIQUE_INDEX`]. Call [`CreateLabel::validate`] first.
    pub async fn create_shared_label(
        &self,
        created_by: Uuid,
        label: &CreateLabel,
    ) -> Result<Label, sqlx::Error> {
        let created = sqlx::query_as::<_, Label>(sqlx::AssertSqlSafe(format!(
            r#"
            INSERT INTO labels (name, description, color, background_color, icon, kind, created_by)
            VALUES ($1, $2, $3, $4, $5, 'shared', $6)
            RETURNING {SHARED_LABEL_COLUMNS}
            "#
        )))
        .bind(label.name.for_db())
        .bind(label.description.as_deref().for_db())
        .bind(label.color.for_db())
        .bind(label.background_color.as_deref().for_db())
        .bind(label.icon.as_deref().for_db())
        .bind(created_by)
        .fetch_one(&self.pool)
        .await?;
        Ok(created)
    }

    /// Updates the fields `changes` sets on a shared label, leaving the rest as they are. `None`
    /// when no shared label has that id. Call [`UpdateLabel::validate`] first.
    pub async fn update_shared_label(
        &self,
        label_id: Uuid,
        changes: &UpdateLabel,
    ) -> Result<Option<Label>, sqlx::Error> {
        let updated = sqlx::query_as::<_, Label>(sqlx::AssertSqlSafe(format!(
            r#"
            UPDATE labels
            SET
                name = COALESCE($2, name),
                description = COALESCE($3, description),
                color = COALESCE($4, color),
                background_color = COALESCE($5, background_color),
                icon = COALESCE($6, icon),
                updated_at = CURRENT_TIMESTAMP
            WHERE id = $1 AND kind = 'shared'
            RETURNING {SHARED_LABEL_COLUMNS}
            "#
        )))
        .bind(label_id)
        .bind(changes.name.as_deref().for_db())
        .bind(changes.description.as_deref().for_db())
        .bind(changes.color.as_deref().for_db())
        .bind(changes.background_color.as_deref().for_db())
        .bind(changes.icon.as_deref().for_db())
        .fetch_optional(&self.pool)
        .await?;
        Ok(updated)
    }

    /// Deletes a shared label. Its assignments and grants go with it (by cascade), which takes
    /// every document that carried it out of the groups' view unless another shared label keeps
    /// it visible. `false` when no shared label has that id.
    ///
    /// The documents carrying the label are locked first, in id order, as the deletion of a
    /// personal label does (`db::metadata::lock_documents_using`): deleting a document cascades to
    /// `document_labels` in another order, and without a common first lock the two could deadlock.
    pub async fn delete_shared_label(&self, label_id: Uuid) -> Result<bool> {
        let mut tx = self.pool.begin().await?;
        sqlx::query(
            "SELECT id FROM documents \
             WHERE id IN (SELECT document_id FROM document_labels WHERE label_id = $1) \
             ORDER BY id FOR KEY SHARE",
        )
        .bind(label_id)
        .execute(&mut *tx)
        .await?;
        let result = sqlx::query("DELETE FROM labels WHERE id = $1 AND kind = 'shared'")
            .bind(label_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(result.rows_affected() > 0)
    }

    /// Whether the user may see the label: a personal label it owns, or a shared label one of its
    /// groups has any grant on. Administrators see every label.
    pub async fn user_may_see_label(
        &self,
        label_id: Uuid,
        user_id: Uuid,
        role: UserRole,
    ) -> Result<bool> {
        let visible = sqlx::query_scalar::<_, bool>(
            r#"
            SELECT EXISTS (
                SELECT 1 FROM labels l
                WHERE l.id = $1
                  AND (
                    l.user_id = $2
                    OR (l.kind = 'shared' AND (
                        $3
                        OR EXISTS (
                            SELECT 1 FROM label_grants g
                            JOIN group_members m ON m.group_id = g.group_id
                            WHERE g.label_id = l.id AND m.user_id = $2
                        )
                    ))
                  )
            )
            "#,
        )
        .bind(label_id)
        .bind(user_id)
        .bind(role == UserRole::Admin)
        .fetch_one(&self.pool)
        .await?;
        Ok(visible)
    }

    /// Whether a shared label with that id exists.
    pub async fn is_shared_label(&self, label_id: Uuid) -> Result<bool> {
        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (SELECT 1 FROM labels WHERE id = $1 AND kind = 'shared')",
        )
        .bind(label_id)
        .fetch_one(&self.pool)
        .await?;
        Ok(exists)
    }

    /// The strongest role `user_id` holds on a shared label through its groups; `None` when it
    /// holds none, and for a label that is not shared. Administrators hold the contributor role on
    /// every shared label.
    pub async fn effective_label_role(
        &self,
        label_id: Uuid,
        user_id: Uuid,
        role: UserRole,
    ) -> Result<Option<LabelGrantRole>> {
        Ok(self
            .effective_label_roles(&[label_id], user_id, role)
            .await?
            .remove(&label_id))
    }

    /// [`Database::effective_label_role`] for many labels at once; labels the user holds no role
    /// on, and labels that are not shared, are absent.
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
            let shared = sqlx::query_scalar::<_, Uuid>(
                "SELECT id FROM labels WHERE id = ANY($1) AND kind = 'shared'",
            )
            .bind(label_ids)
            .fetch_all(&self.pool)
            .await?;
            return Ok(shared
                .into_iter()
                .map(|id| (id, LabelGrantRole::Contributor))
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
