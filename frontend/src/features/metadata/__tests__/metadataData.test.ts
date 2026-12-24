import { describe, expect, it } from 'vitest';
import type { MetadataField } from '../../../types/generated';
import {
  distinctFieldLabels,
  fieldTypeLabel,
  metadataErrorMessage,
  metadataFieldLabel,
  metadataValueLabel,
  parseOptionsText,
} from '../metadataData';

const t = ((key: string, fallback?: string) => fallback ?? key) as never;

describe('metadataData', () => {
  it('parses select options one per line, trimming blank lines', () => {
    expect(parseOptionsText(' EUR \n\n USD\n')).toEqual(['EUR', 'USD']);
    expect(parseOptionsText('   ')).toEqual([]);
  });

  it('falls back to readable field type names', () => {
    expect(fieldTypeLabel(t, 'text')).toBe('Text');
    expect(fieldTypeLabel(t, 'number')).toBe('Number');
    expect(fieldTypeLabel(t, 'date')).toBe('Date');
    expect(fieldTypeLabel(t, 'boolean')).toBe('Yes / No');
    expect(fieldTypeLabel(t, 'select')).toBe('Select');
  });

  it('maps known metadata error codes to messages and otherwise uses the server message', () => {
    const duplicate = {
      response: {
        status: 409,
        data: { error: 'server text', code: 'METADATA_DUPLICATE_FIELD_NAME' },
      },
    };
    expect(metadataErrorMessage(duplicate, t, 'fallback')).toBe(
      'A metadata field with this name already exists',
    );
    const other = { response: { status: 400, data: { error: 'Bad value', code: 'OTHER' } } };
    expect(metadataErrorMessage(other, t, 'fallback')).toBe('Bad value');
    expect(metadataErrorMessage(new Error('network'), t, 'fallback')).toBe('fallback');
    expect(metadataErrorMessage({}, t, 'fallback')).toBe('fallback');
  });

  it('adds the label name only to fields that share a name', () => {
    const field = (id: string, name: string, label_id: string | null) =>
      ({ id, name, label_id }) as MetadataField;
    const labels = distinctFieldLabels(
      [field('a', 'Amount', null), field('b', 'amount', 'l1'), field('c', 'Paid', 'l1')],
      [{ id: 'l1', name: 'Invoice' }],
    );
    expect([...labels.values()]).toEqual(['Amount', 'amount (Invoice)', 'Paid']);
    expect(metadataFieldLabel('Amount', 'Invoice')).toBe('Amount (Invoice)');
    expect(metadataFieldLabel('Amount', null)).toBe('Amount');
  });

  it('writes values for reading in the given language', () => {
    expect(metadataValueLabel({ field_type: 'number' }, 1234.5, 'de', t)).toBe('1234,5');
    expect(metadataValueLabel({ field_type: 'date' }, '2026-12-23', 'en', t)).toBe('Dec 23, 2026');
    expect(metadataValueLabel({ field_type: 'boolean' }, true, 'en', t)).toBe('Yes');
    expect(metadataValueLabel({ field_type: 'boolean' }, 'false', 'en', t)).toBe('No');
    expect(metadataValueLabel({ field_type: 'select' }, 'EUR', 'en', t)).toBe('EUR');
  });
});
