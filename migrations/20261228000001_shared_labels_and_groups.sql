-- Shared labels (categories) with group-based grants.
--
-- A label is either `personal` (owned by one user, as every label has been so far) or `shared`
-- (a category with no owner). A shared label grants a role (`viewer` or `contributor`) to
-- groups; a document that carries a shared label is visible to every member of a granted group.
--
-- Existing rows all become `personal`, so no data is moved.

ALTER TABLE labels ADD COLUMN IF NOT EXISTS kind VARCHAR(10) NOT NULL DEFAULT 'personal';
ALTER TABLE labels ADD COLUMN IF NOT EXISTS created_by UUID REFERENCES users(id) ON DELETE SET NULL;

-- Shared labels have no owner: their lifetime must not depend on the account that created them.
ALTER TABLE labels ALTER COLUMN user_id DROP NOT NULL;

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'check_label_kind') THEN
        ALTER TABLE labels ADD CONSTRAINT check_label_kind CHECK (kind IN ('personal', 'shared'));
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'check_label_owner_matches_kind') THEN
        ALTER TABLE labels ADD CONSTRAINT check_label_owner_matches_kind
            CHECK ((kind = 'shared' AND user_id IS NULL) OR (kind = 'personal' AND user_id IS NOT NULL));
    END IF;
END $$;

-- `unique_user_label_name (user_id, name)` keeps personal names unique per user; rows with a NULL
-- `user_id` are not covered by it, so shared names get their own unique index.
CREATE UNIQUE INDEX IF NOT EXISTS idx_labels_shared_name_unique ON labels (name) WHERE kind = 'shared';
CREATE INDEX IF NOT EXISTS idx_labels_kind_shared ON labels (kind) WHERE kind = 'shared';

CREATE TABLE IF NOT EXISTS groups (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL UNIQUE,
    description TEXT,
    created_by UUID REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS group_members (
    group_id UUID NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    added_by UUID REFERENCES users(id) ON DELETE SET NULL,
    added_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (group_id, user_id)
);

CREATE INDEX IF NOT EXISTS idx_group_members_user_id ON group_members(user_id);

CREATE TABLE IF NOT EXISTS label_grants (
    label_id UUID NOT NULL REFERENCES labels(id) ON DELETE CASCADE,
    group_id UUID NOT NULL REFERENCES groups(id) ON DELETE CASCADE,
    role VARCHAR(12) NOT NULL CHECK (role IN ('viewer', 'contributor')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (label_id, group_id)
);

CREATE INDEX IF NOT EXISTS idx_label_grants_group_id ON label_grants(group_id);
