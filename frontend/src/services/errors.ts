import axios, { AxiosError } from 'axios';
import type { ApiErrorBody } from '../types/generated';

/**
 * The body of every API error response (4xx and 5xx): `{ error, code, status }`.
 * See "Errors" in docs/api-reference.md.
 */
export type ApiErrorResponse = ApiErrorBody;

/** An axios error whose response carries the API error body. */
export interface AxiosErrorWithCode extends AxiosError {
  response?: AxiosError['response'] & {
    data: ApiErrorResponse;
  };
}

/**
 * The API error body carried by `data` (an axios `response.data`), or null when
 * `data` is not one (network failure, non-API response). `code` and `status`
 * fall back to '' and `fallbackStatus` for bodies that only carry `error`.
 */
export function parseApiError(data: unknown, fallbackStatus?: number): ApiErrorResponse | null {
  if (!data || typeof data !== 'object') return null;
  const { error, code, status } = data as Record<string, unknown>;
  if (typeof error !== 'string') return null;
  return {
    error,
    code: typeof code === 'string' ? code : '',
    status: typeof status === 'number' ? status : (fallbackStatus ?? 0),
  };
}

/** The server's `error` message from a failed API call, or null when there is none. */
export function apiErrorMessage(err: unknown): string | null {
  const response = (err as { response?: { data?: unknown; status?: number } } | null)?.response;
  const body = parseApiError(response?.data, response?.status);
  return body && body.error.trim() ? body.error : null;
}

