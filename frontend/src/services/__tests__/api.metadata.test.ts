import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { InternalAxiosRequestConfig } from 'axios';
import api, { metadataService } from '../api';

let requests: { method: string; url: string; body?: string }[] = [];
const originalAdapter = api.defaults.adapter;

beforeEach(() => {
  requests = [];
  api.defaults.adapter = async (config: InternalAxiosRequestConfig) => {
    requests.push({
      method: (config.method ?? 'get').toUpperCase(),
      url: api.getUri(config),
      body: typeof config.data === 'string' ? config.data : undefined,
    });
    return { data: {}, status: 200, statusText: 'OK', headers: {}, config };
  };
});

afterEach(() => {
  api.defaults.adapter = originalAdapter;
});

describe('metadataService', () => {
  it('targets the /metadata endpoints with JSON payloads', async () => {
    await metadataService.createField({ label_id: 'label-1', name: 'NIF', field_type: 'text' });
    await metadataService.updateField('field-1', { name: 'Proveedor' });
    await metadataService.deleteField('field-1');
    await metadataService.getDocumentMetadata('doc-1');
    const values = [
      { field_id: 'field-1', value: 'ACME' },
      { field_id: 'field-2', value: null },
    ];
    await metadataService.updateDocumentMetadata('doc-1', values);
    await metadataService.bulkUpdateDocumentMetadata(['doc-1', 'doc-2'], values);
    await metadataService.listFields();

    expect(requests.map((r) => `${r.method} ${r.url}`)).toEqual([
      'POST /api/metadata/fields',
      'PUT /api/metadata/fields/field-1',
      'DELETE /api/metadata/fields/field-1',
      'GET /api/metadata/documents/doc-1',
      'PATCH /api/metadata/documents/doc-1',
      'POST /api/metadata/bulk/documents',
      'GET /api/metadata/fields',
    ]);
    expect(JSON.parse(requests[0].body ?? 'null')).toEqual({
      label_id: 'label-1',
      name: 'NIF',
      field_type: 'text',
    });
    expect(JSON.parse(requests[4].body ?? 'null')).toEqual({ values });
    expect(JSON.parse(requests[5].body ?? 'null')).toEqual({
      document_ids: ['doc-1', 'doc-2'],
      values,
    });
  });
});
