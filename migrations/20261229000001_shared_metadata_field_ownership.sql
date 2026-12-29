-- Shared-label metadata fields live as long as their label, not as long as the administrator who
-- created them. `user_id` stays the owner of personal fields; shared-label fields have no owner
-- and only keep `created_by` for reference (ON DELETE SET NULL).

ALTER TABLE metadata_fields ADD COLUMN IF NOT EXISTS created_by UUID REFERENCES users(id) ON DELETE SET NULL;
ALTER TABLE metadata_fields ALTER COLUMN user_id DROP NOT NULL;

UPDATE metadata_fields mf
   SET created_by = mf.user_id, user_id = NULL
  FROM labels l
 WHERE mf.label_id = l.id AND l.kind = 'shared' AND mf.user_id IS NOT NULL;

-- `unique_user_label_name` and `idx_metadata_fields_label_unique_name` treat NULL `user_id` rows
-- as distinct, so shared-label fields need their own unique name per label.
CREATE UNIQUE INDEX IF NOT EXISTS idx_metadata_fields_shared_label_unique_name
    ON metadata_fields(label_id, name)
    WHERE label_id IS NOT NULL AND user_id IS NULL;
