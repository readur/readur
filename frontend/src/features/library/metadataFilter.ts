import type { TFunction } from 'i18next';
import type { MetadataCondition, MetadataField } from '../../types/generated';
import type { JsonValue } from '../../types/generated/serde_json/JsonValue';
import { isIsoDate } from '../metadata/draft';
import { MAX_METADATA_CONDITION_CHARS, MAX_METADATA_CONDITIONS } from '../metadata/limits';
import { metadataValueLabel } from '../metadata/metadataData';
import { formatGrouped } from '../metadata/number';

const UUID = /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i;
/** NUL, and halves of a surrogate pair, which the API's JSON reader refuses. */
const UNREADABLE = /[\0\p{Surrogate}]/u;

const isText = (value: unknown) =>
  typeof value === 'string' &&
  value.trim() !== '' &&
  [...value].length <= MAX_METADATA_CONDITION_CHARS &&
  !UNREADABLE.test(value);

/** Whether the API accepts `value` with `op`. */
function isOperand(op: unknown, value: unknown): boolean {
  switch (op) {
    case 'empty':
      return value === undefined || value === null;
    case 'contains':
      return isText(value);
    case 'eq':
    case 'ne':
      return isText(value) || Number.isFinite(value) || typeof value === 'boolean';
    case 'gte':
    case 'lte':
      return Number.isFinite(value) || (typeof value === 'string' && isIsoDate(value));
    default:
      return false;
  }
}

function toCondition(item: unknown): MetadataCondition[] {
  if (typeof item !== 'object' || item === null) return [];
  const { field_id, op, value, ...others } = item as Record<string, unknown>;
  if (typeof field_id !== 'string' || !UUID.test(field_id)) return [];
  if (!isOperand(op, value) || Object.keys(others).length > 0) return [];
  const condition = { field_id: field_id.toLowerCase(), op } as MetadataCondition;
  return [op === 'empty' ? condition : { ...condition, value: value as JsonValue }];
}

/** Stands for conditions that could not be read. No field has this id, so it matches nothing. */
export const UNREADABLE_CONDITION: MetadataCondition = {
  field_id: '00000000-0000-0000-0000-000000000000',
  op: 'empty',
};

/**
 * The conditions in a URL. A link that is damaged or asks for too much must not show more documents
 * than it was made for, so whatever the API would refuse is replaced by `UNREADABLE_CONDITION`,
 * which people can see and remove.
 */
export function parseConditions(text: string | null): MetadataCondition[] {
  if (text === null) return [];
  let items: unknown;
  try {
    items = JSON.parse(text);
  } catch {
    return [UNREADABLE_CONDITION];
  }
  if (!Array.isArray(items)) return [UNREADABLE_CONDITION];
  const readable = withoutRepeats(items.flatMap(toCondition));
  const isComplete =
    items.every((item) => toCondition(item).length > 0) &&
    readable.length <= MAX_METADATA_CONDITIONS;
  if (isComplete) return readable;
  return withoutRepeats([UNREADABLE_CONDITION, ...readable]).slice(0, MAX_METADATA_CONDITIONS);
}

function withoutRepeats(conditions: readonly MetadataCondition[]): MetadataCondition[] {
  return [...new Map(conditions.map((c) => [JSON.stringify(c), c])).values()];
}

/**
 * `current` with a new choice for one field. A document has one value per field, so the choice
 * replaces the earlier ones it cannot hold together with: several "contains" or several "is not"
 * add up, and a new end of a range keeps the other end unless they would cross.
 */
export function addConditions(
  current: readonly MetadataCondition[],
  added: readonly MetadataCondition[],
): MetadataCondition[] {
  const [{ field_id, op, value }] = added;
  const holdsWithAdded = (c: MetadataCondition) => {
    if (op === 'contains' || op === 'ne') return c.op === op && c.value !== value;
    if (added.length > 1 || typeof c.value !== typeof value) return false;
    if (op === 'gte') return c.op === 'lte' && value <= c.value;
    return op === 'lte' && c.op === 'gte' && c.value <= value;
  };
  return [...current.filter((c) => c.field_id !== field_id || holdsWithAdded(c)), ...added];
}

