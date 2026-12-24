import type { TFunction } from 'i18next';
import { ErrorCodes, apiErrorMessage } from '../../services/errors';
import type { MetadataFieldType } from '../../types/generated';

/** Dispatched on `window` after document metadata values are saved, so filter choices refresh. */
export const METADATA_CHANGED_EVENT = 'readur:metadata-changed';

export function notifyMetadataChanged(): void {
  window.dispatchEvent(new CustomEvent(METADATA_CHANGED_EVENT));
}

/** Field types the API accepts, in the order the settings dialog offers them. */
export const METADATA_FIELD_TYPES: readonly MetadataFieldType[] = [
  'text',
  'number',
  'date',
  'boolean',
  'select',
];

const FIELD_TYPE_FALLBACKS: Record<MetadataFieldType, string> = {
  text: 'Text',
  number: 'Number',
  date: 'Date',
  boolean: 'Yes / No',
  select: 'Select',
};

export function fieldTypeLabel(t: TFunction, type: MetadataFieldType): string {
  return t(`metadata.fieldTypes.${type}`, FIELD_TYPE_FALLBACKS[type] ?? type);
}

/** Options entered in the dialog: one per line, trimmed, blank lines ignored. */
export function parseOptionsText(text: string): string[] {
  return text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean);
}

/** User-facing message for a failed metadata API call, preferring translated known codes. */
export function metadataErrorMessage(error: unknown, t: TFunction, fallback: string): string {
  const code = (error as { response?: { data?: { code?: unknown } } } | null)?.response?.data?.code;
  const known: Record<string, string> = {
    [ErrorCodes.METADATA_LABEL_NOT_FOUND]: t('metadata.errors.labelNotFound', 'Label not found'),
    [ErrorCodes.METADATA_FIELD_NOT_FOUND]: t(
      'metadata.errors.fieldNotFound',
      'Metadata field not found',
    ),
    [ErrorCodes.METADATA_DOCUMENT_NOT_FOUND]: t(
      'metadata.errors.documentNotFound',
      'Document not found',
    ),
    [ErrorCodes.METADATA_DUPLICATE_FIELD_NAME]: t(
      'metadata.errors.duplicateField',
      'A metadata field with this name already exists',
    ),
    [ErrorCodes.METADATA_INVALID_FIELD_NAME]: t(
      'metadata.errors.invalidFieldName',
      'Invalid metadata field name',
    ),
    [ErrorCodes.METADATA_DESCRIPTION_TOO_LONG]: t(
      'metadata.errors.descriptionTooLong',
      'Descriptions can be at most 1000 characters.',
    ),
    [ErrorCodes.METADATA_INVALID_OPTIONS]: t(
      'metadata.errors.invalidOptions',
      'Invalid field options',
    ),
    [ErrorCodes.METADATA_OPTION_IN_USE]: t(
      'metadata.errors.optionInUse',
      'A select option is still used by document values',
    ),
    [ErrorCodes.METADATA_MAX_FIELDS_REACHED]: t(
      'metadata.errors.maxFields',
      'Maximum number of metadata fields reached',
    ),
    [ErrorCodes.METADATA_INVALID_VALUE]: t(
      'metadata.errors.invalidValue',
      'Invalid metadata value',
    ),
    [ErrorCodes.METADATA_DUPLICATE_FIELD_VALUE]: t(
      'metadata.errors.duplicateFieldValue',
      'A metadata field is listed more than once',
    ),
    [ErrorCodes.METADATA_FIELD_NOT_APPLICABLE]: t(
      'metadata.errors.fieldNotApplicable',
      "A metadata field does not apply to the document's labels",
    ),
    [ErrorCodes.METADATA_TOO_MANY_VALUES]: t(
      'metadata.errors.tooManyValues',
      'Too many metadata values',
    ),
    [ErrorCodes.METADATA_INTERNAL_ERROR]: t(
      'metadata.errors.server',
      'Server error. Please try again later.',
    ),
  };
  if (typeof code === 'string' && known[code]) return known[code];
  return apiErrorMessage(error) || fallback;
}
