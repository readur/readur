import { useTranslation } from 'react-i18next';
import type { MetadataField } from '../../types/generated';
import { Skeleton } from '../../ui';
import type { Loaded } from '../intake/shared/useLoader';
import { LoadErrorNotice } from '../settings/shared/LoadErrorNotice';
import styles from './Library.module.css';

/** All of the user's metadata fields, with what became of reading them. */
export type MetadataFieldsLoader = Pick<
  Loaded<MetadataField[]>,
  'data' | 'error' | 'isLoading' | 'reload'
>;

/** Stands in for a choice of fields while there are none: loading, failed, or not created yet. */
export function MetadataFieldsState({ loader }: { loader: MetadataFieldsLoader }) {
  const { t } = useTranslation();
  if (loader.error) return <LoadErrorNotice loader={loader} />;
  if (loader.data === undefined) {
    return (
      <Skeleton
        lines={2}
        label={t('library.filters.loadingMetadataFields', 'Loading metadata fields')}
      />
    );
  }
  return (
    <p className={styles.panelEmpty}>
      {t(
        'library.filters.noMetadataFields',
        'No metadata fields yet. You can create them in Settings.',
      )}
    </p>
  );
}
