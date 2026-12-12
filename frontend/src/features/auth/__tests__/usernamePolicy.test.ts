import { describe, expect, it } from 'vitest';
import { isValidUsername } from '../usernamePolicy';

describe('isValidUsername', () => {
  it.each(['alice', 'jon.fuller-1@x', 'a_b', 'a'.repeat(64)])('accepts %s', (name) => {
    expect(isValidUsername(name)).toBe(true);
  });

  it.each(['', 'a'.repeat(65), '.hidden', 'a..b', 'a b', 'jörg', 'аdmin', '../etc', '/abs'])(
    'rejects %j',
    (name) => {
      expect(isValidUsername(name)).toBe(false);
    },
  );
});
