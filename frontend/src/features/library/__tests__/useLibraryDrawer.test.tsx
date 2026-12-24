import { renderHook } from '@testing-library/react';
import type { ReactNode } from 'react';
import { MemoryRouter } from 'react-router-dom';
import { expect, test, vi } from 'vitest';
import {
  DocumentDrawerProvider,
  useDocumentList,
} from '../../document/drawer/DocumentDrawerContext';
import type { LibraryRow } from '../data';
import { useLibraryDrawer } from '../useLibraryDrawer';

const rows = (...ids: string[]) => ids.map((id) => ({ id }) as LibraryRow);
const noop = vi.fn();

/** The ids ↑/↓ walk while document `b` is open. */
function walk(initial: LibraryRow[]) {
  return renderHook(
    (shown: LibraryRow[]) => {
      useLibraryDrawer(shown, noop, noop);
      return useDocumentList()?.ids;
    },
    {
      initialProps: initial,
      wrapper: ({ children }: { children: ReactNode }) => (
        <MemoryRouter initialEntries={['/documents?document=b']}>
          <DocumentDrawerProvider>{children}</DocumentDrawerProvider>
        </MemoryRouter>
      ),
    },
  );
}

test('the open document keeps its place when it leaves the rows', () => {
  const { result, rerender } = walk(rows('a', 'b', 'c'));
  rerender(rows('a', 'c'));
  expect(result.current).toEqual(['a', 'b', 'c']);
});

test('it keeps it through a load that failed', () => {
  const { result, rerender } = walk(rows('a', 'b', 'c'));
  rerender([]);
  rerender(rows('a', 'c'));
  expect(result.current).toEqual(['a', 'b', 'c']);
});
