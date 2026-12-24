import { createInstance, type TFunction } from 'i18next';
import { beforeAll, describe, expect, test } from 'vitest';
import de from '../../../../public/locales/de/translation.json';
import en from '../../../../public/locales/en/translation.json';
import type { MetadataCondition, MetadataField } from '../../../types/generated';
import { MAX_METADATA_CONDITION_CHARS, MAX_METADATA_CONDITIONS } from '../../metadata/limits';
import { distinctFieldLabels } from '../../metadata/metadataData';
import {
  UNREADABLE_CONDITION,
  addConditions,
  describeConditions,
  groupConditions,
  parseConditions,
} from '../metadataFilter';
import { FIELDS, metadataField } from './serviceMocks';

const id = FIELDS.supplier.id;
const parse = (items: unknown) => parseConditions(JSON.stringify(items));
const condition = (
  field: MetadataField,
  op: MetadataCondition['op'],
  value?: MetadataCondition['value'],
): MetadataCondition =>
  value === undefined ? { field_id: field.id, op } : { field_id: field.id, op, value };

describe('conditions in the URL', () => {
  test.each([
    ['eq', 'EUR'],
    ['eq', -12.5],
    ['ne', false],
    ['contains', '%_'],
    ['contains', 'ñ'.repeat(MAX_METADATA_CONDITION_CHARS)],
    ['gte', 0],
    ['lte', '2026-09-30'],
    ['gte', '0001-01-01'],
    ['empty', undefined],
  ])('%s %s is kept', (op, value) => {
    expect(parse([{ field_id: id, op, value }])).toEqual(
      value === undefined ? [{ field_id: id, op }] : [{ field_id: id, op, value }],
    );
  });

  test.each([
    ['eq', undefined],
    ['eq', ''],
    ['eq', '  '],
    ['eq', 'a\0'],
    ['eq', '\ud800'],
    ['eq', []],
    ['ne', {}],
    ['contains', 'x'.repeat(MAX_METADATA_CONDITION_CHARS + 1)],
    ['contains', 12],
    ['gte', 'soon'],
    ['gte', '2026-9-1'],
    ['gte', '2026-02-30'],
    ['lte', '0000-01-01'],
    ['lte', true],
    ['empty', 'ACME'],
    ['like', 'a'],
  ])(
    '%s %s would be refused by the API, so a filter that matches nothing replaces it',
    (op, value) => {
      const good = { field_id: FIELDS.paid.id, op: 'empty' };
      expect(parse([good, { field_id: id, op, value }])).toEqual([UNREADABLE_CONDITION, good]);
    },
  );

  test('unknown keys, bad ids and anything that is not a list match nothing', () => {
    for (const items of [
      [{ field_id: 'currency', op: 'empty' }],
      [{ field_id: id, op: 'eq', value: 'a', values: ['a'] }],
      [null, 1, 'a', []],
      { field_id: id, op: 'empty' },
      null,
    ]) {
      expect(parse(items)).toEqual([UNREADABLE_CONDITION]);
    }
    // JSON has no such number; it would come back as null.
    const tooLarge = `[{"field_id":"${id}","op":"gte","value":1e999}]`;
    for (const text of ['', '[{', tooLarge]) {
      expect(parseConditions(text)).toEqual([UNREADABLE_CONDITION]);
    }
    expect(parseConditions(null)).toEqual([]);
    expect(parse([])).toEqual([]);
  });

  test('an 11th condition is lost, so the rest must not match on their own', () => {
    const many = Array.from({ length: MAX_METADATA_CONDITIONS + 1 }, (_, i) => ({
      field_id: id,
      op: 'contains',
      value: `v${i}`,
    }));
    expect(parse(many.slice(1))).toEqual(many.slice(1));
    expect(parse(many)).toEqual([
      UNREADABLE_CONDITION,
      ...many.slice(0, MAX_METADATA_CONDITIONS - 1),
    ]);
  });

  test('repeats lose nothing, and the stand-in appears once when the link is saved again', () => {
    const good = { field_id: id, op: 'contains', value: 'ACME' };
    expect(parse(Array(11).fill(good))).toEqual([good]);
    expect(parse([UNREADABLE_CONDITION, good])).toEqual([UNREADABLE_CONDITION, good]);
    expect(parse([good, UNREADABLE_CONDITION, 'x'])).toEqual([UNREADABLE_CONDITION, good]);
  });
});

