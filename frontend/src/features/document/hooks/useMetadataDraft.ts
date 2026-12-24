import { useMemo, useRef, useState } from 'react';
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
  /** Tells whether a date is half typed; it has no text yet, and so no draft. */
  setHalfTyped: (halfTyped: boolean) => void;
  /** Names for the fields, by id, telling apart those that share one. */
  labels: Map<string, string>;
  /** Something typed is not saved, including edits to fields that are not on screen. */
  isDirty: boolean;
  /** Names of edited fields the document does not have now, except those `saveError` names. */
  hiddenEdits: string[];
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
  labelNames: readonly { id: string; name: string }[],
): MetadataDraft {
  const { t, i18n } = useTranslation();
  const [drafts, setDrafts] = useState<MetadataDrafts>({});
  const [halfTyped, setHalfTyped] = useState(false);
  const [isSaving, setSaving] = useState(false);
  const [refusal, setRefusal] = useState<{
    error: unknown;
    sent: { id: string; label: string }[];
  } | null>(null);

  const fields = metadata?.fields ?? [];
  const labels = useMemo(
    () => distinctFieldLabels(metadata?.fields ?? [], labelNames),
    [metadata, labelNames],
  );
  // Names outlive their fields, to speak of edits to fields that are gone.
  const knownLabels = useRef(new Map<string, string>());
  labels.forEach((label, id) => knownLabels.current.set(id, label));

  const isHidden = (id: string) => !fields.some((field) => field.id === id);
  const storedText = (fieldId: string) =>
    valueToDraft(
      metadata?.values.find((entry) => entry.field_id === fieldId)?.value,
      i18n.language,
    );

  const setDraft = (fieldId: string, text: string) => {
    // While a save runs, the stored value may be about to change, so its text is an edit too.
    const undone = !isSaving && text === storedText(fieldId);
    setDrafts(({ [fieldId]: _previous, ...others }) =>
      undone ? others : { ...others, [fieldId]: text },
    );
  };

  const save = async (values: DocumentMetadataValueInput[]) => {
    const ids = values.map((value) => value.field_id);
    /**
     * Drops the drafts that say what is stored now; text typed since the save started stays, and
     * so do edits to hidden fields, whose stored values are unknown here.
     */
    const settle = (saved: boolean) =>
      setDrafts((current) =>
        Object.fromEntries(
          Object.entries(current).filter(
            ([id, text]) =>
              isHidden(id) || text !== (saved && ids.includes(id) ? drafts[id] : storedText(id)),
          ),
        ),
      );
    setSaving(true);
    setRefusal(null);
    try {
      await saveValues(values);
      settle(true);
      return true;
    } catch (error) {
      settle(false);
      if (STALE_FIELDS.includes(metadataErrorCode(error) ?? '')) await reload();
      setRefusal({ error, sent: ids.map((id) => ({ id, label: labels.get(id) ?? id })) });
      return false;
    } finally {
      setSaving(false);
    }
  };

  const gone = (refusal?.sent ?? []).filter(({ id }) => isHidden(id));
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
    setHalfTyped,
    labels,
    // A kept draft may have become what is stored, for example by a change from another tab.
    isDirty:
      halfTyped ||
      Object.entries(drafts).some(
        ([id, text]) => isSaving || isHidden(id) || text !== storedText(id),
      ),
    hiddenEdits: Object.keys(drafts)
      .filter((id) => isHidden(id) && !gone.some((sent) => sent.id === id))
      .map((id) => knownLabels.current.get(id) ?? id),
    isSaving,
    saveError,
    save,
  };
}
