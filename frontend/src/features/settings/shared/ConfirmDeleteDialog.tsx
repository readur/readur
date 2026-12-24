import { useState, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { Notice } from '../../../ui';
import { ConfirmDialog } from '../../intake/shared/parts';
import shared from './shared.module.css';

export interface ConfirmDeleteDialogProps {
  isOpen: boolean;
  onClose: () => void;
  /** A rejection keeps the dialog open and shows the error's message. */
  onDelete: () => Promise<void>;
  title: string;
  /** What will be deleted, as paragraphs. */
  children: ReactNode;
}

/** Asks before deleting and stays open with the reason when that fails. */
export function ConfirmDeleteDialog({
  isOpen,
  onClose,
  onDelete,
  title,
  children,
}: ConfirmDeleteDialogProps) {
  const { t } = useTranslation();
  const [deleting, setDeleting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const close = () => {
    setError(null);
    onClose();
  };

  const run = async () => {
    setDeleting(true);
    setError(null);
    try {
      await onDelete();
      close();
    } catch (err) {
      setError((err as Error).message);
    } finally {
      setDeleting(false);
    }
  };

  return (
    <ConfirmDialog
      isOpen={isOpen}
      onOpenChange={(open) => {
        if (!open && !deleting) close();
      }}
      title={title}
      confirmLabel={t('common.actions.delete', 'Delete')}
      onConfirm={run}
      tone="danger-solid"
      isPending={deleting}
    >
      <div className={shared.stack}>
        {children}
        {error ? <Notice tone="danger">{error}</Notice> : null}
      </div>
    </ConfirmDialog>
  );
}