describe('adding a condition', () => {
  const { currency, amount, dated, supplier } = FIELDS;

  test('replaces what can no longer hold for the field, and leaves other fields alone', () => {
    const other = condition(supplier, 'contains', 'ACME');
    const isUsd = condition(currency, 'eq', 'USD');
    for (const earlier of [
      condition(currency, 'eq', 'EUR'),
      condition(currency, 'ne', 'EUR'),
      condition(currency, 'empty'),
    ]) {
      expect(addConditions([earlier, other], [isUsd])).toEqual([other, isUsd]);
    }
  });

  test('a new end keeps the other end, unless they would cross', () => {
    const [from1, to5] = [condition(amount, 'gte', 1), condition(amount, 'lte', 5)];
    const from = (value: number) => condition(amount, 'gte', value);
    const to = (value: number) => condition(amount, 'lte', value);
    expect(addConditions([from1, to5], [from(3)])).toEqual([to5, from(3)]);
    expect(addConditions([from1], [to(1)])).toEqual([from1, to(1)]);
    expect(addConditions([from1, to5], [from(6)])).toEqual([from(6)]);
    expect(addConditions([from1, to5], [to(0)])).toEqual([to(0)]);
    expect(addConditions([from1, to5], [from(2), to(9)])).toEqual([from(2), to(9)]);
    const until = condition(dated, 'lte', '2026-09-30');
    const since = condition(dated, 'gte', '2026-07-01');
    expect(addConditions([until], [since])).toEqual([until, since]);
    expect(addConditions([condition(amount, 'eq', 3)], [from(1)])).toEqual([from(1)]);
  });

  test('"contains" and "is not" add up, without repeating one', () => {
    const notEur = condition(currency, 'ne', 'EUR');
    const notUsd = condition(currency, 'ne', 'USD');
    expect(addConditions([notEur], [notUsd])).toEqual([notEur, notUsd]);
    expect(addConditions([notEur, notUsd], [notEur])).toEqual([notUsd, notEur]);
  });
});

describe('conditions in words', () => {
  const { supplier, amount, dated, currency, paid } = FIELDS;
  const fields = Object.values(FIELDS);
  let say: (lng: string, ...conditions: MetadataCondition[]) => string[];

  beforeAll(async () => {
    const i18n = createInstance();
    await i18n.init({
      lng: 'en',
      resources: { en: { translation: en }, de: { translation: de } },
      interpolation: { escapeValue: false },
    });
    say = (lng, ...conditions) =>
      groupConditions(conditions).map((group) =>
        describeConditions(
          group,
          fields,
          distinctFieldLabels(fields, []),
          lng,
          i18n.getFixedT(lng) as TFunction,
        ),
      );
  });

  test('each comparison reads as a phrase, in the language of the page', () => {
    expect(
      say(
        'en',
        condition(supplier, 'contains', 'ACME & Söhne'),
        condition(amount, 'gte', 1000),
        condition(currency, 'eq', 'EUR'),
        condition(currency, 'ne', 'USD'),
        condition(paid, 'ne', true),
        condition(paid, 'eq', false),
        condition(dated, 'empty'),
      ),
    ).toEqual([
      'Supplier contains ACME & Söhne',
      'Amount from 1,000',
      'Currency: EUR',
      'Currency is not USD',
      'Paid: No or not set',
      'Paid: No',
      'Dated has no value',
    ]);
    expect(say('en', UNREADABLE_CONDITION)).toEqual(['Unreadable filter']);
    expect(say('de', condition(amount, 'lte', 1234.5), condition(paid, 'ne', true))).toEqual([
      'Amount bis 1.234,5',
      'Paid: Nein oder nicht gesetzt',
    ]);
  });

  test('both ends of a range are one entry, in either order', () => {
    const range = [condition(amount, 'gte', 1000), condition(amount, 'lte', 5000)];
    expect(say('en', ...range)).toEqual(['Amount 1,000 to 5,000']);
    expect(say('en', ...range.reverse())).toEqual(['Amount 1,000 to 5,000']);
    expect(say('de', ...range)).toEqual(['Amount 1.000 bis 5.000']);
    expect(
      say('en', condition(dated, 'gte', '2026-07-01'), condition(dated, 'lte', '2026-09-30')),
    ).toEqual(['Dated Jul 01, 2026 to Sep 30, 2026']);
    expect(say('en', condition(amount, 'gte', 7), condition(amount, 'lte', 7))).toEqual([
      'Amount: 7',
    ]);
  });

  test('ends of different fields or kinds stay apart', () => {
    expect(
      say('en', condition(amount, 'gte', 1), condition(dated, 'lte', '2026-09-30')),
    ).toHaveLength(2);
    expect(
      say('en', condition(amount, 'gte', 1), condition(amount, 'lte', '2026-09-30')),
    ).toHaveLength(2);
  });

  test('a field that is gone, or has another type, shows the value as it is', () => {
    const gone = metadataField('99999999-9999-4999-8999-999999999999', 'Gone', 'number');
    expect(say('en', condition(gone, 'gte', 1000), condition(gone, 'lte', 5000))).toEqual([
      'Unknown field 1000 to 5000',
    ]);
    expect(say('en', condition(gone, 'ne', true))).toEqual(['Unknown field is not true']);
    expect(say('en', condition(amount, 'eq', 'abc'))).toEqual(['Amount: abc']);
  });
});
