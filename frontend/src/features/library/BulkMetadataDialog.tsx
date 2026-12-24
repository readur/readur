import { useId, useState, type FormEvent } from 'react';
import { useTranslation } from 'react-i18next';
import { metadataService, type DocumentMetadataValueInput } from '../../services/api';
import type { MetadataField } from '../../types/generated';
import { Button, Dialog, Notice, Segmented, Select, SelectItem, useToast } from '../../ui';
import type { LabelData } from '../labels';
import { focusFirstInvalid, readMetadataForm } from '../metadata/draft';
import {
  distinctFieldLabels,
  metadataErrorCode,
  metadataErrorMessage,
  notifyMetadataChanged,
} from '../metadata/metadataData';
import { MetadataValueInput } from '../metadata/MetadataValueInput';
import type { LibraryRow } from './data';
import { MetadataFieldsState, type MetadataFieldsLoader } from './MetadataFieldsState';
import styles from './BulkMetadataDialog.module.css';

type Operation = 'set' | 'clear';

const NO_FIELDS: MetadataField[] = [];

export interface BulkMetadataDialogProps {
  selected: LibraryRow[];
  /** All of the user's fields; the dialog offers those that apply to every selected document. */
  fields: MetadataFieldsLoader;
  labels: LabelData[];
  onClose: () => void;
  /** Refetch the rows: the values changed, or the server refused because the rows are outdated. */
  onChanged: () => void;
}

