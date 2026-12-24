import { createContext, useContext, useEffect, useId, useState, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { ConfirmDialog } from '../../intake/shared/parts';
import styles from '../DocumentDialogs.module.css';

const UnsavedContext = createContext<Set<string> | null>(null);

/**
 * Reports that the calling form holds edits nobody has saved: the `UnsavedChangesGuard` around it
 * asks before leaving, and the browser asks before the page is closed or reloaded.
 */
export function useUnsavedChanges(isDirty: boolean) {
  const unsaved = useContext(UnsavedContext);
  const id = useId();
  useEffect(() => {
    if (!isDirty) return undefined;
    const warn = (e: BeforeUnloadEvent) => e.preventDefault();
    unsaved?.add(id);
    window.addEventListener('beforeunload', warn);
    return () => {
      unsaved?.delete(id);
      window.removeEventListener('beforeunload', warn);
    };
  }, [isDirty, unsaved, id]);
}

export interface UnsavedChangesGuardProps {
  /** `confirmLeave` runs its action at once, or once someone agrees to lose their edits. */
  children: (confirmLeave: (leave: () => void) => void) => ReactNode;
}

/** Asks before an action would drop the edits of a form inside it. */
export function UnsavedChangesGuard({ children }: UnsavedChangesGuardProps) {
  const { t } = useTranslation();
  const [unsaved] = useState(() => new Set<string>());
  const [pending, setPending] = useState<(() => void) | null>(null);

  const confirmLeave = (leave: () => void) => {
    if (unsaved.size > 0) setPending(() => leave);
    else leave();
  };

  return (
    <UnsavedContext.Provider value={unsaved}>
      {children(confirmLeave)}
      <ConfirmDialog
        isOpen={pending !== null}
        onOpenChange={(open) => !open && setPending(null)}
        title={t('document.unsaved.title', 'Discard unsaved changes?')}
        cancelLabel={t('document.unsaved.keep', 'Keep editing')}
        confirmLabel={t('document.unsaved.discard', 'Discard')}
        onConfirm={() => {
          setPending(null);
          pending?.();
        }}
      >
        <p className={styles.dialogText}>
          {t('document.unsaved.message', 'What you entered for this document has not been saved.')}
        </p>
      </ConfirmDialog>
    </UnsavedContext.Provider>
  );
}