// Error Code Constants
export const ErrorCodes = {
  // User Errors
  USER_NOT_FOUND: 'USER_NOT_FOUND',
  USER_NOT_FOUND_BY_ID: 'USER_NOT_FOUND_BY_ID',
  USER_DUPLICATE_USERNAME: 'USER_DUPLICATE_USERNAME',
  USER_DUPLICATE_EMAIL: 'USER_DUPLICATE_EMAIL',
  USER_INVALID_ROLE: 'USER_INVALID_ROLE',
  USER_PERMISSION_DENIED: 'USER_PERMISSION_DENIED',
  USER_INVALID_CREDENTIALS: 'USER_INVALID_CREDENTIALS',
  USER_ACCOUNT_DISABLED: 'USER_ACCOUNT_DISABLED',
  USER_INVALID_PASSWORD: 'USER_INVALID_PASSWORD',
  USER_INVALID_USERNAME: 'USER_INVALID_USERNAME',
  USER_INVALID_EMAIL: 'USER_INVALID_EMAIL',
  USER_DELETE_RESTRICTED: 'USER_DELETE_RESTRICTED',
  USER_OIDC_AUTH_FAILED: 'USER_OIDC_AUTH_FAILED',
  USER_AUTH_PROVIDER_NOT_CONFIGURED: 'USER_AUTH_PROVIDER_NOT_CONFIGURED',
  USER_TOKEN_EXPIRED: 'USER_TOKEN_EXPIRED',
  USER_INVALID_TOKEN: 'USER_INVALID_TOKEN',
  USER_SESSION_EXPIRED: 'USER_SESSION_EXPIRED',
  USER_INTERNAL_SERVER_ERROR: 'USER_INTERNAL_SERVER_ERROR',

  // Source Errors
  SOURCE_NOT_FOUND: 'SOURCE_NOT_FOUND',
  SOURCE_DUPLICATE_NAME: 'SOURCE_DUPLICATE_NAME',
  SOURCE_INVALID_NAME: 'SOURCE_INVALID_NAME',
  SOURCE_INVALID_PATH: 'SOURCE_INVALID_PATH',
  SOURCE_CONNECTION_FAILED: 'SOURCE_CONNECTION_FAILED',
  SOURCE_AUTH_FAILED: 'SOURCE_AUTH_FAILED',
  SOURCE_PERMISSION_DENIED: 'SOURCE_PERMISSION_DENIED',
  SOURCE_QUOTA_EXCEEDED: 'SOURCE_QUOTA_EXCEEDED',
  SOURCE_RATE_LIMIT_EXCEEDED: 'SOURCE_RATE_LIMIT_EXCEEDED',
  SOURCE_CONFIG_INVALID: 'SOURCE_CONFIG_INVALID',
  SOURCE_SYNC_IN_PROGRESS: 'SOURCE_SYNC_IN_PROGRESS',
  SOURCE_UNSUPPORTED_OPERATION: 'SOURCE_UNSUPPORTED_OPERATION',
  SOURCE_NETWORK_TIMEOUT: 'SOURCE_NETWORK_TIMEOUT',

  // Label Errors
  LABEL_NOT_FOUND: 'LABEL_NOT_FOUND',
  LABEL_DUPLICATE_NAME: 'LABEL_DUPLICATE_NAME',
  LABEL_INVALID_NAME: 'LABEL_INVALID_NAME',
  LABEL_INVALID_COLOR: 'LABEL_INVALID_COLOR',
  LABEL_IN_USE: 'LABEL_IN_USE',
  LABEL_MAX_LABELS_REACHED: 'LABEL_MAX_REACHED',

  // Document Metadata Errors
  METADATA_LABEL_NOT_FOUND: 'METADATA_LABEL_NOT_FOUND',
  METADATA_FIELD_NOT_FOUND: 'METADATA_FIELD_NOT_FOUND',
  METADATA_DOCUMENT_NOT_FOUND: 'METADATA_DOCUMENT_NOT_FOUND',
  METADATA_DUPLICATE_FIELD_NAME: 'METADATA_DUPLICATE_FIELD_NAME',
  METADATA_INVALID_FIELD_NAME: 'METADATA_INVALID_FIELD_NAME',
  METADATA_DESCRIPTION_TOO_LONG: 'METADATA_DESCRIPTION_TOO_LONG',
  METADATA_INVALID_OPTIONS: 'METADATA_INVALID_OPTIONS',
  METADATA_OPTION_IN_USE: 'METADATA_OPTION_IN_USE',
  METADATA_MAX_FIELDS_REACHED: 'METADATA_MAX_FIELDS_REACHED',
  METADATA_INVALID_VALUE: 'METADATA_INVALID_VALUE',
  METADATA_DUPLICATE_FIELD_VALUE: 'METADATA_DUPLICATE_FIELD_VALUE',
  METADATA_FIELD_NOT_APPLICABLE: 'METADATA_FIELD_NOT_APPLICABLE',
  METADATA_TOO_MANY_VALUES: 'METADATA_TOO_MANY_VALUES',
  METADATA_TOO_MANY_DOCUMENTS: 'METADATA_TOO_MANY_DOCUMENTS',
  METADATA_INTERNAL_ERROR: 'METADATA_INTERNAL_ERROR',

  // Settings Errors
  SETTINGS_INVALID_LANGUAGE: 'SETTINGS_INVALID_LANGUAGE',
  SETTINGS_VALUE_OUT_OF_RANGE: 'SETTINGS_VALUE_OUT_OF_RANGE',
  SETTINGS_INVALID_VALUE: 'SETTINGS_INVALID_VALUE',
  SETTINGS_INVALID_OCR_CONFIG: 'SETTINGS_INVALID_OCR_CONFIG',
  SETTINGS_CONFLICTING_SETTINGS: 'SETTINGS_CONFLICTING_SETTINGS',

  // Search Errors
  SEARCH_QUERY_TOO_SHORT: 'SEARCH_QUERY_TOO_SHORT',
  SEARCH_TOO_MANY_RESULTS: 'SEARCH_TOO_MANY_RESULTS',
  SEARCH_INDEX_UNAVAILABLE: 'SEARCH_INDEX_UNAVAILABLE',
  SEARCH_INVALID_PAGINATION: 'SEARCH_INVALID_PAGINATION',
  SEARCH_NO_RESULTS: 'SEARCH_NO_RESULTS',

  // Document Errors
  DOCUMENT_NOT_FOUND: 'DOCUMENT_NOT_FOUND',
  DOCUMENT_UPLOAD_FAILED: 'DOCUMENT_UPLOAD_FAILED',
  DOCUMENT_INVALID_FORMAT: 'DOCUMENT_INVALID_FORMAT',
  DOCUMENT_TOO_LARGE: 'DOCUMENT_TOO_LARGE',
  DOCUMENT_OCR_FAILED: 'DOCUMENT_OCR_FAILED',

  // OCR Errors
  OCR_NOT_INSTALLED: 'OCR_NOT_INSTALLED',
  OCR_LANG_MISSING: 'OCR_LANG_MISSING',
  OCR_OUT_OF_MEMORY: 'OCR_OUT_OF_MEMORY',
  OCR_CPU_UNSUPPORTED: 'OCR_CPU_UNSUPPORTED',
  OCR_IMAGE_TOO_LARGE: 'OCR_IMAGE_TOO_LARGE',
  OCR_INVALID_FORMAT: 'OCR_INVALID_FORMAT',
  OCR_TIMEOUT: 'OCR_TIMEOUT',
  OCR_PERMISSION_DENIED: 'OCR_PERMISSION_DENIED',
  OCR_INIT_FAILED: 'OCR_INIT_FAILED',
  OCR_LOW_CONFIDENCE: 'OCR_LOW_CONFIDENCE',
  OCR_NO_HW_ACCEL: 'OCR_NO_HW_ACCEL',
  OCR_IO_ERROR: 'OCR_IO_ERROR',
  OCR_UNKNOWN_ERROR: 'OCR_UNKNOWN_ERROR',
} as const;

