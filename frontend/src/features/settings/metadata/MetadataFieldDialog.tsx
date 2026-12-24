import { useEffect, useId, useState, type FormEvent } from 'react';
import { useTranslation } from 'react-i18next';
import { ErrorHelper, ErrorCodes } from '../../../services/api';
import { Button, Dialog, Notice, Select, SelectItem, TextField } from '../../../ui';
import type {
  CreateMetadataField,
  Label,
  MetadataField,
  MetadataFieldType,
  UpdateMetadataField,
} from '../../../types/generated';
import {
  MAX_METADATA_DESCRIPTION_CHARS,
  MAX_METADATA_NAME_CHARS,
  MAX_OPTION_CHARS,
  MAX_SELECT_OPTIONS,
} from '../../metadata/limits';
import {
  METADATA_FIELD_TYPES,
  fieldTypeLabel,
  metadataErrorMessage,
  parseOptionsText,
} from '../../metadata/metadataData';
import styles from './Metadata.module.css';

interface MetadataFieldDialogProps {
  open: boolean;
  onClose: () => void;
  /** Both reject with the API error, which keeps the dialog open and is shown on its field. */
  onCreate: (data: CreateMetadataField) => Promise<void>;
  onUpdate: (id: string, changes: UpdateMetadataField) => Promise<void>;
  labels: Label[];
  /** Label the new field starts in; null/undefined starts as a general field. */
  scopeLabelId?: string | null;
  /** When set, the dialog edits this field instead of creating one. */
  editingField?: MetadataField;
}

const GENERAL_SCOPE = '__general__';

const sameList = (a: string[], b: string[]) =>
  a.length === b.length && a.every((item, i) => item === b[i]);

