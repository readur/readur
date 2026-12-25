-- Label-scoped custom metadata.
--
-- Labels classify documents (a document may carry several). Metadata fields are user-owned
-- definitions, either general (label_id IS NULL; every document) or particular to one of the
-- user's labels (available only while the document carries that label). Values are stored one row
-- per document and field in typed columns so amounts and dates compare as what they are.

CREATE TABLE IF NOT EXISTS metadata_fields (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    label_id UUID REFERENCES labels(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    field_type VARCHAR(20) NOT NULL,
    options JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT metadata_field_name_not_blank CHECK (btrim(name) <> ''),
    CONSTRAINT metadata_field_type_valid
        CHECK (field_type IN ('text', 'number', 'date', 'boolean', 'select')),
    CONSTRAINT metadata_field_options_shape CHECK (
        (field_type = 'select' AND CASE
            WHEN jsonb_typeof(options) = 'array' THEN jsonb_array_length(options) >= 1
            ELSE FALSE
        END)
        OR (field_type <> 'select' AND options IS NULL)
    )
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_metadata_fields_general_unique_name
    ON metadata_fields(user_id, name)
    WHERE label_id IS NULL;

CREATE UNIQUE INDEX IF NOT EXISTS idx_metadata_fields_label_unique_name
    ON metadata_fields(user_id, label_id, name)
    WHERE label_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_metadata_fields_user_id ON metadata_fields(user_id);
CREATE INDEX IF NOT EXISTS idx_metadata_fields_label_id ON metadata_fields(label_id);

DROP TRIGGER IF EXISTS update_metadata_fields_updated_at ON metadata_fields;
CREATE TRIGGER update_metadata_fields_updated_at
    BEFORE UPDATE ON metadata_fields
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TABLE IF NOT EXISTS document_metadata (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    document_id UUID NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    field_id UUID NOT NULL REFERENCES metadata_fields(id) ON DELETE CASCADE,
    value_text TEXT,
    value_number NUMERIC,
    value_date DATE,
    value_boolean BOOLEAN,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT document_metadata_one_value CHECK (
        num_nonnulls(value_text, value_number, value_date, value_boolean) = 1
    ),
    CONSTRAINT document_metadata_text_length CHECK (
        value_text IS NULL OR char_length(value_text) <= 2000
    ),
    CONSTRAINT unique_document_metadata_field UNIQUE (document_id, field_id)
);

-- Lookups by document use the unique constraint above. Lookups by field (value filters, facets and
-- the cascade from metadata_fields) use this one. value_text is not indexed: 2000 characters can
-- exceed the largest btree entry (2704 bytes), which would make the insert fail.
CREATE INDEX IF NOT EXISTS idx_document_metadata_field_id ON document_metadata(field_id);

DROP TRIGGER IF EXISTS update_document_metadata_updated_at ON document_metadata;
CREATE TRIGGER update_document_metadata_updated_at
    BEFORE UPDATE ON document_metadata
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
