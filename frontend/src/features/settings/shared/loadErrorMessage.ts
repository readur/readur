import axios from 'axios';
import { ErrorCodes, ErrorHelper } from '../../../services/errors';

export interface LoadErrorMessages {
  sessionExpired: string;
  permissionDenied: string;
  server: string;
  network: string;
  /** Used when the error itself says nothing. */
  fallback: string;
}

/** The message to show when a settings list could not be loaded. */
export function loadErrorMessage(error: unknown, messages: LoadErrorMessages): string {
  const { code, category, message } = ErrorHelper.formatErrorForDisplay(error);
  if (code === ErrorCodes.USER_SESSION_EXPIRED || code === ErrorCodes.USER_TOKEN_EXPIRED) {
    return messages.sessionExpired;
  }
  if (code === ErrorCodes.USER_PERMISSION_DENIED) return messages.permissionDenied;
  if (category === 'server') return messages.server;
  const unreachable = axios.isAxiosError(error) && !error.response;
  if (category === 'network' || unreachable) return messages.network;
  return message || messages.fallback;
}
