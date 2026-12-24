import { describe, expect, it } from 'vitest';
import { fieldTypeLabel, metadataErrorMessage, parseOptionsText } from '../metadataData';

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
});
