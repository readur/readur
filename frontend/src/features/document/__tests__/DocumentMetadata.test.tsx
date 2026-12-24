import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../../services/api';
import { METADATA_CHANGED_EVENT } from '../../metadata/metadataData';
import '../drawer/DocumentDrawer';
import '../details/DocumentMetadataEditor';
import { primeApi, type ApiMock } from './mockApi';
import { makeDocument, makeOcr, renderDrawer, stubObjectUrls } from './testUtils';

vi.mock('../../../services/api', async () => (await import('./mockApi')).createApiMock());
vi.mock('../../board/litStore', () => ({ acknowledge: vi.fn() }));
vi.mock('../../../components/RetryHistoryModal', () => ({ RetryHistoryModal: () => null }));
vi.mock('../../labels/LabelSelector', () => ({ default: () => null }));

const m = apiModule as unknown as ApiMock;
const field = (
  id: string,
  labelId: string | null,
  name: string,
  type: string,
  options: string[] | null = null,
) => ({
  id,
  user_id: 'user-1',
  label_id: labelId,
  name,
  description: null,
  field_type: type,
  options,
  created_at: '',
  updated_at: '',
});
const generalField = field('f1', null, 'Proveedor', 'text');
const invoiceNumber = field('f2', 't1', 'Nº factura', 'text');
const amount = field('f3', 't1', 'Importe', 'number');
const currency = field('f4', 't1', 'Moneda', 'select', ['EUR', 'USD']);
const dueDate = field('f5', 't1', 'Fecha factura', 'date');
const paid = field('f6', 't1', 'Pagada', 'boolean');
const metadata = (overrides: Record<string, unknown> = {}) => ({
  document_id: 'doc-1',
  fields: [generalField],
  values: [],
  ...overrides,
});

function load(meta: ReturnType<typeof metadata>) {
  m.documentService.getById.mockResolvedValue({ data: makeDocument() });
  m.documentService.getOcrText.mockResolvedValue({ data: makeOcr() });
  m.metadataService.getDocumentMetadata.mockResolvedValue({ data: meta });
  m.metadataService.setDocumentMetadata.mockResolvedValue({ data: meta });
}

async function openMetadataTab(user: ReturnType<typeof userEvent.setup>) {
  renderDrawer();
  await screen.findByRole('dialog', { name: 'invoice.pdf' });
  await user.click(screen.getByRole('tab', { name: 'Metadata' }));
  return screen.findByRole('region', { name: 'Custom metadata' });
}

beforeEach(() => {
  stubObjectUrls();
  primeApi(m);
});

