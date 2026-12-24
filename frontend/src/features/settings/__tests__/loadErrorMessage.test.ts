import { describe, expect, it } from 'vitest';
import { loadErrorMessage } from '../shared/loadErrorMessage';

const messages = {
  sessionExpired: 'session',
  permissionDenied: 'permission',
  server: 'server',
  network: 'network',
  fallback: 'fallback',
};
const response = (status: number, code = '', error = 'text from the API') => ({
  isAxiosError: true,
  message: `Request failed with status code ${status}`,
  response: { status, data: { error, code, status } },
});

describe('loadErrorMessage', () => {
  it.each([
    ['an expired session', response(401, 'USER_SESSION_EXPIRED'), 'session'],
    ['an expired token', response(401, 'USER_TOKEN_EXPIRED'), 'session'],
    ['a missing permission', response(403, 'USER_PERMISSION_DENIED'), 'permission'],
    ['a server error', response(500), 'server'],
    ['an unavailable server', response(503), 'network'],
    ['no response at all', { isAxiosError: true, message: 'Network Error' }, 'network'],
    ['any other API error', response(400), 'text from the API'],
    ['an error without a message', new Error(''), 'fallback'],
  ])('explains %s', (_, error, expected) => {
    expect(loadErrorMessage(error, messages)).toBe(expected);
  });
});
