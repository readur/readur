import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { api, ErrorCodes, ErrorHelper, type ErrorCode } from '../../../services/api';
import type {
  CreateMetadataField,
  Label,
  MetadataField,
  UpdateMetadataField,
} from '../../../types/generated';

/** Labels and metadata fields, plus field create/update/delete (which throw on failure). */
export function useMetadataSettings() {
  const { t } = useTranslation();
  const [labels, setLabels] = useState<Label[]>([]);
  const [fields, setFields] = useState<MetadataField[]>([]);
  const [isLoading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const fetchAll = useCallback(async () => {
    try {
      setLoading(true);
      const [labelsResponse, fieldsResponse] = await Promise.all([
        api.get('/labels?include_counts=true'),
        api.get('/metadata/fields'),
      ]);
      if (
        labelsResponse.status === 200 &&
        Array.isArray(labelsResponse.data) &&
        fieldsResponse.status === 200 &&
        Array.isArray(fieldsResponse.data)
      ) {
        setLabels(labelsResponse.data as Label[]);
        setFields(fieldsResponse.data as MetadataField[]);
        setError(null);
      } else {
        setError(t('metadata.errors.invalidData', 'Received invalid data format from server'));
        setLabels([]);
        setFields([]);
      }
    } catch (err) {
      const info = ErrorHelper.formatErrorForDisplay(err, true);
      const is = (code: ErrorCode) => ErrorHelper.isErrorCode(err, code);
      if (is(ErrorCodes.USER_SESSION_EXPIRED) || is(ErrorCodes.USER_TOKEN_EXPIRED)) {
        setError(
          t('metadata.errors.sessionExpired', 'Your session expired. Please sign in again.'),
        );
      } else if (is(ErrorCodes.USER_PERMISSION_DENIED)) {
        setError(t('metadata.errors.permissionDenied', 'You do not have permission to do that.'));
      } else if (info.category === 'server') {
        setError(t('metadata.errors.server', 'Server error. Please try again later.'));
      } else if (info.category === 'network') {
        setError(
          t('metadata.errors.network', 'Could not reach the server. Check your connection.'),
        );
      } else {
        setError(
          info.message || t('metadata.errors.loadFailed', 'Failed to load document metadata'),
        );
      }
      setLabels([]);
      setFields([]);
    } finally {
      setLoading(false);
    }
  }, [t]);

  useEffect(() => {
    void fetchAll();
  }, [fetchAll]);

  const createField = async (data: CreateMetadataField) => {
    await api.post('/metadata/fields', data);
    await fetchAll();
  };

  const updateField = async (id: string, data: UpdateMetadataField) => {
    await api.put(`/metadata/fields/${id}`, data);
    await fetchAll();
  };

  const deleteField = async (id: string) => {
    await api.delete(`/metadata/fields/${id}`);
    await fetchAll();
  };

  return {
    labels,
    fields,
    isLoading,
    error,
    setError,
    createField,
    updateField,
    deleteField,
  };
}
