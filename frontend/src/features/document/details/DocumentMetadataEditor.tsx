import { useEffect, useId, useState, type FormEvent } from 'react';
import { useTranslation } from 'react-i18next';
import { Button, Card, Facts, Notice, Select, SelectItem, TextField } from '../../../ui';
import type {
  DocumentMetadataResponse,
  DocumentMetadataValueInput,
  MetadataField,
  SetDocumentMetadataRequest,
} from '../../../types/generated';
import shared from '../../settings/shared/shared.module.css';
import styles from './DocumentMetadata.module.css';

const CLEAR_KEY = 'clear';
const optionKey = (value: string) => `o:${value}`;

export interface DocumentMetadataEditorProps {
  metadata: DocumentMetadataResponse;
  editable: boolean;
  /** Saves the request; resolves false after reporting the failure, keeping the draft. */
  onSave: (request: SetDocumentMetadataRequest) => Promise<boolean>;
}

function draftValue(field: MetadataField, value: unknown): string {
  if (value === null || value === undefined) return '';
  if (field.field_type === 'boolean')
    return value === true ? 'true' : value === false ? 'false' : '';
  return String(value);
}

function asInputValue(
  field: MetadataField,
  raw: string,
): DocumentMetadataValueInput['value'] | null {
  const trimmed = raw.trim();
  if (!trimmed) return null;
  switch (field.field_type) {
    case 'number': {
      const num = Number(trimmed);
      return Number.isFinite(num) ? num : null;
    }
    case 'boolean':
      return trimmed === 'true' ? true : trimmed === 'false' ? false : null;
    case 'date':
      return trimmed;
    case 'select':
    case 'text':
    default:
      return raw;
  }
}

/** The document's applicable custom metadata fields, editable by the owner or read-only otherwise. */
export function DocumentMetadataEditor({
  metadata,
  editable,
  onSave,
}: DocumentMetadataEditorProps) {
  const { t } = useTranslation();
  const headingId = useId();
  const [draft, setDraft] = useState<Record<string, string>>({});
  const [saving, setSaving] = useState(false);
  const [formError, setFormError] = useState('');

  useEffect(() => {
    const next: Record<string, string> = {};
    for (const field of metadata.fields) {
      const stored = metadata.values.find((value) => value.field_id === field.id)?.value;
      next[field.id] = draftValue(field, stored);
    }
    setDraft(next);
    setFormError('');
  }, [metadata]);

  if (!editable) {
    const items = metadata.fields
      .map((field) => {
        const value = metadata.values.find((entry) => entry.field_id === field.id)?.value;
        if (value === undefined || value === null) return null;
        const text =
          field.field_type === 'boolean'
            ? value === true
              ? t('metadata.document.yes', 'Yes')
              : t('metadata.document.no', 'No')
            : String(value);
        return {
          label: field.name,
          value: text,
          mono: field.field_type === 'number' || field.field_type === 'date',
        };
      })
      .filter((item): item is NonNullable<typeof item> => item !== null);

    if (metadata.fields.length === 0) return null;
    return (
      <Card as="section" padding="sm" aria-labelledby={headingId}>
        <div className={styles.card}>
          <h2 id={headingId} className={styles.title}>
            {t('metadata.document.title', 'Custom metadata')}
          </h2>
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

  if (metadata.fields.length === 0) return null;

  const setValue = (fieldId: string, value: string) => {
    setDraft((current) => ({ ...current, [fieldId]: value }));
    if (formError) setFormError('');
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    const values: DocumentMetadataValueInput[] = [];
    for (const field of metadata.fields) {
      const raw = draft[field.id] ?? '';
      if (field.field_type === 'number' && raw.trim() && !Number.isFinite(Number(raw))) {
        setFormError(
          t('metadata.validation.invalidNumber', '“{{name}}” must be a number.', {
            name: field.name,
          }),
        );
        return;
      }
      const value = asInputValue(field, raw);
      if (value === null) continue;
      values.push({ field_id: field.id, value });
    }
    setFormError('');
    setSaving(true);
    try {
      const ok = await onSave({ values });
      if (!ok) setFormError(t('metadata.document.saveFailed', 'Could not save the metadata.'));
    } finally {
      setSaving(false);
    }
  };

  return (
    <Card as="section" padding="sm" aria-labelledby={headingId}>
      <form className={styles.card} onSubmit={handleSubmit} noValidate>
        <h2 id={headingId} className={styles.title}>
          {t('metadata.document.title', 'Custom metadata')}
        </h2>
        <div className={styles.grid}>
          {metadata.fields.map((field) => {
            const value = draft[field.id] ?? '';
            const description = field.description ?? undefined;
            if (field.field_type === 'select' || field.field_type === 'boolean') {
              const options =
                field.field_type === 'boolean'
                  ? [
                      { id: 'true', label: t('metadata.document.yes', 'Yes') },
                      { id: 'false', label: t('metadata.document.no', 'No') },
                    ]
                  : (field.options ?? []).map((option) => ({ id: option, label: option }));
              return (
                <Select
                  key={field.id}
                  label={field.name}
                  description={description}
                  selectedKey={value ? optionKey(value) : CLEAR_KEY}
                  onSelectionChange={(key) => {
                    if (key === null) return;
                    const chosen = String(key);
                    setValue(field.id, chosen === CLEAR_KEY ? '' : chosen.slice(2));
                  }}
                  isDisabled={saving}
                >
                  <SelectItem id={CLEAR_KEY} textValue={t('metadata.document.notSet', 'Not set')}>
                    {t('metadata.document.notSet', 'Not set')}
                  </SelectItem>
                  {options.map((option) => (
                    <SelectItem key={option.id} id={optionKey(option.id)} textValue={option.label}>
                      {option.label}
                    </SelectItem>
                  ))}
                </Select>
              );
            }
            return (
              <TextField
                key={field.id}
                label={field.name}
                description={description}
                value={value}
                onChange={(next) => setValue(field.id, next)}
                type={
                  field.field_type === 'date'
                    ? 'date'
                    : field.field_type === 'number'
                      ? 'number'
                      : 'text'
                }
                isDisabled={saving}
              />
            );
          })}
        </div>
        {formError ? <Notice tone="danger">{formError}</Notice> : null}
        <div className={styles.actions}>
          <Button variant="primary" type="submit" isPending={saving}>
            {t('metadata.actions.save', 'Save')}
          </Button>
        </div>
      </form>
    </Card>
  );
}

export default DocumentMetadataEditor;
