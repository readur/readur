import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button, Notice } from '../../../ui';
import type { Loaded } from '../../intake/shared/useLoader';

export interface LoadErrorNoticeProps {
  /** A loader that rejects with an `Error` carrying the message to show. */
  loader: Pick<Loaded<unknown>, 'data' | 'error' | 'isLoading' | 'reload'>;
}

/**
 * A failed load with a retry. It can be dismissed only while earlier data is still on screen;
 * otherwise nothing would explain the empty page.
 */
export function LoadErrorNotice({ loader }: LoadErrorNoticeProps) {
  const { t } = useTranslation();
  const [dismissed, setDismissed] = useState<unknown>(null);
  const { data, error, isLoading, reload } = loader;
  if (!error || error === dismissed) return null;
  return (
    <Notice
      tone="danger"
      action={
        <Button size="sm" variant="ghost" isPending={isLoading} onPress={() => void reload()}>
          {t('document.retry', 'Try again')}
        </Button>
      }
      onDismiss={data === undefined ? undefined : () => setDismissed(error)}
    >
      {(error as Error).message}
    </Notice>
  );
}