export type ErrorCode = (typeof ErrorCodes)[keyof typeof ErrorCodes];

// Error Helper Functions
export const ErrorHelper = {
  /**
   * Extract error information from an axios error
   */
  getErrorInfo: (error: unknown): { message: string; code?: string; status?: number } => {
    if (axios.isAxiosError(error)) {
      const body = parseApiError(error.response?.data, error.response?.status);
      if (body) {
        return {
          message: body.error,
          code: body.code || undefined,
          status: body.status || error.response?.status,
        };
      }

      // No API error body (network failure, proxy page, ...)
      return {
        message: error.message || 'An error occurred',
        status: error.response?.status,
      };
    }

    // Handle non-axios errors
    if (error instanceof Error) {
      return { message: error.message };
    }

    return { message: 'An unknown error occurred' };
  },

  /**
   * Check if error is a specific error code
   */
  isErrorCode: (error: unknown, code: ErrorCode): boolean => {
    const errorInfo = ErrorHelper.getErrorInfo(error);
    return errorInfo.code === code;
  },

  /**
   * Get user-friendly error message with fallback
   */
  getUserMessage: (error: unknown, fallback?: string): string => {
    const errorInfo = ErrorHelper.getErrorInfo(error);
    if (errorInfo.message === 'An unknown error occurred' && fallback) {
      return fallback;
    }
    return errorInfo.message || fallback || 'An error occurred';
  },

  /**
   * Get suggested action based on error code
   */
  getSuggestedAction: (error: unknown): string | null => {
    const errorInfo = ErrorHelper.getErrorInfo(error);

    switch (errorInfo.code) {
      case ErrorCodes.USER_DUPLICATE_USERNAME:
        return 'Please choose a different username';
      case ErrorCodes.USER_DUPLICATE_EMAIL:
        return 'Please use a different email address';
      case ErrorCodes.USER_INVALID_PASSWORD:
        return 'Password must be at least 8 characters with uppercase, lowercase, and numbers';
      case ErrorCodes.USER_INVALID_CREDENTIALS:
        return 'Please check your username and password';
      case ErrorCodes.USER_SESSION_EXPIRED:
      case ErrorCodes.USER_TOKEN_EXPIRED:
        return 'Please login again';
      case ErrorCodes.USER_ACCOUNT_DISABLED:
        return 'Please contact an administrator';
      case ErrorCodes.SOURCE_CONNECTION_FAILED:
        return 'Check your network connection and server settings';
      case ErrorCodes.SOURCE_AUTH_FAILED:
        return 'Verify your credentials and try again';
      case ErrorCodes.SOURCE_CONFIG_INVALID:
        return 'Check your source configuration settings';
      case ErrorCodes.LABEL_DUPLICATE_NAME:
        return 'Please choose a different label name';
      case ErrorCodes.LABEL_INVALID_COLOR:
        return 'Use a valid hex color format like #0969da';
      case ErrorCodes.SEARCH_QUERY_TOO_SHORT:
        return 'Please enter at least 2 characters';
      case ErrorCodes.DOCUMENT_TOO_LARGE:
        return 'Please select a smaller file';
      case ErrorCodes.SETTINGS_INVALID_LANGUAGE:
        return 'Please select a valid language from the available options';
      case ErrorCodes.SETTINGS_VALUE_OUT_OF_RANGE:
        return 'Please enter a value within the allowed range';
      case ErrorCodes.SETTINGS_INVALID_OCR_CONFIG:
        return 'Please check your OCR configuration settings';
      case ErrorCodes.SETTINGS_CONFLICTING_SETTINGS:
        return 'Please resolve conflicting settings before saving';
      case ErrorCodes.OCR_NOT_INSTALLED:
        return 'Please install Tesseract OCR on the server';
      case ErrorCodes.OCR_LANG_MISSING:
        return 'Install the required language pack for OCR';
      case ErrorCodes.OCR_TIMEOUT:
        return 'Try reducing image size or quality';
      case ErrorCodes.OCR_IMAGE_TOO_LARGE:
        return 'Please resize the image to smaller dimensions';
      case ErrorCodes.OCR_OUT_OF_MEMORY:
        return 'Free up memory and try again';
      case ErrorCodes.OCR_LOW_CONFIDENCE:
        return 'Try improving image quality or clarity';
      default:
        return null;
    }
  },

  /**
   * Check if error should show retry option
   */
  shouldShowRetry: (error: unknown): boolean => {
    const errorInfo = ErrorHelper.getErrorInfo(error);

    const retryableCodes: ErrorCode[] = [
      ErrorCodes.SOURCE_CONNECTION_FAILED,
      ErrorCodes.SOURCE_NETWORK_TIMEOUT,
      ErrorCodes.SOURCE_RATE_LIMIT_EXCEEDED,
      ErrorCodes.SEARCH_INDEX_UNAVAILABLE,
      ErrorCodes.DOCUMENT_UPLOAD_FAILED,
      ErrorCodes.DOCUMENT_OCR_FAILED,
      ErrorCodes.OCR_TIMEOUT,
      ErrorCodes.OCR_OUT_OF_MEMORY,
      ErrorCodes.OCR_LOW_CONFIDENCE,
    ];

    return (
      (errorInfo.code && retryableCodes.includes(errorInfo.code as ErrorCode)) ||
      (errorInfo.status !== undefined && errorInfo.status >= 500)
    );
  },

  /**
   * Get error category for styling/icons
   */
  getErrorCategory: (error: unknown): 'auth' | 'validation' | 'network' | 'server' | 'unknown' => {
    const errorInfo = ErrorHelper.getErrorInfo(error);

    if (errorInfo.code?.startsWith('USER_')) {
      if (
        ['USER_INVALID_CREDENTIALS', 'USER_TOKEN_EXPIRED', 'USER_SESSION_EXPIRED'].includes(
          errorInfo.code,
        )
      ) {
        return 'auth';
      }
      if (
        [
          'USER_INVALID_PASSWORD',
          'USER_INVALID_EMAIL',
          'USER_INVALID_USERNAME',
          'USER_DUPLICATE_USERNAME',
          'USER_DUPLICATE_EMAIL',
        ].includes(errorInfo.code)
      ) {
        return 'validation';
      }
    }

    if (
      errorInfo.code?.includes('CONNECTION_FAILED') ||
      errorInfo.code?.includes('NETWORK_TIMEOUT')
    ) {
      return 'network';
    }

    if (errorInfo.code?.includes('INVALID') || errorInfo.code?.includes('OUT_OF_RANGE')) {
      return 'validation';
    }

    if (errorInfo.status === 503) {
      return 'network';
    }

    if (errorInfo.status && errorInfo.status >= 500) {
      return 'server';
    }

    if (errorInfo.status === 401 || errorInfo.status === 403) {
      return 'auth';
    }

    if (errorInfo.status === 400 || errorInfo.status === 422) {
      return 'validation';
    }

    return 'unknown';
  },

  /**
   * Get appropriate error icon based on category
   */
  getErrorIcon: (error: unknown): string => {
    const category = ErrorHelper.getErrorCategory(error);

    switch (category) {
      case 'auth':
        return '🔒';
      case 'validation':
        return '⚠️';
      case 'network':
        return '🌐';
      case 'server':
        return '🔧';
      default:
        return '❌';
    }
  },

  /**
   * Format error for display in UI components
   */
  formatErrorForDisplay: (error: unknown, includeActions?: boolean) => {
    const errorInfo = ErrorHelper.getErrorInfo(error);
    const suggestedAction = ErrorHelper.getSuggestedAction(error);
    const shouldRetry = ErrorHelper.shouldShowRetry(error);
    const category = ErrorHelper.getErrorCategory(error);
    const icon = ErrorHelper.getErrorIcon(error);

    return {
      message: errorInfo.message,
      code: errorInfo.code,
      status: errorInfo.status,
      suggestedAction: includeActions ? suggestedAction : null,
      shouldShowRetry: includeActions ? shouldRetry : false,
      category,
      icon,
      severity: category === 'validation' ? 'warning' : category === 'auth' ? 'info' : 'error',
    };
  },

  /**
   * Handle specific error codes with custom logic
   */
  handleSpecificError: (error: unknown, onRetry?: () => void, onLogin?: () => void) => {
    const errorInfo = ErrorHelper.getErrorInfo(error);

    switch (errorInfo.code) {
      case ErrorCodes.USER_SESSION_EXPIRED:
      case ErrorCodes.USER_TOKEN_EXPIRED:
        if (onLogin) {
          onLogin();
          return true; // Handled
        }
        break;

      case ErrorCodes.SOURCE_CONNECTION_FAILED:
      case ErrorCodes.SOURCE_NETWORK_TIMEOUT:
        if (onRetry && ErrorHelper.shouldShowRetry(error)) {
          // Could automatically retry after a delay
          setTimeout(onRetry, 2000);
          return true; // Handled
        }
        break;
    }

    return false; // Not handled
  },
};
