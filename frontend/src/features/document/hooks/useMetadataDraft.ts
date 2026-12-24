import { useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import type { DocumentMetadataValueInput } from '../../../services/api';
import { ErrorCodes } from '../../../services/errors';
import { valueToDraft, type MetadataDrafts } from '../../metadata/draft';
import {
  distinctFieldLabels,
  metadataErrorCode,
  metadataErrorMessage,
} from '../../metadata/metadataData';
import type { UseDocumentMetadataResult } from './useDocumentMetadata';

export interface MetadataDraft {
  /** Edited fields only. Drafts of fields that stopped applying are kept in case they return. */
  drafts: MetadataDrafts;
  setDraft: (fieldId: string, text: string) => void;
  /** Names for the fields, by id, telling apart those that share one. */
  labels: Map<string, string>;
  /** A field on screen holds an edit that is not saved. */
  isDirty: boolean;
  isSaving: boolean;
  /** Why the last save was refused. */
  saveError: string | null;
  /** Saves and resolves true, or resolves false with the drafts intact and `saveError` set. */
  save: (values: DocumentMetadataValueInput[]) => Promise<boolean>;
}

/** Refusals that mean the fields on screen are out of date. */
const STALE_FIELDS: readonly string[] = [
  ErrorCodes.METADATA_FIELD_NOT_FOUND,
  ErrorCodes.METADATA_FIELD_NOT_APPLICABLE,
  ErrorCodes.METADATA_INVALID_VALUE,
];

/**
 * The unsaved edits to a document's metadata. A field shows its draft or else the stored value, so
 * reading the metadata again never touches what someone typed.
 */
export function useMetadataDraft(
  { metadata, reload, save: saveValues }: UseDocumentMetadataResult,
  documentLabels: readonly { id: string; name: string }[],
): MetadataDraft {
  const { t, i18n } = useTranslation();
  const [drafts, setDrafts] = useState<MetadataDrafts>({});
  const [isSaving, setSaving] = useState(false);
  const [refusal, setRefusal] = useState<{
    error: unknown;
    sent: { id: string; label: string }[];
  } | null>(null);

  const fields = metadata?.fields ?? [];
  const labels = useMemo(
    () => distinctFieldLabels(metadata?.fields ?? [], documentLabels),
    [metadata, documentLabels],
  );

  const setDraft = (fieldId: string, text: string) => {
    const stored = metadata?.values.find((entry) => entry.field_id === fieldId)?.value;
    setDrafts(({ [fieldId]: _previous, ...others }) =>
      text === valueToDraft(stored, i18n.language) ? others : { ...others, [fieldId]: text },
    );
  };

  const save = async (values: DocumentMetadataValueInput[]) => {
    const ids = values.map((value) => value.field_id);
    setSaving(true);
    setRefusal(null);
    try {
      await saveValues(values);
      // Text typed since the save started is a new draft.
      setDrafts((current) =>
        Object.fromEntries(
          Object.entries(current).filter(([id, text]) => !ids.includes(id) || text !== drafts[id]),
        ),
      );
      return true;
    } catch (error) {
      if (STALE_FIELDS.includes(metadataErrorCode(error) ?? '')) await reload();
      setRefusal({ error, sent: ids.map((id) => ({ id, label: labels.get(id) ?? id })) });
      return false;
    } finally {
      setSaving(false);
    }
  };

  const gone = (refusal?.sent ?? []).filter(({ id }) => !fields.some((field) => field.id === id));
  let saveError: string | null = null;
  if (gone.length > 0) {
    saveError = t('metadata.document.fieldsGone', {
      fields: gone.map(({ label }) => label).join(', '),
      defaultValue:
        'Nothing was saved, because this document no longer has: {{fields}}. Your other changes are still in the form.',
    });
  } else if (refusal) {
    saveError = metadataErrorMessage(
      refusal.error,
      t,
      t('metadata.document.saveFailed', 'Could not save the metadata.'),
    );
  }

  return {
    drafts,
    setDraft,
    labels,
    isDirty: fields.some((field) => drafts[field.id] !== undefined),
    isSaving,
    saveError,
    save,
  };
}