/** Set or clear one metadata field on every selected document. Mounted only while it is open. */
export function BulkMetadataDialog({
  selected,
  fields: loader,
  labels,
  onClose,
  onChanged,
}: BulkMetadataDialogProps) {
  const { t, i18n } = useTranslation();
  const toast = useToast();
  const formId = useId();
  const [fieldId, setFieldId] = useState<string | null>(null);
  const [operation, setOperation] = useState<Operation>('set');
  const [draft, setDraft] = useState('');
  const [valueError, setValueError] = useState('');
  const [saveError, setSaveError] = useState('');
  const [busy, setBusy] = useState(false);

  const fields = loader.data ?? NO_FIELDS;
  const count = selected.length;
  const offered = fields.filter(
    ({ label_id }) =>
      label_id === null || selected.every((row) => row.labels.some((l) => l.id === label_id)),
  );
  const names = distinctFieldLabels(fields, labels);
  // Looked up among the offered ones, which can change while the dialog is open.
  const field = offered.find((f) => f.id === fieldId);
  const name = field ? names.get(field.id) : '';

  const close = () => {
    if (!busy) onClose();
  };

  const chooseField = (id: string) => {
    setFieldId(id);
    setOperation('set');
    setDraft('');
    setValueError('');
    setSaveError('');
  };

  const apply = async (e: FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    if (busy || !field || count === 0) return;
    let values: DocumentMetadataValueInput[] = [{ field_id: field.id, value: null }];
    if (operation === 'set') {
      const form = e.currentTarget;
      const read = readMetadataForm(form, [field], { [field.id]: draft }, i18n.language, t);
      let problem = read.errors[field.id] ?? '';
      // An empty draft reads as "clear", which has to be chosen here.
      if (!problem && read.values[0].value === null) {
        problem = t(
          'library.bulk.metadataValueRequired',
          'Enter a value. To remove the current one, choose “Clear the value”.',
        );
      }
      setValueError(problem);
      if (focusFirstInvalid(form, [field], { [field.id]: problem })) return;
      values = read.values;
    }

    setSaveError('');
    setBusy(true);
    try {
      const res = await metadataService.bulkUpdateDocumentMetadata(
        selected.map((row) => row.id),
        values,
      );
      const updated = { count: res.data.documents_updated, name };
      toast.show({
        title:
          operation === 'set'
            ? t('library.bulk.metadataWasSet', {
                ...updated,
                defaultValue: '{{name}} set on {{count}} documents',
                defaultValue_one: '{{name}} set on 1 document',
              })
            : t('library.bulk.metadataWasCleared', {
                ...updated,
                defaultValue: '{{name}} cleared on {{count}} documents',
                defaultValue_one: '{{name}} cleared on 1 document',
              }),
        tone: 'success',
      });
      notifyMetadataChanged();
      onClose();
      onChanged();
    } catch (error) {
      setSaveError(
        metadataErrorMessage(
          error,
          t,
          t('metadata.document.saveFailed', 'Could not save the metadata.'),
        ),
      );
      // The server refuses fields, labels or documents that changed since they were loaded.
      if (metadataErrorCode(error)) {
        notifyMetadataChanged();
        onChanged();
      }
    } finally {
      setBusy(false);
    }
  };

  let confirm = t('library.bulk.metadataApply', 'Apply');
  if (field) {
    confirm =
      operation === 'set'
        ? t('library.bulk.metadataSetOn', {
            count,
            name,
            defaultValue: 'Set {{name}} on {{count}} documents',
            defaultValue_one: 'Set {{name}} on 1 document',
          })
        : t('library.bulk.metadataClearOn', {
            count,
            name,
            defaultValue: 'Clear {{name}} on {{count}} documents',
            defaultValue_one: 'Clear {{name}} on 1 document',
          });
  }

  return (
    <Dialog
      isOpen
      onOpenChange={(next) => (next ? undefined : close())}
      title={t('library.bulk.metadataTitle', {
        count,
        defaultValue: 'Edit metadata of {{count}} documents',
        defaultValue_one: 'Edit metadata of 1 document',
      })}
      actions={
        <>
          <Button variant="ghost" className={styles.cancel} onPress={close} isDisabled={busy}>
            {t('library.cancel', 'Cancel')}
          </Button>
          <Button
            variant={operation === 'clear' ? 'danger' : 'primary'}
            type="submit"
            form={formId}
            isPending={busy}
            isDisabled={!field || count === 0}
          >
            <span className={styles.confirm}>{confirm}</span>
          </Button>
        </>
      }
    >
      <form id={formId} className={styles.form} onSubmit={(e) => void apply(e)} noValidate>
        {fields.length === 0 ? (
          <MetadataFieldsState loader={loader} />
        ) : (
          <Select
            label={t('library.bulk.metadataField', 'Field')}
            placeholder={
              offered.length > 0
                ? t('library.bulk.metadataFieldPlaceholder', 'Choose a field')
                : t('library.bulk.metadataNoFields', 'No field applies to all of them')
            }
            description={
              offered.length < fields.length
                ? t(
                    'library.bulk.metadataFieldsHidden',
                    'A label’s fields are offered only when every selected document has that label.',
                  )
                : undefined
            }
            selectedKey={field?.id ?? null}
            onSelectionChange={(key) => {
              if (key !== null && key !== fieldId) chooseField(String(key));
            }}
            isDisabled={offered.length === 0}
          >
            {offered.map(({ id }) => (
              <SelectItem key={id} id={id} textValue={names.get(id)}>
                {names.get(id)}
              </SelectItem>
            ))}
          </Select>
        )}
        {field ? (
          <>
            <div className={styles.operation}>
              <Segmented<Operation>
                label={t('library.bulk.metadataOperation', 'Change')}
                items={[
                  { id: 'set', label: t('library.bulk.metadataSet', 'Set a value') },
                  { id: 'clear', label: t('library.bulk.metadataClear', 'Clear the value') },
                ]}
                value={operation}
                onChange={(next) => {
                  setOperation(next);
                  setValueError('');
                  setSaveError('');
                }}
              />
              <p className={styles.hint}>
                {operation === 'set'
                  ? t(
                      'library.bulk.metadataSetHint',
                      'Replaces the value of documents that already have one.',
                    )
                  : t(
                      'library.bulk.metadataClearHint',
                      'Removes the value from every selected document.',
                    )}
              </p>
            </div>
            {operation === 'set' ? (
              <MetadataValueInput
                key={field.id}
                field={field}
                label={t('library.bulk.metadataValue', 'Value')}
                description={field.description ?? undefined}
                name={field.id}
                value={draft}
                onChange={(text) => {
                  setDraft(text);
                  setValueError('');
                }}
                error={valueError}
              />
            ) : null}
          </>
        ) : null}
        {saveError ? <Notice tone="danger">{saveError}</Notice> : null}
      </form>
    </Dialog>
  );
}
