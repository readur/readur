import { describe, expect, test } from 'vitest';
import {
  canEditSharedDocumentMetadata,
  isAssignable,
  LABEL_ICONS,
  labelIcon,
  toLabelData,
} from '../labelData';

describe('labelIcon', () => {
  test('finds every offered icon and the legacy user icon', () => {
    for (const { key, icon } of LABEL_ICONS) expect(labelIcon(key)).toBe(icon);
    expect(labelIcon('user')).not.toBeNull();
  });

  test.each(['constructor', '__proto__', 'toString', 'hasOwnProperty', 'unknown'])(
    'does not resolve %s to anything',
    (key) => {
      expect(labelIcon(key)).toBeNull();
    },
  );

  test('has no icon for a missing key', () => {
    expect(labelIcon(undefined)).toBeNull();
    expect(labelIcon('')).toBeNull();
  });
});

const base = {
  id: 'l1',
  user_id: 'u1',
  name: 'Invoices',
  description: null,
  color: '#0969da',
  background_color: null,
  icon: null,
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
  kind: 'personal' as const,
  document_count: 0,
  source_count: 0,
};

describe('toLabelData', () => {
  test('turns the null optional fields into undefined and keeps the kind', () => {
    expect(toLabelData(base)).toEqual({
      id: 'l1',
      name: 'Invoices',
      description: undefined,
      color: '#0969da',
      background_color: undefined,
      icon: undefined,
      created_at: '2026-01-01T00:00:00Z',
      updated_at: '2026-01-01T00:00:00Z',
      document_count: 0,
      source_count: 0,
      kind: 'personal',
      my_role: undefined,
    });
  });

  test('keeps the role a shared label grants the caller', () => {
    const label = toLabelData({ ...base, kind: 'shared', user_id: null, my_role: 'viewer' });
    expect(label.kind).toBe('shared');
    expect(label.my_role).toBe('viewer');
  });
});

describe('isAssignable', () => {
  test('accepts a personal label and a shared label the caller contributes to', () => {
    expect(isAssignable(toLabelData(base))).toBe(true);
    expect(isAssignable(toLabelData({ ...base, kind: 'shared', my_role: 'contributor' }))).toBe(
      true,
    );
  });

  test('refuses a shared label the caller only views, and one it has no role on', () => {
    expect(isAssignable(toLabelData({ ...base, kind: 'shared', my_role: 'viewer' }))).toBe(false);
    expect(isAssignable(toLabelData({ ...base, kind: 'shared', my_role: null }))).toBe(false);
  });
});

describe('canEditSharedDocumentMetadata', () => {
  test('allows a contributor of a shared label on the document and refuses a viewer', () => {
    const documentLabel = { id: 'l-shared', kind: 'shared' as const };
    expect(
      canEditSharedDocumentMetadata([documentLabel], [{ id: 'l-shared', my_role: 'contributor' }]),
    ).toBe(true);
    expect(
      canEditSharedDocumentMetadata([documentLabel], [{ id: 'l-shared', my_role: 'viewer' }]),
    ).toBe(false);
  });

  test('ignores personal labels and labels with no role', () => {
    expect(
      canEditSharedDocumentMetadata([{ id: 'l1', kind: 'personal' }], [{ id: 'l1', my_role: 'contributor' }]),
    ).toBe(false);
    expect(canEditSharedDocumentMetadata([{ id: 'l-shared', kind: 'shared' }], [])).toBe(false);
  });
});
