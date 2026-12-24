import { useMemo, useRef } from 'react';
import {
  useDocumentDrawer,
  useRegisterDocumentList,
  type DocumentDrawer,
  type DocumentListProvider,
} from '../document/drawer/DocumentDrawerContext';
import { displayName, type LibraryRow } from './data';

/**
 * Opens the page's rows in the document drawer and lends it the rows: ↑/↓ walks them, a row
 * titles the drawer before the document loads, and changes made there update the row. When such a
 * change takes the open document out of the rows (a filter by the value just edited, say), it keeps
 * its place, so ↓ still goes to the next one.
 */
export function useLibraryDrawer(
  rows: readonly LibraryRow[],
  patchRow: (id: string, patch: Partial<LibraryRow>) => void,
  onDeleted: (id: string) => void,
  /** Tells one page or filter of the rows from another. */
  page: string,
): DocumentDrawer {
  const drawer = useDocumentDrawer();
  const openId = drawer.id;
  // The rows' ids while a document was last open, and the page they were on.
  const kept = useRef<{ page: string; ids: string[] }>({ page, ids: [] });
  const lastOpen = useRef(openId);
  const ids = useMemo(() => {
    const next = rows.map((r) => r.id);
    // After Back, the address names no document while the drawer asks about unsaved edits. Places
    // outlast that, but not the way to another page or filter with the drawer closed.
    const isKept = lastOpen.current === openId || kept.current.page === page;
    const place = openId !== null && isKept ? kept.current.ids.indexOf(openId) : -1;
    if (place >= 0 && !next.includes(openId)) next.splice(place, 0, openId);
    // A failed or running load has no rows; the places are still those of the rows before it.
    if (openId !== null && rows.length > 0) kept.current = { page, ids: next };
    lastOpen.current = openId;
    return next;
  }, [rows, openId, page]);
  const list = useMemo<DocumentListProvider>(
    () => ({
      ids,
      peek: (id) => {
        const row = rows.find((r) => r.id === id);
        return row ? { name: displayName(row) } : null;
      },
      onChanged: patchRow,
      onDeleted,
    }),
    [ids, rows, patchRow, onDeleted],
  );
  useRegisterDocumentList(list);
  return drawer;
}
