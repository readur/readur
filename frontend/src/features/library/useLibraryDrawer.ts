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
): DocumentDrawer {
  const drawer = useDocumentDrawer();
  const openId = drawer.id;
  const lastIds = useRef<string[]>([]);
  const lastRows = useRef(rows);
  const ids = useMemo(() => {
    const next = rows.map((r) => r.id);
    const place = openId === null ? -1 : lastIds.current.indexOf(openId);
    if (place >= 0 && !next.includes(openId)) next.splice(place, 0, openId);
    // A failed or running load has no rows; the places are still those of the rows before it.
    // Nor does the address name the document while the drawer asks about unsaved edits after Back;
    // the rows are the same then, unlike after a move to another page or filter.
    const isAsking = openId === null && rows === lastRows.current;
    if (rows.length > 0 && !isAsking) lastIds.current = next;
    lastRows.current = rows;
    return next;
  }, [rows, openId]);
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
