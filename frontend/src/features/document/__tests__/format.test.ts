import { describe, expect, it } from 'vitest';
import { fileKind } from '../format';

describe('fileKind', () => {
  it.each([
    ['image/png', 'image'],
    ['IMAGE/JPEG; q=1', 'image'],
    ['image/webp', 'image'],
    ['application/pdf', 'pdf'],
    ['application/pdf; charset=binary', 'pdf'],
    ['text/plain', 'text'],
    ['image/svg+xml', 'other'],
    ['application/x-image-svg', 'other'],
    ['application/pdf+xml', 'other'],
    ['', 'other'],
    [null, 'other'],
  ])('%s -> %s', (mime, kind) => {
    expect(fileKind(mime)).toBe(kind);
  });
});