/** Create or edit a metadata field: name, scope, type and (for selects) its options. */
export function MetadataFieldDialog({
  open,
  onClose,
  onCreate,
  onUpdate,
  labels,
  scopeLabelId,
  editingField,
}: MetadataFieldDialogProps) {
  const { t } = useTranslation();
  const formId = useId();
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [scope, setScope] = useState<string>(GENERAL_SCOPE);
  const [fieldType, setFieldType] = useState<MetadataFieldType>('text');
  const [optionsText, setOptionsText] = useState('');
  const [nameError, setNameError] = useState('');
  const [descriptionError, setDescriptionError] = useState('');
  const [optionsError, setOptionsError] = useState('');
  const [formError, setFormError] = useState('');
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!open) return;
    setName(editingField?.name ?? '');
    setDescription(editingField?.description ?? '');
    setScope(
      editingField ? (editingField.label_id ?? GENERAL_SCOPE) : (scopeLabelId ?? GENERAL_SCOPE),
    );
    setFieldType(editingField?.field_type ?? 'text');
    setOptionsText(editingField?.options?.join('\n') ?? '');
    setNameError('');
    setDescriptionError('');
    setOptionsError('');
    setFormError('');
  }, [open, editingField, scopeLabelId]);

  const optionsProblem = (options: string[]): string => {
    if (options.length === 0) {
      return t('metadata.validation.optionsRequired', 'Add at least one option.');
    }
    if (options.length > MAX_SELECT_OPTIONS) {
      return t(
        'metadata.validation.tooManyOptions',
        'A select field can have at most 100 options.',
      );
    }
    if (options.some((option) => [...option].length > MAX_OPTION_CHARS)) {
      return t('metadata.validation.optionTooLong', 'Options can be at most 255 characters.');
    }
    if (new Set(options).size !== options.length) {
      return t('metadata.validation.optionsUnique', 'Options must be unique.');
    }
    return '';
  };

  const showSaveError = (error: unknown) => {
    const message = metadataErrorMessage(
      error,
      t,
      t('metadata.errors.saveFailed', 'Could not save the metadata field'),
    );
    switch (ErrorHelper.getErrorInfo(error).code) {
      case ErrorCodes.METADATA_DUPLICATE_FIELD_NAME:
      case ErrorCodes.METADATA_INVALID_FIELD_NAME:
        return setNameError(message);
      case ErrorCodes.METADATA_DESCRIPTION_TOO_LONG:
        return setDescriptionError(message);
      case ErrorCodes.METADATA_INVALID_OPTIONS:
      case ErrorCodes.METADATA_OPTION_IN_USE:
        return setOptionsError(message);
      default:
        return setFormError(message);
    }
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    const trimmedName = name.trim();
    const trimmedDescription = description.trim();
    let invalid = false;
    if (!trimmedName) {
      setNameError(t('metadata.validation.nameRequired', 'Name is required'));
      invalid = true;
    } else if ([...trimmedName].length > MAX_METADATA_NAME_CHARS) {
      setNameError(t('metadata.validation.nameTooLong', 'Names can be at most 255 characters.'));
      invalid = true;
    }
    if ([...trimmedDescription].length > MAX_METADATA_DESCRIPTION_CHARS) {
      setDescriptionError(
        t('metadata.validation.descriptionTooLong', 'Descriptions can be at most 1000 characters.'),
      );
      invalid = true;
    }
    // Left undefined when unchanged: sending the old list would undo an option added elsewhere.
    let options: string[] | undefined;
    if (fieldType === 'select') {
      const entered = parseOptionsText(optionsText);
      if (!editingField?.options || !sameList(entered, editingField.options)) {
        options = entered;
        const problem = optionsProblem(entered);
        setOptionsError(problem);
        if (problem) invalid = true;
      }
    }
    if (invalid) return;

    setFormError('');
    setSaving(true);
    try {
      if (editingField) {
        await onUpdate(editingField.id, {
          // As for the options: only what changed.
          name: trimmedName === editingField.name ? undefined : trimmedName,
          description:
            trimmedDescription === (editingField.description ?? '')
              ? undefined
              : trimmedDescription,
          options,
        });
      } else {
        await onCreate({
          name: trimmedName,
          description: trimmedDescription || undefined,
          field_type: fieldType,
          options,
          label_id: scope === GENERAL_SCOPE ? undefined : scope,
        });
      }
      onClose();
    } catch (error) {
      showSaveError(error);
    } finally {
      setSaving(false);
    }
  };

  const close = () => {
    if (!saving) onClose();
  };
  const editing = Boolean(editingField);

  return (
    <Dialog
      isOpen={open}
      onOpenChange={(next) => {
        if (!next) close();
      }}
      isDismissable={!saving}
      title={
        editing
          ? t('metadata.fieldDialog.editTitle', 'Edit metadata field')
          : t('metadata.fieldDialog.createTitle', 'New metadata field')
      }
      actions={
        <>
          <Button variant="ghost" onPress={close} isDisabled={saving}>
            {t('common.actions.cancel', 'Cancel')}
          </Button>
          <Button
            variant="primary"
            type="submit"
            form={formId}
            isPending={saving}
            isDisabled={!name.trim()}
          >
            {t('metadata.actions.save', 'Save')}
          </Button>
        </>
      }
    >
      <form id={formId} className={styles.form} onSubmit={handleSubmit} noValidate>
        <TextField
          label={t('metadata.fieldDialog.name', 'Name')}
          value={name}
          onChange={(value) => {
            setName(value);
            if (nameError) setNameError('');
          }}
          isRequired
          validationBehavior="aria"
          isInvalid={Boolean(nameError)}
          errorMessage={nameError}
          isDisabled={saving}
          autoFocus
        />
        <TextField
          label={t('metadata.fieldDialog.description', 'Description (optional)')}
          value={description}
          onChange={(value) => {
            setDescription(value);
            if (descriptionError) setDescriptionError('');
          }}
          multiline
          rows={2}
          validationBehavior="aria"
          isInvalid={Boolean(descriptionError)}
          errorMessage={descriptionError}
          isDisabled={saving}
        />
        <Select
          label={t('metadata.fieldDialog.scope', 'Applies to')}
          selectedKey={scope}
          onSelectionChange={(key) => {
            if (key !== null) setScope(String(key));
          }}
          isDisabled={saving || editing}
          description={
            editing
              ? t(
                  'metadata.fieldDialog.scopeImmutable',
                  'A field’s scope cannot be changed after it is created.',
                )
              : undefined
          }
        >
          <SelectItem
            id={GENERAL_SCOPE}
            textValue={t('metadata.fieldDialog.generalScope', 'All documents')}
          >
            {t('metadata.fieldDialog.generalScope', 'All documents')}
          </SelectItem>
          {labels.map((label) => (
            <SelectItem key={label.id} id={label.id} textValue={label.name}>
              {label.name}
            </SelectItem>
          ))}
        </Select>
        <Select
          label={t('metadata.fieldDialog.fieldType', 'Field type')}
          selectedKey={fieldType}
          onSelectionChange={(key) => {
            if (key === null) return;
            const next = String(key) as MetadataFieldType;
            setFieldType(next);
            setOptionsError('');
          }}
          isDisabled={saving || editing}
          description={
            editing
              ? t(
                  'metadata.fieldDialog.typeImmutable',
                  'A field’s type cannot be changed after it is created.',
                )
              : undefined
          }
        >
          {METADATA_FIELD_TYPES.map((type) => (
            <SelectItem key={type} id={type} textValue={fieldTypeLabel(t, type)}>
              {fieldTypeLabel(t, type)}
            </SelectItem>
          ))}
        </Select>
        {fieldType === 'select' ? (
          <TextField
            label={t('metadata.fieldDialog.options', 'Options (one per line)')}
            value={optionsText}
            onChange={(value) => {
              setOptionsText(value);
              if (optionsError) setOptionsError('');
            }}
            multiline
            rows={4}
            validationBehavior="aria"
            isInvalid={Boolean(optionsError)}
            errorMessage={optionsError}
            isDisabled={saving}
          />
        ) : null}
        {formError ? <Notice tone="danger">{formError}</Notice> : null}
      </form>
    </Dialog>
  );
}
