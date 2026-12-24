import { describe, expect, it } from 'vitest';
import i18n from 'i18next';
import type { MetadataFieldType } from '../../../types/generated';
import { draftToValue, valueToDraft } from '../draft';

const read = (field_type: MetadataFieldType, raw: string, lng = 'en') =>
  draftToValue({ field_type }, raw, lng, i18n.t);

describe('draftToValue', () => {
  it('turns draft text into the JSON value of the field type', () => {
    expect(read('number', '1.234,56')).toEqual({ ok: true, value: 1234.56 });
    expect(read('date', '2026-02-28')).toEqual({ ok: true, value: '2026-02-28' });
    expect(read('boolean', 'false')).toEqual({ ok: true, value: false });
    expect(read('select', ' EUR ')).toEqual({ ok: true, value: ' EUR ' });
    expect(read('text', '  ACME ')).toEqual({ ok: true, value: '  ACME ' });
  });

  it('reads blank text as clearing the field', () => {
    for (const type of ['text', 'number', 'date', 'boolean', 'select'] as const) {
      expect(read(type, '  ')).toEqual({ ok: true, value: null });
    }
  });

  it('offers both readings of an ambiguous number, each accepted when typed', () => {
    const result = read('number', '1.234', 'de');
    expect(result).toEqual({
      ok: false,
      error: '“1.234” can be read two ways. Enter 1234 or 1,2340.',
    });
    expect(read('number', '1234')).toEqual({ ok: true, value: 1234 });
    expect(read('number', '1,2340')).toEqual({ ok: true, value: 1.234 });
  });

  it('says why other numbers are refused', () => {
    expect(read('number', '12abc', 'de')).toEqual({
      ok: false,
      error: 'Enter a number, for example 1234,56.',
    });
    expect(read('number', '1234567890123456')).toEqual({
      ok: false,
      error: 'Numbers can have at most 15 digits.',
    });
  });

  it.each(['0999-12-31', '0026-05-01', '12026-01-01', '2026-02-30', '2026-5-1', 'soon'])(
    'refuses the date %s',
    (raw) => {
      expect(read('date', raw)).toMatchObject({ ok: false });
    },
  );

  it('refuses text the server would refuse, counting characters as it does', () => {
    expect(read('text', '😀'.repeat(2000))).toMatchObject({ ok: true });
    expect(read('text', 'a'.repeat(2001))).toEqual({
      ok: false,
      error: 'Use at most 2000 characters.',
    });
    expect(read('boolean', 'maybe')).toMatchObject({ ok: false });
  });
});

describe('valueToDraft', () => {
  it('shows stored values as they would be typed', () => {
    expect(valueToDraft(1234.56, 'de')).toBe('1234,56');
    expect(valueToDraft(false, 'en')).toBe('false');
    expect(valueToDraft('2026-12-23', 'en')).toBe('2026-12-23');
    expect(valueToDraft(null, 'en')).toBe('');
    expect(valueToDraft(undefined, 'en')).toBe('');
  });
});
