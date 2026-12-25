import type { TFunction } from 'i18next';
import { ErrorCodes, apiErrorMessage } from '../../services/errors';
import type { MetadataField, MetadataFieldType } from '../../types/generated';
import type { JsonValue } from '../../types/generated/serde_json/JsonValue';
import { formatDate } from '../document/format';
import { formatDecimal } from './number';

/**
 * Dispatched on `window` after metadata values are saved, or a bulk edit is refused as outdated, so
 * filter choices and filtered lists refresh.
 */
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

/** A field's name, followed by its label's when it belongs to one. */
export function metadataFieldLabel(name: string, labelName?: string | null): string {
  return labelName ? `${name} (${labelName})` : name;
}

/** Names for a list of fields, by id: the label is added only where two fields share a name. */
export function distinctFieldLabels(
  fields: readonly MetadataField[],
  labels: readonly { id: string; name: string }[],
): Map<string, string> {
  const count = new Map<string, number>();
  const key = (field: MetadataField) => field.name.toLowerCase();
  for (const field of fields) count.set(key(field), (count.get(key(field)) ?? 0) + 1);
  return new Map(
    fields.map((field) => {
      const label = count.get(key(field)) > 1 && labels.find((l) => l.id === field.label_id);
      return [field.id, metadataFieldLabel(field.name, label ? label.name : null)];
    }),
  );
}

/** A value as people read it: dates and numbers in their language, yes/no as words. */
export function metadataValueLabel(
  field: Pick<MetadataField, 'field_type'>,
  value: JsonValue,
  lng: string,
  t: TFunction,
): string {
  switch (field.field_type) {
    case 'boolean':
      return String(value) === 'true'
        ? t('metadata.document.yes', 'Yes')
        : t('metadata.document.no', 'No');
    case 'number':
      return formatDecimal(Number(value), lng);
    case 'date':
      // Without a time the day would be read as UTC and shown a day early in the Americas.
      return formatDate(`${String(value)}T00:00`, lng);
    default:
      return String(value);
  }
}

/** The `code` of a failed metadata API call. */
export function metadataErrorCode(error: unknown): string | undefined {
  const code = (error as { response?: { data?: { code?: unknown } } } | null)?.response?.data?.code;
  return typeof code === 'string' ? code : undefined;
}

/** User-facing message for a failed metadata API call, preferring translated known codes. */
export function metadataErrorMessage(error: unknown, t: TFunction, fallback: string): string {
  const code = metadataErrorCode(error);
  const known: Record<string, string> = {
    [ErrorCodes.METADATA_LABEL_NOT_FOUND]: t('metadata.errors.labelNotFound', 'Label not found'),
    [ErrorCodes.METADATA_FIELD_NOT_FOUND]: t(
      'metadata.errors.fieldNotFound',
      'This metadata field no longer exists.',
    ),
    [ErrorCodes.METADATA_DOCUMENT_NOT_FOUND]: t(
      'metadata.errors.documentNotFound',
      'A document is not yours or no longer exists. You can only change the metadata of your own documents.',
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
      "Documents still use an option you removed or renamed. This includes documents that no longer carry the field's label. Change their values first.",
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
      'This field belongs to a label, and a document does not have that label.',
    ),
    [ErrorCodes.METADATA_TOO_MANY_VALUES]: t(
      'metadata.errors.tooManyValues',
      'Too many metadata values',
    ),
    [ErrorCodes.METADATA_TOO_MANY_DOCUMENTS]: t(
      'metadata.errors.tooManyDocuments',
      'Too many documents at once. Select fewer and try again.',
    ),
    [ErrorCodes.METADATA_INTERNAL_ERROR]: t(
      'metadata.errors.server',
      'Server error. Please try again later.',
    ),
  };
  if (code && known[code]) return known[code];
  return apiErrorMessage(error) || fallback;
}
