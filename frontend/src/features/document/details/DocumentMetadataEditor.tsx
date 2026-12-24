import { useId, useState, type FormEvent } from 'react';
import { useTranslation } from 'react-i18next';
import { Button, Card, Facts } from '../../../ui';
import type {
  DocumentMetadataResponse,
  DocumentMetadataValueInput,
  MetadataField,
} from '../../../types/generated';
import { readMetadataForm, valueToDraft } from '../../metadata/draft';
import { MetadataValueInput } from '../../metadata/MetadataValueInput';
import { metadataValueLabel } from '../../metadata/metadataData';
import shared from '../../settings/shared/shared.module.css';
import type { MetadataDraft } from '../hooks/useMetadataDraft';
import styles from './DocumentMetadata.module.css';

export interface DocumentMetadataEditorProps {
  metadata: DocumentMetadataResponse;
  draft: MetadataDraft;
  editable: boolean;
  /** Receives the edited fields once they are all valid; empty when nothing was edited. */
  onSave: (values: DocumentMetadataValueInput[]) => void;
}

/** The document's applicable custom metadata fields, editable by the owner or read-only otherwise. */
export function DocumentMetadataEditor({
  metadata,
  draft,
  editable,
  onSave,
}: DocumentMetadataEditorProps) {
  const { t, i18n } = useTranslation();
  const headingId = useId();
  const [errors, setErrors] = useState<Record<string, string>>({});
  const stored = new Map(metadata.values.map((entry) => [entry.field_id, entry.value]));
  const labelOf = (field: MetadataField) => draft.labels.get(field.id) ?? field.name;

  if (metadata.fields.length === 0) return null;

  const title = (
    <h2 id={headingId} className={styles.title}>
      {t('metadata.document.title', 'Custom metadata')}
    </h2>
  );

  if (!editable) {
    const items = metadata.fields
      .filter((field) => (stored.get(field.id) ?? null) !== null)
      .map((field) => ({
        label: labelOf(field),
        value: metadataValueLabel(field, stored.get(field.id), i18n.language, t),
        mono: field.field_type === 'number' || field.field_type === 'date',
      }));
    return (
      <Card as="section" padding="sm" aria-labelledby={headingId}>
        <div className={styles.card}>
          {title}
          {items.length > 0 ? (
            <Facts items={items} />
          ) : (
            <p className={shared.meta}>
              {t('metadata.document.noValues', 'No custom metadata values yet.')}
            </p>
          )}
        </div>
      </Card>
    );
  }

  const handleSubmit = (e: FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    if (draft.isSaving) return;
    const form = e.currentTarget;
    const read = readMetadataForm(form, metadata.fields, draft.drafts, i18n.language, t);
    setErrors(read.errors);
    const firstInvalid = metadata.fields.find((field) => read.errors[field.id]);
    if (firstInvalid) {
      (form.elements.namedItem(firstInvalid.id) as HTMLElement | null)?.focus();
      return;
    }
    onSave(read.values);
  };

  return (
    <Card as="section" padding="sm" aria-labelledby={headingId}>
      <form className={styles.card} onSubmit={handleSubmit} noValidate>
        {title}
        <div className={styles.grid}>
          {metadata.fields.map((field) => (
            <MetadataValueInput
              key={field.id}
              field={field}
              label={labelOf(field)}
              description={field.description ?? undefined}
              name={field.id}
              value={draft.drafts[field.id] ?? valueToDraft(stored.get(field.id), i18n.language)}
              onChange={(text) => {
                draft.setDraft(field.id, text);
                setErrors(({ [field.id]: _fixed, ...others }) => others);
              }}
              error={errors[field.id]}
            />
          ))}
        </div>
        <div className={styles.actions}>
          <Button variant="primary" type="submit" isPending={draft.isSaving}>
            {t('metadata.actions.save', 'Save')}
          </Button>
        </div>
      </form>
    </Card>
  );
}

export default DocumentMetadataEditor;