/** The conditions as people see them: the two ends of a range are one entry. */
export function groupConditions(conditions: readonly MetadataCondition[]): MetadataCondition[][] {
  const groups: MetadataCondition[][] = [];
  for (const condition of conditions) {
    const { field_id, op, value } = condition;
    const otherEnd = op === 'gte' ? 'lte' : op === 'lte' ? 'gte' : null;
    const half = groups.find(
      ([first, second]) =>
        !second &&
        first.op === otherEnd &&
        first.field_id === field_id &&
        typeof first.value === typeof value,
    );
    if (half) half.push(condition);
    else groups.push([condition]);
  }
  return groups;
}

/** A condition's value for reading, or as it is when the field is gone or has another type. */
function conditionValueLabel(
  field: MetadataField | undefined,
  value: JsonValue | undefined,
  lng: string,
  t: TFunction,
): string {
  const type = field?.field_type;
  if (type === 'number' && typeof value === 'number') return formatGrouped(value, lng);
  const suits =
    (type === 'boolean' && typeof value === 'boolean') ||
    (type === 'date' && typeof value === 'string' && isIsoDate(value));
  return suits ? metadataValueLabel(field, value, lng, t) : String(value);
}

/**
 * One entry of `groupConditions` in words, such as "Amount 1,000 to 5,000". `fields` is undefined
 * until they are loaded; after that, a field that is not among them was deleted or is not the user's.
 */
export function describeConditions(
  group: readonly MetadataCondition[],
  fields: readonly MetadataField[] | undefined,
  names: ReadonlyMap<string, string>,
  lng: string,
  t: TFunction,
): string {
  const [first] = group;
  if (first.field_id === UNREADABLE_CONDITION.field_id) {
    return t('library.filters.condition.unreadable', 'Unreadable filter');
  }
  const known = fields?.find((f) => f.id === first.field_id);
  const field =
    names.get(first.field_id) ??
    (fields ? t('library.filters.condition.unknownField', 'Unknown field') : '…');
  const show = (condition: MetadataCondition) =>
    conditionValueLabel(known, condition.value, lng, t);
  const value = show(first);
  const isDate = typeof first.value === 'string';

  const is = () =>
    t('library.filters.condition.is', { field, value, defaultValue: '{{field}}: {{value}}' });
  if (group.length === 2) {
    if (group[0].value === group[1].value) return is();
    const range = {
      field,
      from: show(group.find((c) => c.op === 'gte')),
      to: show(group.find((c) => c.op === 'lte')),
      defaultValue: '{{field}} {{from}} to {{to}}',
    };
    return isDate
      ? t('library.filters.condition.dateRange', range)
      : t('library.filters.condition.range', range);
  }
  switch (first.op) {
    case 'eq':
      return is();
    case 'ne':
      return known?.field_type === 'boolean' && first.value === true
        ? t('library.filters.condition.isNotYes', {
            field,
            defaultValue: '{{field}}: No or not set',
          })
        : t('library.filters.condition.isNot', {
            field,
            value,
            defaultValue: '{{field}} is not {{value}}',
          });
    case 'contains':
      return t('library.filters.condition.contains', {
        field,
        value,
        defaultValue: '{{field}} contains {{value}}',
      });
    case 'gte': {
      const options = { field, value, defaultValue: '{{field}} from {{value}}' };
      return isDate
        ? t('library.filters.condition.dateFrom', options)
        : t('library.filters.condition.from', options);
    }
    case 'lte': {
      const options = { field, value, defaultValue: '{{field}} up to {{value}}' };
      return isDate
        ? t('library.filters.condition.dateUpTo', options)
        : t('library.filters.condition.upTo', options);
    }
    case 'empty':
      return t('library.filters.condition.empty', {
        field,
        defaultValue: '{{field}} has no value',
      });
  }
}
