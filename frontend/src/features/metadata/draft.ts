import type { TFunction } from 'i18next';
import type { DocumentMetadataValueInput, MetadataField } from '../../types/generated';
import type { JsonValue } from '../../types/generated/serde_json/JsonValue';
import { MAX_METADATA_TEXT_CHARS } from './limits';
import { MAX_DIGITS, formatDecimal, parseDecimal } from './number';

/** Edited fields only, as typed: field id to text, where '' is "not set". */
export type MetadataDrafts = Record<string, string>;

/** Compare `ok` with `=== false`: without strict null checks `!result.ok` does not narrow. */
export type DraftResult = { ok: true; value: JsonValue | null } | { ok: false; error: string };

/** A stored value as the text its input shows. */
export function valueToDraft(value: JsonValue | null | undefined, lng: string): string {
  if (value === null || value === undefined) return '';
  return typeof value === 'number' ? formatDecimal(value, lng) : String(value);
}

function numberFromDraft(raw: string, lng: string, t: TFunction): DraftResult {
  const parsed = parseDecimal(raw);
  if (parsed.ok === true) return parsed;
  if (parsed.reason === 'ambiguous') {
    return {
      ok: false,
      error: t('metadata.validation.ambiguousNumber', {
        value: raw.trim(),
        whole: formatDecimal(parsed.readings.whole, lng),
        // Four decimals, because three are what made it ambiguous.
        decimal: new Intl.NumberFormat(lng, {
          useGrouping: false,
          minimumFractionDigits: 4,
        }).format(parsed.readings.decimal),
        defaultValue: '“{{value}}” can be read two ways. Enter {{whole}} or {{decimal}}.',
      }),
    };
  }
  return {
    ok: false,
    error:
      parsed.reason === 'tooManyDigits'
        ? t('metadata.validation.numberTooLong', {
            max: MAX_DIGITS,
            defaultValue: 'Numbers can have at most {{max}} digits.',
          })
        : t('metadata.validation.invalidNumber', {
            example: formatDecimal(1234.56, lng),
            defaultValue: 'Enter a number, for example {{example}}.',
          }),
  };
}

/** Whether `text` is a calendar day as the server reads it: YYYY-MM-DD, years 0001-9999. */
export function isIsoDate(text: string): boolean {
  const date = new Date(`${text}T00:00Z`);
  return (
    !Number.isNaN(date.getTime()) &&
    date.toISOString().slice(0, 10) === text &&
    !text.startsWith('0000')
  );
}

const invalidDate = (t: TFunction): DraftResult => ({
  ok: false,
  error: t('metadata.validation.invalidDate', 'Enter a complete date from the year 1000 onwards.'),
});

/** What to send for a field's draft text (null clears the field), or why it can't be sent. */
export function draftToValue(
  field: Pick<MetadataField, 'field_type'>,
  raw: string,
  lng: string,
  t: TFunction,
  maxTextChars = MAX_METADATA_TEXT_CHARS,
): DraftResult {
  const text = raw.trim();
  if (!text) return { ok: true, value: null };
  switch (field.field_type) {
    case 'number':
      return numberFromDraft(raw, lng, t);
    case 'date':
      // A year still being typed, such as 0202, is a mistake rather than a date.
      return isIsoDate(text) && text >= '1000' ? { ok: true, value: text } : invalidDate(t);
    case 'boolean':
      return text === 'true' || text === 'false'
        ? { ok: true, value: text === 'true' }
        : { ok: false, error: t('metadata.errors.invalidValue', 'Invalid metadata value') };
    default:
      return [...raw].length > maxTextChars
        ? {
            ok: false,
            error: t('metadata.validation.textTooLong', {
              max: maxTextChars,
              defaultValue: 'Use at most {{max}} characters.',
            }),
          }
        : { ok: true, value: raw };
  }
}

/** A half-typed date has an empty value, so only the input itself can tell it from an empty one. */
const isHalfTyped = (input: unknown): input is HTMLInputElement =>
  input instanceof HTMLInputElement && input.type === 'date' && input.validity.badInput;

/** Whether `form` holds a date nobody finished typing. */
export function hasHalfTypedDate(form: HTMLFormElement): boolean {
  return [...form.elements].some(isHalfTyped);
}

/**
 * The changes a form of `MetadataValueInput`s holds, or an error per field. Each input must be
 * named by its field id, to find the dates that are half typed.
 */
export function readMetadataForm(
  form: HTMLFormElement,
  fields: readonly MetadataField[],
  drafts: MetadataDrafts,
  lng: string,
  t: TFunction,
  maxTextChars?: number,
): { values: DocumentMetadataValueInput[]; errors: Record<string, string> } {
  const values: DocumentMetadataValueInput[] = [];
  const errors: Record<string, string> = {};
  for (const field of fields) {
    const halfTyped = isHalfTyped(form.elements.namedItem(field.id));
    if (!halfTyped && drafts[field.id] === undefined) continue;
    const result = halfTyped
      ? invalidDate(t)
      : draftToValue(field, drafts[field.id], lng, t, maxTextChars);
    if (result.ok === false) errors[field.id] = result.error;
    else values.push({ field_id: field.id, value: result.value });
  }
  return { values, errors };
}

/** Focuses the first of `fields` with an error in `form`; false when there is none. */
export function focusFirstInvalid(
  form: HTMLFormElement,
  fields: readonly Pick<MetadataField, 'id'>[],
  errors: Record<string, string>,
): boolean {
  const invalid = fields.find(({ id }) => errors[id]);
  if (!invalid) return false;
  const named = form.elements.namedItem(invalid.id);
  // A `Select` puts its name on a native select nobody sees; people use the button next to it.
  const control =
    named instanceof HTMLSelectElement
      ? named.closest('[data-rac]')?.querySelector('button')
      : (named as HTMLElement | null);
  control?.focus();
  return true;
}
