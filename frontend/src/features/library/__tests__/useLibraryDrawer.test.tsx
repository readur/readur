import { act, renderHook } from '@testing-library/react';
import type { ReactNode } from 'react';
import { MemoryRouter, useNavigate, type NavigateFunction } from 'react-router-dom';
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
function walk(initial: LibraryRow[], onNavigate?: (navigate: NavigateFunction) => void) {
  const { result, rerender } = renderHook(
    ({ shown, page }: { shown: LibraryRow[]; page: string }) => {
      onNavigate?.(useNavigate());
      useLibraryDrawer(shown, noop, noop, page);
      return useDocumentList()?.ids;
    },
    {
      initialProps: { shown: initial, page: '1' },
      wrapper: ({ children }: { children: ReactNode }) => (
        <MemoryRouter initialEntries={['/documents?document=b']}>
          <DocumentDrawerProvider>{children}</DocumentDrawerProvider>
        </MemoryRouter>
      ),
    },
  );
  return {
    result,
    show: (shown: LibraryRow[], page = '1') => rerender({ shown, page }),
  };
}

test('the open document keeps its place when it leaves the rows', () => {
  const { result, show } = walk(rows('a', 'b', 'c'));
  show(rows('a', 'c'));
  expect(result.current).toEqual(['a', 'b', 'c']);
});

test('it keeps it while the address names no document, as after an unanswered Back', () => {
  let go: NavigateFunction = () => {};
  const { result, show } = walk(rows('a', 'b', 'c'), (navigate) => (go = navigate));
  show(rows('a', 'c'));
  act(() => go('/documents'));
  // A poll answers meanwhile.
  show(rows('a', 'c'));
  act(() => go('/documents?document=b'));
  expect(result.current).toEqual(['a', 'b', 'c']);
});

test('a document of an earlier page gets no place among the rows of this one', () => {
  let go: NavigateFunction = () => {};
  const { result, show } = walk(rows('a', 'b', 'c'), (navigate) => (go = navigate));
  act(() => go('/documents'));
  show(rows('d', 'e'), '2');
  act(() => go('/documents?document=b'));
  expect(result.current).toEqual(['d', 'e']);
});

test('it keeps it through a load that failed', () => {
  const { result, show } = walk(rows('a', 'b', 'c'));
  show([]);
  show(rows('a', 'c'));
  expect(result.current).toEqual(['a', 'b', 'c']);
});

test('it keeps it when its page went away', () => {
  const { result, show } = walk(rows('b'));
  show([]);
  show(rows('x', 'y'), '0');
  expect(result.current).toEqual(['b', 'x', 'y']);
});
