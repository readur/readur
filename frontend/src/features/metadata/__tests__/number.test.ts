import { describe, expect, it } from 'vitest';
import { formatDecimal, formatGrouped, parseDecimal } from '../number';

describe('parseDecimal', () => {
  it.each([
    ['12.5', 12.5],
    ['12,5', 12.5],
    ['1234,56', 1234.56],
    ['1.234,56', 1234.56],
    ['1,234.56', 1234.56],
    ['1.234.567,89', 1234567.89],
    ['1.234.567', 1234567],
    ['1 234,56', 1234.56],
    ['1\u00a0234,56', 1234.56],
    ['1\u202f234,56', 1234.56],
    ['1 234 567', 1234567],
    ['1.234,567', 1234.567],
    ['-3', -3],
    ['\u22123', -3],
    ['0,125', 0.125],
    ['0.125', 0.125],
    [',5', 0.5],
    ['007', 7],
    [' 42 ', 42],
    ['123456789012345', 123456789012345],
    // What the form suggests for the ambiguous 123456789012,345.
    ['123456789012,3450', 123456789012.345],
    // Too long to be a whole number, so it has one reading.
    ['1234567890123,450', 1234567890123.45],
  ])('reads %j as %d', (raw, value) => {
    expect(parseDecimal(raw)).toEqual({ ok: true, value });
  });

  it.each([
    ['1.234', 1234, 1.234],
    ['1,234', 1234, 1.234],
    ['-12,500', -12500, -12.5],
  ])('refuses %j, which has two readings', (raw, whole, decimal) => {
    expect(parseDecimal(raw)).toEqual({
      ok: false,
      reason: 'ambiguous',
      readings: { whole, decimal },
    });
  });

  it.each(['12abc', '1e5', '1.23,4', '1.234,567.89', '1.2.3', '12 34', '12,', '-', '1-2', '0x1F'])(
    'refuses %j',
    (raw) => {
      expect(parseDecimal(raw)).toEqual({ ok: false, reason: 'notANumber' });
    },
  );

  it('refuses more digits than a number can hold', () => {
    for (const raw of ['1234567890123456', '12345678901234,56', '1234567890123456.789']) {
      expect(parseDecimal(raw)).toEqual({ ok: false, reason: 'tooManyDigits' });
    }
  });
});

describe('formatDecimal', () => {
  it('uses the language separator, never groups, and can be read back', () => {
    expect(formatDecimal(1234567.89, 'en')).toBe('1234567.89');
    for (const lng of ['de', 'es', 'fr']) {
      expect(formatDecimal(1234567.89, lng)).toBe('1234567,89');
    }
    expect(formatDecimal(0.1, 'en')).toBe('0.1');
    expect(formatDecimal(-3, 'de')).toBe('-3');
  });

  it('shows every digit, also of tiny numbers', () => {
    expect(formatDecimal(1e-21, 'en')).toBe('0.000000000000000000001');
    expect(formatGrouped(1e-21, 'en')).toBe('0.000000000000000000001');
    for (const value of [0.1, 0.1 + 0.2, 4.35, 123456789012.345, 999999999999999, 5e-324]) {
      expect(Number(formatDecimal(value, 'en'))).toBe(value);
    }
  });
});
