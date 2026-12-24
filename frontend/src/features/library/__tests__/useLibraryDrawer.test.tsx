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
  return renderHook(
    (shown: LibraryRow[]) => {
      onNavigate?.(useNavigate());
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

test('it keeps it while the address names no document, as after an unanswered Back', () => {
  let go: NavigateFunction = () => {};
  const { result, rerender } = walk(rows('a', 'b', 'c'), (navigate) => (go = navigate));
  rerender(rows('a', 'c'));
  act(() => go('/documents'));
  act(() => go('/documents?document=b'));
  expect(result.current).toEqual(['a', 'b', 'c']);
});

test('a document of an earlier page gets no place among the rows of this one', () => {
  let go: NavigateFunction = () => {};
  const { result, rerender } = walk(rows('a', 'b', 'c'), (navigate) => (go = navigate));
  act(() => go('/documents'));
  rerender(rows('d', 'e'));
  act(() => go('/documents?document=b'));
  expect(result.current).toEqual(['d', 'e']);
});

test('it keeps it through a load that failed', () => {
  const { result, rerender } = walk(rows('a', 'b', 'c'));
  rerender([]);
  rerender(rows('a', 'c'));
  expect(result.current).toEqual(['a', 'b', 'c']);
});
