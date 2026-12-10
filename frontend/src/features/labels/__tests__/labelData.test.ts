import { describe, expect, test } from 'vitest';
import { LABEL_ICONS, labelIcon } from '../labelData';

describe('labelIcon', () => {
  test('finds every offered icon and the legacy user icon', () => {
    for (const { key, icon } of LABEL_ICONS) expect(labelIcon(key)).toBe(icon);
    expect(labelIcon('user')).not.toBeNull();
  });

  test.each(['constructor', '__proto__', 'toString', 'hasOwnProperty', 'unknown'])(
    'does not resolve %s to anything',
    (key) => {
      expect(labelIcon(key)).toBeNull();
    },
  );

  test('has no icon for a missing key', () => {
    expect(labelIcon(undefined)).toBeNull();
    expect(labelIcon('')).toBeNull();
  });
});
