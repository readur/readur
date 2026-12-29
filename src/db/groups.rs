use anyhow::Result;
use sqlx::Row;
use uuid::Uuid;

use super::sanitize::ToDb;
use super::Database;
use crate::models::group::{CreateGroup, Group, GroupMember, UpdateGroup};

/// The constraint that keeps group names unique (`groups_name_key`).
pub const GROUP_NAME_UNIQUE_CONSTRAINT: &str = "groups_name_key";

/// Columns every group query returns, plus how many accounts the group has.
const GROUP_COLUMNS: &str = r#"
    g.id, g.name, g.description, g.created_by, g.created_at, g.updated_at,
    (SELECT COUNT(*) FROM group_members m WHERE m.group_id = g.id) AS member_count
"#;

/// Outcome of adding an account to a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddMemberOutcome {
    Added,
    AlreadyMember,
    GroupNotFound,
    UserNotFound,
}

impl Database {
    /// Every group by name, with its member count.
    pub async fn list_groups(&self) -> Result<Vec<Group>> {
        // SQL interpolates only the GROUP_COLUMNS constant; values are binds.
        let groups = sqlx::query_as::<_, Group>(sqlx::AssertSqlSafe(format!(
            "SELECT {GROUP_COLUMNS} FROM groups g ORDER BY g.name"
        )))
        .fetch_all(&self.pool)
        .await?;
        Ok(groups)
    }

