import type { TFunction } from 'i18next';

/** The server's username rule for new and renamed accounts (see `validate_account_username`). */
export const MAX_USERNAME_LENGTH = 64;
const USERNAME = /^[A-Za-z0-9_.@-]+$/;

/** Whether a new or renamed account's username satisfies the server rule. */
export function isValidUsername(name: string): boolean {
  return (
    name.length >= 1 &&
    name.length <= MAX_USERNAME_LENGTH &&
    USERNAME.test(name) &&
    !name.startsWith('.') &&
    !name.includes('..')
  );
}

/** A validation message for a new or renamed username, or null when the server would accept it. */
export function validateUsername(name: string, t: TFunction): string | null {
  if (isValidUsername(name)) return null;
  return t('register.errors.usernameInvalid', {
    max: MAX_USERNAME_LENGTH,
    defaultValue:
      "Use 1–{{max}} characters: letters A–Z, digits, '_', '-', '.' and '@', not starting with '.' or containing '..'.",
  });
}
