import { useTranslation } from 'react-i18next';
import {
  ErrorCodes,
  ErrorHelper,
  labelService,
  metadataService,
  type CreateMetadataField,
  type LabelResponse,
  type MetadataField,
  type UpdateMetadataField,
} from '../../../services/api';
import { useToast } from '../../../ui';
import { useLoader } from '../../intake/shared/useLoader';
import { metadataErrorMessage } from '../../metadata/metadataData';
import { loadErrorMessage } from '../shared/loadErrorMessage';
import { useIsAdmin } from '../shared/useIsAdmin';

interface MetadataSettings {
  labels: LabelResponse[];
  fields: MetadataField[];
}

/**
 * Labels and metadata fields. `createField` and `updateField` reject with the API error, so the
 * form can place it; `deleteField` rejects with a display message.
 */
export function useMetadataSettings() {
  const { t } = useTranslation();
  const toast = useToast();
  const isAdmin = useIsAdmin();

  const loader = useLoader<MetadataSettings>(async () => {
    try {
      const [labels, fields] = await Promise.all([
        labelService.list(true),
        metadataService.listFields(),
      ]);
      if (!Array.isArray(labels.data) || !Array.isArray(fields.data)) {
        throw new Error(
          t('metadata.errors.invalidData', 'Received invalid data format from server'),
        );
      }
      // Only administrators manage fields scoped to shared labels.
      return {
        labels: isAdmin ? labels.data : labels.data.filter((label) => label.kind !== 'shared'),
        fields: fields.data,
      };
    } catch (err) {
      throw new Error(
        loadErrorMessage(err, {
          sessionExpired: t(
            'metadata.errors.sessionExpired',
            'Your session expired. Please sign in again.',
          ),
          permissionDenied: t(
            'metadata.errors.permissionDenied',
            'You do not have permission to do that.',
          ),
          server: t('metadata.errors.server', 'Server error. Please try again later.'),
          network: t(
            'metadata.errors.network',
            'Could not reach the server. Check your connection.',
          ),
          fallback: t('metadata.errors.loadFailed', 'Failed to load document metadata'),
        }),
      );
    }
  }, []);

  /** What the list shows was deleted elsewhere: reads it again, and passes the error on. */
  const refreshIfGone = (err: unknown): never => {
    const gone = [ErrorCodes.METADATA_FIELD_NOT_FOUND, ErrorCodes.METADATA_LABEL_NOT_FOUND];
    if (gone.some((code) => ErrorHelper.isErrorCode(err, code))) void loader.reload();
    throw err;
  };

  const createField = async (data: CreateMetadataField) => {
    await metadataService.createField(data).catch(refreshIfGone);
    await loader.reload();
  };

  const updateField = async (id: string, data: UpdateMetadataField) => {
    await metadataService.updateField(id, data).catch(refreshIfGone);
    await loader.reload();
  };

  const deleteField = async (id: string) => {
    try {
      await metadataService.deleteField(id);
    } catch (err) {
      if (!ErrorHelper.isErrorCode(err, ErrorCodes.METADATA_FIELD_NOT_FOUND)) {
        throw new Error(
          metadataErrorMessage(err, t, t('metadata.errors.deleteFailed', 'Could not delete')),
        );
      }
      toast.show({
        title: t('metadata.delete.alreadyDeleted', 'This field was already deleted.'),
        tone: 'info',
      });
    }
    await loader.reload();
  };

  return { loader, createField, updateField, deleteField };
}