    /// One group with its member count; `None` when no group has that id.
    pub async fn get_group(&self, group_id: Uuid) -> Result<Option<Group>> {
        // SQL interpolates only the GROUP_COLUMNS constant; values are binds.
        let group = sqlx::query_as::<_, Group>(sqlx::AssertSqlSafe(format!(
            "SELECT {GROUP_COLUMNS} FROM groups g WHERE g.id = $1"
        )))
        .bind(group_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(group)
    }

    /// Inserts a group. A name another group already has fails with an error whose constraint is
    /// [`GROUP_NAME_UNIQUE_CONSTRAINT`]. Call [`CreateGroup::validate`] first.
    pub async fn create_group(
        &self,
        created_by: Uuid,
        group: &CreateGroup,
    ) -> Result<Group, sqlx::Error> {
        let created = sqlx::query(
            r#"
            INSERT INTO groups (name, description, created_by)
            VALUES ($1, $2, $3)
            RETURNING id, name, description, created_by, created_at, updated_at, 0::bigint AS member_count
            "#,
        )
        .bind(group.name.trim().for_db())
        .bind(group.description.as_deref().map(str::trim).for_db())
        .bind(created_by)
        .fetch_one(&self.pool)
        .await?;
        Ok(group_from_row(&created))
    }

    /// Updates the fields `changes` sets, leaving the rest as they are; an empty description
    /// clears it. `None` when no group has that id. Call [`UpdateGroup::validate`] first.
    pub async fn update_group(
        &self,
        group_id: Uuid,
        changes: &UpdateGroup,
    ) -> Result<Option<Group>, sqlx::Error> {
        let updated = sqlx::query(
            r#"
            UPDATE groups
            SET name = COALESCE($2, name),
                description = CASE
                    WHEN $3 THEN CASE WHEN $4 = '' THEN NULL ELSE $4 END
                    ELSE description
                END,
                updated_at = NOW()
            WHERE id = $1
            RETURNING id, name, description, created_by, created_at, updated_at, 0::bigint AS member_count
            "#,
        )
        .bind(group_id)
        .bind(changes.name.as_deref().map(str::trim).for_db())
        .bind(changes.description.is_some())
        .bind(changes.description.as_deref().map(str::trim).unwrap_or("").for_db())
        .fetch_optional(&self.pool)
        .await?;
        Ok(updated.as_ref().map(group_from_row))
    }

    /// Deletes a group, its memberships and its label grants (by cascade). `false` when no group
    /// has that id.
    pub async fn delete_group(&self, group_id: Uuid) -> Result<bool> {
        let result = sqlx::query("DELETE FROM groups WHERE id = $1")
            .bind(group_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }

    /// The accounts in a group, by username.
    pub async fn list_group_members(&self, group_id: Uuid) -> Result<Vec<GroupMember>> {
        let members = sqlx::query_as::<_, GroupMember>(
            r#"
            SELECT m.group_id, m.user_id, u.username, u.email, u.is_active, m.added_at
            FROM group_members m
            JOIN users u ON u.id = m.user_id
            WHERE m.group_id = $1
            ORDER BY u.username
            "#,
        )
        .bind(group_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(members)
    }

    /// Adds an account to a group, reporting what happened instead of failing when the group or
    /// the account does not exist, or when the account is already a member.
    ///
    /// One statement checks both foreign keys and inserts, locking the rows `FOR KEY SHARE` (the
    /// lock the foreign keys take): a group or account deleted concurrently is either already gone
    /// (and reported not found) or waits for this insert, so the race never surfaces as a
    /// foreign-key error. Concurrent calls for the same pair are settled by the primary key:
    /// exactly one reports `Added`, the rest `AlreadyMember`.
    pub async fn add_group_member(
        &self,
        group_id: Uuid,
        user_id: Uuid,
        added_by: Uuid,
    ) -> Result<AddMemberOutcome> {
        let row = sqlx::query(
            r#"
            WITH grp AS (
                SELECT id FROM groups WHERE id = $1 FOR KEY SHARE
            ),
            usr AS (
                SELECT id FROM users WHERE id = $2 FOR KEY SHARE
            ),
            ins AS (
                INSERT INTO group_members (group_id, user_id, added_by)
                SELECT grp.id, usr.id, $3 FROM grp CROSS JOIN usr
                ON CONFLICT (group_id, user_id) DO NOTHING
                RETURNING 1
            )
            SELECT
                EXISTS(SELECT 1 FROM grp) AS group_exists,
                EXISTS(SELECT 1 FROM usr) AS user_exists,
                EXISTS(SELECT 1 FROM ins) AS inserted
            "#,
        )
        .bind(group_id)
        .bind(user_id)
        .bind(added_by)
        .fetch_one(&self.pool)
        .await?;

        Ok(add_member_outcome(
            row.get("group_exists"),
            row.get("user_exists"),
            row.get("inserted"),
        ))
    }

    /// Removes an account from a group. `false` when it was not a member.
    pub async fn remove_group_member(&self, group_id: Uuid, user_id: Uuid) -> Result<bool> {
        let result = sqlx::query("DELETE FROM group_members WHERE group_id = $1 AND user_id = $2")
            .bind(group_id)
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}

/// Classifies [`Database::add_group_member`]'s result. A missing group wins over a missing
/// account, so a caller probing a group that does not exist learns nothing about accounts.
fn add_member_outcome(group_exists: bool, user_exists: bool, inserted: bool) -> AddMemberOutcome {
    match (group_exists, user_exists, inserted) {
        (false, _, _) => AddMemberOutcome::GroupNotFound,
        (true, false, _) => AddMemberOutcome::UserNotFound,
        (true, true, true) => AddMemberOutcome::Added,
        (true, true, false) => AddMemberOutcome::AlreadyMember,
    }
}

fn group_from_row(row: &sqlx::postgres::PgRow) -> Group {
    Group {
        id: row.get("id"),
        name: row.get("name"),
        description: row.get("description"),
        created_by: row.get("created_by"),
        created_at: row.get("created_at"),
        updated_at: row.get("updated_at"),
        member_count: row.get("member_count"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::unique_violation::fake_db_error as db_error;

    #[test]
    fn name_clash_is_recognised_whatever_the_server_language() {
        // What a server with lc_messages = 'de_DE' sends: no English words at all.
        let german = db_error(
            "doppelter Schlüsselwert verletzt Unique-Constraint »groups_name_key«",
            true,
            Some(GROUP_NAME_UNIQUE_CONSTRAINT),
        );
        assert!(crate::db::unique_violation::violates_unique_constraint(
            &german,
            GROUP_NAME_UNIQUE_CONSTRAINT
        ));
    }

    #[test]
    fn english_duplicate_key_text_alone_is_not_a_name_clash() {
        let text = "duplicate key value violates unique constraint \"groups_name_key\"";
        let not_unique = db_error(text, false, Some(GROUP_NAME_UNIQUE_CONSTRAINT));
        assert!(!crate::db::unique_violation::violates_unique_constraint(
            &not_unique,
            GROUP_NAME_UNIQUE_CONSTRAINT
        ));
        let other_constraint = db_error(text, true, Some("groups_pkey"));
        assert!(!crate::db::unique_violation::violates_unique_constraint(
            &other_constraint,
            GROUP_NAME_UNIQUE_CONSTRAINT
        ));
    }

    #[test]
    fn add_member_outcome_reports_a_missing_group_before_a_missing_user() {
        use AddMemberOutcome::*;
        assert_eq!(add_member_outcome(false, false, false), GroupNotFound);
        assert_eq!(add_member_outcome(false, true, false), GroupNotFound);
        assert_eq!(add_member_outcome(true, false, false), UserNotFound);
        assert_eq!(add_member_outcome(true, true, true), Added);
        assert_eq!(add_member_outcome(true, true, false), AlreadyMember);
    }
}
