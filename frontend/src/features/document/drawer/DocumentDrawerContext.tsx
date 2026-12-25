import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
  type ReactNode,
  type RefObject,
} from 'react';
import { useDrawerParam, type DrawerParam } from '../../../lib/useDrawerParam';
import { DOCUMENTS_CHANGED_EVENT } from '../../shell/useDocumentTotal';
import type { LabelData } from '../../labels';

/** The URL param naming the document open in the drawer, on any page. */
export const DOCUMENT_PARAM = 'document';

/** What the drawer changed on a document, for a list to update its row without refetching. */
export interface DocumentPatch {
  labels?: LabelData[];
  ocr_status?: string | null;
}

/**
 * The documents the current page shows, registered so the drawer can step through them (↑/↓),
 * title a document before it loads, and tell the page about changes.
 */
export interface DocumentListProvider {
  ids: readonly string[];
  peek?: (id: string) => { name: string } | null;
  onChanged?: (id: string, patch: DocumentPatch) => void;
  onDeleted?: (id: string) => void;
}

type Register = (provider: DocumentListProvider | null, previous?: DocumentListProvider) => void;

const RegisterContext = createContext<Register | null>(null);
const ListContext = createContext<DocumentListProvider | null>(null);

/**
 * The document the app itself is moving the drawer to (null: closed), or undefined when it is not
 * moving it. Any other change of the address, such as the browser's Back, has asked nobody yet.
 */
type Expected = RefObject<string | null | undefined>;
const ExpectedContext = createContext<Expected | null>(null);

export const useExpectedDocument = () => useContext(ExpectedContext);

/**
 * Holds the current page's document list for the drawer. Pages only see the stable register
 * function, so a list change re-renders the drawer, not the page.
 */
export function DocumentDrawerProvider({ children }: { children: ReactNode }) {
  const [list, setList] = useState<DocumentListProvider | null>(null);
  const expected = useRef<string | null | undefined>(undefined);
  const register = useCallback<Register>((provider, previous) => {
    if (provider) setList(provider);
    else setList((current) => (current === previous ? null : current));
  }, []);
  return (
    <RegisterContext.Provider value={register}>
      <ExpectedContext.Provider value={expected}>
        <ListContext.Provider value={list}>{children}</ListContext.Provider>
      </ExpectedContext.Provider>
    </RegisterContext.Provider>
  );
}

/** Registers the page's documents while it is mounted. Memoise `provider`; the last one wins. */
export function useRegisterDocumentList(provider: DocumentListProvider | null) {
  const register = useContext(RegisterContext);
  useEffect(() => {
    if (!register || !provider) return undefined;
    register(provider);
    return () => register(null, provider);
  }, [register, provider]);
}

/** The list the current page registered, if any. */
export function useDocumentList(): DocumentListProvider | null {
  return useContext(ListContext);
}

export interface DocumentDrawer extends DrawerParam {
  /** Closes the drawer if it shows one of `ids` (they were deleted, say). */
  closeIfOpen: (ids: readonly string[]) => void;
}

/** Opens and closes the document drawer through `?document=` on the current page. */
export function useDocumentDrawer(): DocumentDrawer {
  const drawer = useDrawerParam(DOCUMENT_PARAM);
  const expected = useExpectedDocument();
  const { id, close: closeParam, step: stepParam } = drawer;
  const close = useCallback(() => {
    if (expected && id !== null) expected.current = null;
    closeParam();
  }, [expected, id, closeParam]);
  const step = useCallback(
    (next: string) => {
      if (expected) expected.current = next;
      stepParam(next);
    },
    [expected, stepParam],
  );
  const closeIfOpen = useCallback(
    (ids: readonly string[]) => {
      if (id !== null && ids.includes(id)) close();
    },
    [id, close],
  );
  return { ...drawer, close, step, closeIfOpen };
}

/** Tells every list on screen that documents changed (deleted from the drawer, say). */
export function notifyDocumentsChanged(detail: { deleted?: string[] } = {}) {
  window.dispatchEvent(new CustomEvent(DOCUMENTS_CHANGED_EVENT, { detail }));
}
