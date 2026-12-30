import { useTranslation } from 'react-i18next';
import { api, ErrorCodes, ErrorHelper, labelService, type ErrorCode } from '../../../services/api';
import { useToast } from '../../../ui';
import { useLoader } from '../../intake/shared/useLoader';
import { notifyLabelsChanged, toLabelData, type LabelData, type LabelDraft } from '../../labels';
import { loadErrorMessage } from '../shared/loadErrorMessage';

export type LabelInput = LabelDraft;

/** Labels with usage counts, plus create, update and delete, which reject with display messages. */
export function useLabels() {
  const { t } = useTranslation();
  const toast = useToast();

  const loader = useLoader<LabelData[]>(async () => {
    try {
      const response = await labelService.list(true);
      if (!Array.isArray(response.data)) {
        throw new Error(
          t('settings.labels.invalidData', 'Received invalid data format from server'),
        );
      }
      if (response.status !== 200) {
        throw new Error(
          t(
            'settings.labels.unexpectedStatus',
            'Server returned unexpected response ({{status}})',
            { status: response.status },
          ),
        );
      }
      return response.data.map(toLabelData);
    } catch (err) {
      throw new Error(
        loadErrorMessage(err, {
          sessionExpired: t('labels.errors.sessionExpired'),
          permissionDenied: t('labels.errors.permissionDenied'),
          server: t('labels.errors.serverError'),
          network: t('labels.errors.networkError'),
          fallback: t('labels.errors.loadFailed'),
        }),
      );
    }
  }, []);

  const createError = (err: unknown, fallback: string): never => {
    const info = ErrorHelper.formatErrorForDisplay(err, true);
    const is = (code: ErrorCode) => ErrorHelper.isErrorCode(err, code);
    if (is(ErrorCodes.LABEL_DUPLICATE_NAME)) throw new Error(t('labels.errors.duplicateName'));
    if (is(ErrorCodes.LABEL_INVALID_NAME)) throw new Error(t('labels.errors.invalidName'));
    if (is(ErrorCodes.LABEL_INVALID_COLOR)) throw new Error(t('labels.errors.invalidColor'));
    if (is(ErrorCodes.LABEL_MAX_LABELS_REACHED))
      throw new Error(t('labels.errors.maxLabelsReached'));
    throw new Error(info.message || fallback);
  };

  const createLabel = async (data: LabelInput) => {
    try {
      await api.post('/labels', data);
    } catch (err) {
      return createError(err, t('settings.labels.createFailed', 'Failed to create label'));
    }
    notifyLabelsChanged();
    await loader.reload();
  };

  const createSharedLabel = async (data: LabelInput) => {
    try {
      await labelService.createShared(data);
    } catch (err) {
      return createError(
        err,
        t('settings.sharedLabels.createFailed', 'Could not create the label.'),
      );
    }
    notifyLabelsChanged();
    await loader.reload();
  };

  const updateLabel = async (id: string, data: LabelInput) => {
    try {
      await api.put(`/labels/${id}`, data);
    } catch (err) {
      const info = ErrorHelper.formatErrorForDisplay(err, true);
      const is = (code: ErrorCode) => ErrorHelper.isErrorCode(err, code);
      if (is(ErrorCodes.LABEL_NOT_FOUND)) throw new Error(t('labels.errors.notFound'));
      if (is(ErrorCodes.LABEL_DUPLICATE_NAME)) throw new Error(t('labels.errors.duplicateName'));
      if (is(ErrorCodes.LABEL_INVALID_NAME)) throw new Error(t('labels.errors.invalidName'));
      if (is(ErrorCodes.LABEL_INVALID_COLOR)) throw new Error(t('labels.errors.invalidColor'));
      throw new Error(info.message || t('settings.labels.updateFailed', 'Failed to update label'));
    }
    notifyLabelsChanged();
    await loader.reload();
  };

  const deleteLabel = async (id: string) => {
    try {
      await api.delete(`/labels/${id}`);
    } catch (err) {
      if (ErrorHelper.isErrorCode(err, ErrorCodes.LABEL_IN_USE)) {
        throw new Error(t('labels.errors.inUse'));
      }
      if (!ErrorHelper.isErrorCode(err, ErrorCodes.LABEL_NOT_FOUND)) {
        const { message } = ErrorHelper.getErrorInfo(err);
        throw new Error(message || t('settings.labels.deleteFailed', 'Failed to delete label'));
      }
      toast.show({ title: t('labels.errors.alreadyDeleted'), tone: 'info' });
    }
    // Also when it was already gone: the sidebar may still list it.
    notifyLabelsChanged();
    await loader.reload();
  };

  return { loader, createLabel, createSharedLabel, updateLabel, deleteLabel };
}
