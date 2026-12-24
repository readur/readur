export type DecimalResult =
  | { ok: true; value: number }
  /** One separator before three digits: `1.234` is 1234 to some readers and 1.234 to others. */
  | { ok: false; reason: 'ambiguous'; readings: { whole: number; decimal: number } }
  | { ok: false; reason: 'notANumber' | 'tooManyDigits' };

/** A double holds 15 decimal digits exactly; more would be saved as a different number. */
export const MAX_DIGITS = 15;

const SPACE = ' \\u00a0\\u202f';
const NUMBER_CHARS = new RegExp(`^([-+\\u2212]?)([\\d.,${SPACE}]*\\d)$`);
const PLAIN = /^\d*$/;
/** Thousands in threes, all with the same separator. */
const GROUPED = new RegExp(`^[1-9]\\d{0,2}(?=([.,${SPACE}]))(?:\\1\\d{3})+$`);

/**
 * Reads an amount the way invoices print it: `1234,56`, `1.234,56`, `1,234.56`, `1 234,56`. The
 * result does not depend on the interface language, because the document may be in another one;
 * text that has two readings is refused rather than guessed.
 */
export function parseDecimal(raw: string): DecimalResult {
  const match = NUMBER_CHARS.exec(raw.trim());
  if (!match) return { ok: false, reason: 'notANumber' };
  const sign = match[1] === '-' || match[1] === '\u2212' ? -1 : 1;
  const body = match[2];

  const separators = body.match(/[.,]/g) ?? [];
  const onlyGroups = separators.length > 1 && new Set(separators).size === 1;
  const split = separators.length === 0 || onlyGroups ? body.length : lastSeparator(body);
  const integer = body.slice(0, split);
  const fraction = body.slice(split + 1);
  if (!PLAIN.test(fraction) || !(PLAIN.test(integer) || GROUPED.test(integer))) {
    return { ok: false, reason: 'notANumber' };
  }

  const digits = integer.replace(/\D/g, '');
  const fits = (text: string) => text.replace(/^0+/, '').length <= MAX_DIGITS;
  // Zeros at the end of a fraction change nothing.
  if (!fits(digits + fraction.replace(/0+$/, ''))) {
    return { ok: false, reason: 'tooManyDigits' };
  }
  const value = sign * Number(`${digits || '0'}.${fraction || '0'}`);
  // Without the separator it must fit too, or there is only one reading.
  const couldBeWhole = PLAIN.test(integer) && Number(integer) > 0 && fits(digits + fraction);
  if (fraction.length === 3 && couldBeWhole) {
    const whole = sign * Number(digits + fraction);
    return { ok: false, reason: 'ambiguous', readings: { whole, decimal: value } };
  }
  return { ok: true, value };
}

const lastSeparator = (text: string) => Math.max(text.lastIndexOf('.'), text.lastIndexOf(','));

/**
 * Every digit of a double, however small it is: Intl rounds to three decimals by default, and a
 * limit in decimals would show a tiny number as 0.
 */
const ALL_DIGITS = { maximumSignificantDigits: 17 };

/** A number with the language's decimal separator and no grouping, so it can be typed back. */
export function formatDecimal(value: number, lng: string): string {
  return new Intl.NumberFormat(lng, { useGrouping: false, ...ALL_DIGITS }).format(value);
}

/** A number for reading only, with the language's thousands separators. */
export function formatGrouped(value: number, lng: string): string {
  return new Intl.NumberFormat(lng, ALL_DIGITS).format(value);
}