describe('document metadata editor', () => {
  it('saves text, number and select values from the Metadata tab', async () => {
    const fields = [generalField, invoiceNumber, amount, currency];
    load(metadata({ fields, values: [{ field_id: 'f1', value: 'ACME' }] }));
    const values = [
      { field_id: 'f1', value: 'ACME SL' },
      { field_id: 'f2', value: 'F-2026-001' },
      { field_id: 'f3', value: 1234.56 },
      { field_id: 'f4', value: 'EUR' },
    ];
    m.metadataService.setDocumentMetadata.mockResolvedValue({ data: metadata({ fields, values }) });
    const changed = vi.fn();
    window.addEventListener(METADATA_CHANGED_EVENT, changed);
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    const supplier = within(section).getByRole('textbox', { name: 'Proveedor' });
    await user.clear(supplier);
    await user.type(supplier, 'ACME SL');
    await user.type(within(section).getByRole('textbox', { name: 'Nº factura' }), 'F-2026-001');
    await user.type(within(section).getByRole('spinbutton', { name: 'Importe' }), '1234.56');
    await user.click(within(section).getByRole('button', { name: /Moneda/ }));
    await user.click(await screen.findByRole('option', { name: 'EUR' }));
    await user.click(within(section).getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(m.metadataService.setDocumentMetadata).toHaveBeenCalledWith('doc-1', { values }),
    );
    expect(changed).toHaveBeenCalledTimes(1);
    window.removeEventListener(METADATA_CHANGED_EVENT, changed);
  });

  it('preserves whitespace in text and select values and saves options named __clear__', async () => {
    const notes = field('f7', null, 'Notas', 'text');
    const spaced = field('f8', null, 'Moneda especial', 'select', [' EUR ']);
    const special = field('f9', null, 'Modo', 'select', ['__clear__']);
    const fields = [notes, spaced, special];
    load(
      metadata({
        fields,
        values: [
          { field_id: 'f7', value: '  ACME  ' },
          { field_id: 'f8', value: ' EUR ' },
        ],
      }),
    );
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.click(within(section).getByRole('button', { name: /Modo/ }));
    await user.click(await screen.findByRole('option', { name: '__clear__' }));
    await user.click(within(section).getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(m.metadataService.setDocumentMetadata).toHaveBeenCalledWith('doc-1', {
        values: [
          { field_id: 'f7', value: '  ACME  ' },
          { field_id: 'f8', value: ' EUR ' },
          { field_id: 'f9', value: '__clear__' },
        ],
      }),
    );
  });

  it('saves date and boolean values and clears empty or unset fields', async () => {
    const fields = [generalField, currency, dueDate, paid];
    load(
      metadata({
        fields,
        values: [
          { field_id: 'f1', value: 'ACME' },
          { field_id: 'f4', value: 'EUR' },
          { field_id: 'f5', value: '2026-12-23' },
          { field_id: 'f6', value: true },
        ],
      }),
    );
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.clear(within(section).getByRole('textbox', { name: 'Proveedor' }));
    await user.click(within(section).getByRole('button', { name: /Moneda/ }));
    await user.click(await screen.findByRole('option', { name: 'Not set' }));
    fireEvent.change(within(section).getByLabelText('Fecha factura'), {
      target: { value: '2026-12-23' },
    });
    await user.click(within(section).getByRole('button', { name: /Pagada/ }));
    await user.click(await screen.findByRole('option', { name: 'Yes' }));
    await user.click(within(section).getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(m.metadataService.setDocumentMetadata).toHaveBeenCalledWith('doc-1', {
        values: [
          { field_id: 'f5', value: '2026-12-23' },
          { field_id: 'f6', value: true },
        ],
      }),
    );
  });

  it('reports a save failure without losing the draft', async () => {
    load(metadata());
    m.metadataService.setDocumentMetadata.mockRejectedValue({
      response: { data: { error: 'Could not save metadata', code: 'METADATA_INTERNAL_ERROR' } },
    });
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.type(within(section).getByRole('textbox', { name: 'Proveedor' }), 'ACME');
    await user.click(within(section).getByRole('button', { name: 'Save' }));
    expect(await screen.findByText('Could not save metadata')).toBeInTheDocument();
    expect(within(section).getByRole('textbox', { name: 'Proveedor' })).toHaveValue('ACME');
  });

  it('shows values without editing controls for another user', async () => {
    load(
      metadata({
        fields: [generalField, invoiceNumber, dueDate, paid],
        values: [
          { field_id: 'f1', value: 'ACME' },
          { field_id: 'f2', value: 'F-2026-001' },
          { field_id: 'f5', value: '2026-12-23' },
          { field_id: 'f6', value: true },
        ],
      }),
    );
    const user = userEvent.setup();
    renderDrawer({
      user: { id: 'other-user', username: 'bob', email: 'b@example.com', role: 'user' },
    });
    await screen.findByRole('dialog', { name: 'invoice.pdf' });
    await user.click(screen.getByRole('tab', { name: 'Metadata' }));
    const section = await screen.findByRole('region', { name: 'Custom metadata' });
    for (const text of ['ACME', 'F-2026-001', '2026-12-23', 'Yes']) {
      expect(within(section).getByText(text)).toBeInTheDocument();
    }
    expect(within(section).queryByRole('button', { name: 'Save' })).not.toBeInTheDocument();
  });

  it('retries after a metadata load failure and handles documents without fields', async () => {
    load(metadata({ fields: [] }));
    m.metadataService.getDocumentMetadata.mockRejectedValueOnce(new Error('gone'));
    const user = userEvent.setup();
    renderDrawer();
    await screen.findByRole('dialog', { name: 'invoice.pdf' });
    await user.click(screen.getByRole('tab', { name: 'Metadata' }));
    expect(await screen.findByText("Couldn't load custom metadata.")).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Try again' }));
    await waitFor(() => expect(m.metadataService.getDocumentMetadata).toHaveBeenCalledTimes(2));
    expect(
      await screen.findByText('No custom metadata fields for this document.'),
    ).toBeInTheDocument();
  });
});
