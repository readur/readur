import {
  createContext,
  useContext,
  useEffect,
  useId,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { useTranslation } from 'react-i18next';
import { useLocation, useNavigate } from 'react-router-dom';
import { ConfirmDialog } from '../../intake/shared/parts';
import styles from '../DocumentDialogs.module.css';
import { useExpectedDocument } from './DocumentDrawerContext';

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

/** The place of the current entry in the history, as React Router's `BrowserRouter` numbers it. */
function historyPosition(): number | null {
  const position: unknown = window.history.state?.idx;
  return typeof position === 'number' ? position : null;
}

/** Runs its action at once, or once someone agrees to lose their edits. */
export type ConfirmLeave = (leave: () => void) => void;

export interface UnsavedChangesGuardProps {
  /** The document the address names, or null when it names none. */
  target: string | null;
  /** `shown` stays at the document with the edits until someone agrees to lose them. */
  children: (shown: string | null, confirmLeave: ConfirmLeave) => ReactNode;
}

/**
 * Asks before the edits of a form inside it are dropped: by an action that uses `confirmLeave`, or
 * by an address that changed without asking, as the browser's Back does. That change cannot be
 * stopped, so the document stays on screen, and "Keep editing" returns to it in the history.
 */
export function UnsavedChangesGuard({ target, children }: UnsavedChangesGuardProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const location = useLocation();
  const expected = useExpectedDocument();
  const [unsaved] = useState(() => new Set<string>());
  const [pending, setPending] = useState<(() => void) | null>(null);
  const [shown, setShown] = useState(target);
  const place = useRef({ location, position: historyPosition() });
  const left = target !== shown;
  // While the drawer animates closed (shown is null), its form still reports the edits given up.
  const isAsked = left && shown !== null && unsaved.size > 0 && expected?.current !== target;
  if (left && !isAsked) setShown(target);

  useEffect(() => {
    if (left) return;
    place.current = { location, position: historyPosition() };
    if (expected) expected.current = undefined;
  }, [left, target, location, expected]);

  const confirmLeave: ConfirmLeave = (leave) => {
    if (unsaved.size > 0) setPending(() => leave);
    else leave();
  };

  const stay = () => {
    setPending(null);
    if (!isAsked) return;
    const { location: from, position } = place.current;
    const now = historyPosition();
    // Whatever led away, Back, Forward or a link that redirected, is undone by the same distance.
    if (position !== null && now !== null && position !== now) navigate(position - now);
    else navigate(from, { replace: true, state: from.state });
  };

  const discard = () => {
    setPending(null);
    if (isAsked) setShown(target);
    else pending?.();
  };

  return (
    <UnsavedContext.Provider value={unsaved}>
      {children(shown, confirmLeave)}
      <ConfirmDialog
        isOpen={pending !== null || isAsked}
        onOpenChange={(open) => !open && stay()}
        title={t('document.unsaved.title', 'Discard unsaved changes?')}
        cancelLabel={t('document.unsaved.keep', 'Keep editing')}
        confirmLabel={t('document.unsaved.discard', 'Discard')}
        onConfirm={discard}
      >
        <p className={styles.dialogText}>
          {t('document.unsaved.message', 'What you entered for this document has not been saved.')}
        </p>
      </ConfirmDialog>
    </UnsavedContext.Provider>
  );
}
