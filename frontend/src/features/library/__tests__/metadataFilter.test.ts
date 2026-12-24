import { createInstance, type TFunction } from 'i18next';
import { beforeAll, describe, expect, test } from 'vitest';
import de from '../../../../public/locales/de/translation.json';
import en from '../../../../public/locales/en/translation.json';
import type { MetadataCondition, MetadataField } from '../../../types/generated';
import { MAX_METADATA_CONDITION_CHARS, MAX_METADATA_CONDITIONS } from '../../metadata/limits';
import { distinctFieldLabels } from '../../metadata/metadataData';
import {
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
  ])('%s %s would be refused by the API, so it is dropped alone', (op, value) => {
    const good = { field_id: FIELDS.paid.id, op: 'empty' };
    expect(parse([{ field_id: id, op, value }, good])).toEqual([good]);
  });

  test('drops unknown keys, bad ids and anything that is not a list', () => {
    expect(parse([{ field_id: 'currency', op: 'empty' }])).toEqual([]);
    expect(parse([{ field_id: id, op: 'eq', value: 'a', values: ['a'] }])).toEqual([]);
    expect(parse([null, 1, 'a', []])).toEqual([]);
    expect(parse({ field_id: id, op: 'empty' })).toEqual([]);
    for (const text of [null, '', 'null', '[{']) expect(parseConditions(text)).toEqual([]);
    // JSON has no such number; it would come back as null.
    expect(parseConditions(`[{"field_id":"${id}","op":"gte","value":1e999}]`)).toEqual([]);
  });

  test('keeps at most ten conditions, each once', () => {
    const many = Array.from({ length: MAX_METADATA_CONDITIONS + 1 }, (_, i) => ({
      field_id: id,
      op: 'contains',
      value: `v${i}`,
    }));
    expect(parse(many)).toEqual(many.slice(0, MAX_METADATA_CONDITIONS));
    expect(parse([many[0], many[0]])).toEqual([many[0]]);
  });
});

describe('adding a condition', () => {
  const { currency, amount, supplier } = FIELDS;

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
    const range = [condition(amount, 'gte', 1), condition(amount, 'lte', 5)];
    expect(addConditions(range, [condition(amount, 'gte', 3)])).toEqual([
      condition(amount, 'gte', 3),
    ]);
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
    expect(say('de', condition(amount, 'lte', 1234.5), condition(paid, 'ne', true))).toEqual([
      'Amount bis 1.234,5',
      'Paid: Nein oder nicht festgelegt',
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
      '… 1000 to 5000',
    ]);
    expect(say('en', condition(gone, 'ne', true))).toEqual(['… is not true']);
    expect(say('en', condition(amount, 'eq', 'abc'))).toEqual(['Amount: abc']);
  });
});
