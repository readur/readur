import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import i18n from 'i18next';
import { useNavigate, type NavigateFunction } from 'react-router-dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import * as apiModule from '../../../services/api';
import { METADATA_CHANGED_EVENT } from '../../metadata/metadataData';
import '../drawer/DocumentDrawer';
import '../details/DocumentMetadataEditor';
import { primeApi, type ApiMock } from './mockApi';
import {
  makeDocument,
  makeOcr,
  renderDrawer,
  stubObjectUrls,
  type RenderDrawerOptions,
} from './testUtils';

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
  m.metadataService.updateDocumentMetadata.mockResolvedValue({ data: meta });
}

type User = ReturnType<typeof userEvent.setup>;

async function openMetadataTab(user: User, options: RenderDrawerOptions = {}) {
  renderDrawer(options);
  await screen.findByRole('dialog', { name: 'invoice.pdf' });
  await user.click(screen.getByRole('tab', { name: 'Metadata' }));
  return screen.findByRole('region', { name: 'Custom metadata' });
}

const textbox = (section: HTMLElement, name: string | RegExp) =>
  within(section).getByRole('textbox', { name });
const saveButton = (section: HTMLElement) => within(section).getByRole('button', { name: 'Save' });

/** What each save sent. */
const sent = () => m.metadataService.updateDocumentMetadata.mock.calls.map((call) => call[1]);

const refusal = (code: string, error = 'server text') => ({ response: { data: { error, code } } });

/** A response the test answers when it chooses to. */
function deferred<T>() {
  let resolve: (value: T) => void = () => {};
  const promise = new Promise<T>((r) => (resolve = r));
  return { promise, resolve };
}

beforeEach(() => {
  stubObjectUrls();
  primeApi(m);
});

describe('document metadata editor', () => {
  it('shows a document shared with the caller read-only', async () => {
    load(
      metadata({
        fields: [generalField, invoiceNumber],
        values: [{ field_id: 'f1', value: 'ACME' }],
      }),
    );
    m.documentService.getById.mockResolvedValue({
      data: makeDocument({ user_id: 'someone-else' }),
    });
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    expect(within(section).getByText('ACME')).toBeInTheDocument();
    expect(within(section).queryByRole('button', { name: 'Save' })).not.toBeInTheDocument();
  });

  it('lets a contributor edit the metadata of a shared document', async () => {
    const sharedLabel = {
      id: 'l-shared',
      user_id: null,
      name: 'Invoices',
      description: null,
      color: '#0969da',
      background_color: null,
      icon: null,
      created_at: '',
      updated_at: '',
      kind: 'shared' as const,
      document_count: 0,
      source_count: 0,
    };
    load(
      metadata({
        fields: [generalField],
        values: [{ field_id: 'f1', value: 'ACME' }],
      }),
    );
    m.documentService.getById.mockResolvedValue({
      data: makeDocument({ user_id: 'someone-else' }),
    });
    m.labelService.getDocumentLabels.mockResolvedValue({ data: [sharedLabel] });
    m.labelService.list.mockResolvedValue({
      data: [{ ...sharedLabel, my_role: 'contributor' as const }],
    });
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    const supplier = textbox(section, 'Proveedor');
    await user.clear(supplier);
    await user.type(supplier, 'ACME SL');
    await user.click(saveButton(section));
    await waitFor(() => expect(sent()).toEqual([[{ field_id: 'f1', value: 'ACME SL' }]]));
  });

  it('sends only the edited fields, typed, and tells the filters', async () => {
    const fields = [generalField, invoiceNumber, amount, currency];
    load(
      metadata({
        fields,
        values: [
          { field_id: 'f1', value: 'ACME' },
          { field_id: 'f2', value: 'F-2026-001' },
        ],
      }),
    );
    const changed = vi.fn();
    window.addEventListener(METADATA_CHANGED_EVENT, changed);
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    const supplier = textbox(section, 'Proveedor');
    await user.clear(supplier);
    await user.type(supplier, 'ACME SL');
    await user.type(textbox(section, 'Importe'), '1.234,56');
    await user.click(within(section).getByRole('button', { name: /Moneda/ }));
    await user.click(await screen.findByRole('option', { name: 'EUR' }));
    await user.click(saveButton(section));
    expect(await screen.findByText('Metadata saved')).toBeInTheDocument();
    expect(m.metadataService.updateDocumentMetadata).toHaveBeenCalledWith('doc-1', [
      { field_id: 'f1', value: 'ACME SL' },
      { field_id: 'f3', value: 1234.56 },
      { field_id: 'f4', value: 'EUR' },
    ]);
    expect(changed).toHaveBeenCalledTimes(1);
    window.removeEventListener(METADATA_CHANGED_EVENT, changed);
  });

  it('keeps whitespace in text and offers an option named like the clear choice', async () => {
    const notes = field('f7', null, 'Notas', 'text');
    const special = field('f9', null, 'Modo', 'select', ['clear']);
    load(metadata({ fields: [notes, special] }));
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.type(textbox(section, 'Notas'), '  ACME  ');
    await user.click(within(section).getByRole('button', { name: /Modo/ }));
    await user.click(await screen.findByRole('option', { name: 'clear' }));
    await user.click(saveButton(section));
    await waitFor(() =>
      expect(sent()).toEqual([
        [
          { field_id: 'f7', value: '  ACME  ' },
          { field_id: 'f9', value: 'clear' },
        ],
      ]),
    );
  });

  it('saves date and boolean values and clears emptied fields with null', async () => {
    load(
      metadata({
        fields: [generalField, currency, dueDate, paid],
        values: [
          { field_id: 'f1', value: 'ACME' },
          { field_id: 'f4', value: 'EUR' },
        ],
      }),
    );
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.clear(textbox(section, 'Proveedor'));
    await user.click(within(section).getByRole('button', { name: /Moneda/ }));
    await user.click(await screen.findByRole('option', { name: 'Not set' }));
    fireEvent.change(within(section).getByLabelText('Fecha factura'), {
      target: { value: '2026-12-23' },
    });
    await user.click(within(section).getByRole('button', { name: /Pagada/ }));
    await user.click(await screen.findByRole('option', { name: 'No' }));
    await user.click(saveButton(section));
    await waitFor(() =>
      expect(sent()).toEqual([
        [
          { field_id: 'f1', value: null },
          { field_id: 'f4', value: null },
          { field_id: 'f5', value: '2026-12-23' },
          { field_id: 'f6', value: false },
        ],
      ]),
    );
  });

  it('shows stored numbers in the language and sends nothing when an edit is undone', async () => {
    await act(() => i18n.changeLanguage('de'));
    try {
      load(metadata({ fields: [amount], values: [{ field_id: 'f3', value: 1234.56 }] }));
      const user = userEvent.setup();
      const section = await openMetadataTab(user);
      const input = textbox(section, 'Importe');
      expect(input).toHaveValue('1234,56');
      // The iPhone's decimal keypad has no minus sign.
      expect(input).not.toHaveAttribute('inputmode', 'decimal');
      await user.type(input, '7{Backspace}');
      await user.click(saveButton(section));
      expect(await screen.findByText('No changes to save')).toBeInTheDocument();
      expect(sent()).toEqual([]);
    } finally {
      await act(() => i18n.changeLanguage('en'));
    }
  });

  it('refuses a number it cannot read, at the field, and sends nothing', async () => {
    load(metadata({ fields: [generalField, amount] }));
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.type(textbox(section, 'Proveedor'), 'ACME');
    const input = textbox(section, 'Importe');
    await user.type(input, '1,234');
    await user.click(saveButton(section));
    const error = '“1,234” can be read two ways. Enter 1234 or 1.2340.';
    expect(input).toHaveAccessibleDescription(expect.stringContaining(error));
    expect(input).toBeInvalid();
    expect(input).toHaveFocus();
    expect(sent()).toEqual([]);
    await user.type(input, '0');
    expect(screen.queryByText(error)).not.toBeInTheDocument();
    await user.click(saveButton(section));
    await waitFor(() => expect(sent()).toHaveLength(1));
    expect(sent()[0]).toContainEqual({ field_id: 'f3', value: 1.234 });
  });

  it('refuses a half-typed date even when no change was reported', async () => {
    load(metadata({ fields: [dueDate], values: [{ field_id: 'f5', value: '2026-12-23' }] }));
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    const input = within(section).getByLabelText('Fecha factura');
    // jsdom has no half-typed dates; browsers report them like this, with an empty value.
    Object.defineProperty(input, 'validity', { value: { badInput: true } });
    await user.click(saveButton(section));
    expect(
      await screen.findByText('Enter a complete date from the year 1000 onwards.'),
    ).toBeInTheDocument();
    expect(sent()).toEqual([]);
  });

  it('reports a server error once, translated, and keeps the draft', async () => {
    load(metadata());
    m.metadataService.updateDocumentMetadata.mockRejectedValue(refusal('METADATA_INTERNAL_ERROR'));
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.type(textbox(section, 'Proveedor'), 'ACME');
    await user.click(saveButton(section));
    expect(await screen.findAllByText('Server error. Please try again later.')).toHaveLength(1);
    expect(screen.queryByText('server text')).not.toBeInTheDocument();
    expect(textbox(section, 'Proveedor')).toHaveValue('ACME');
  });

  it('keeps drafts through a tab switch, a label change and a failed reload', async () => {
    load(metadata({ fields: [generalField] }));
    m.labelService.getDocumentLabels.mockResolvedValue({
      data: [{ id: 't1', name: 'Factura', color: '#000000' }],
    });
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.type(textbox(section, 'Proveedor'), 'ACME');
    await user.click(screen.getByRole('tab', { name: 'Details' }));
    await user.click(screen.getByRole('tab', { name: 'Metadata' }));
    expect(await screen.findByRole('textbox', { name: 'Proveedor' })).toHaveValue('ACME');

    m.metadataService.getDocumentMetadata.mockRejectedValueOnce(new Error('down'));
    await user.click(screen.getByRole('button', { name: 'Remove Factura' }));
    expect(await screen.findByText("Couldn't load custom metadata.")).toBeInTheDocument();
    expect(screen.getByRole('textbox', { name: 'Proveedor' })).toHaveValue('ACME');
    await user.click(screen.getByRole('button', { name: 'Try again' }));
    await waitFor(() =>
      expect(screen.queryByText("Couldn't load custom metadata.")).not.toBeInTheDocument(),
    );
    expect(screen.getByRole('textbox', { name: 'Proveedor' })).toHaveValue('ACME');
  });

  it('does not let a slow read overwrite a newer save', async () => {
    load(metadata({ values: [{ field_id: 'f1', value: 'old' }] }));
    m.labelService.getDocumentLabels.mockResolvedValue({
      data: [{ id: 't1', name: 'Factura', color: '#000000' }],
    });
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    const slow = deferred<{ data: unknown }>();
    m.metadataService.getDocumentMetadata.mockReturnValueOnce(slow.promise);
    await user.click(screen.getByRole('button', { name: 'Remove Factura' }));
    await waitFor(() => expect(m.metadataService.getDocumentMetadata).toHaveBeenCalledTimes(2));

    const saved = metadata({ values: [{ field_id: 'f1', value: 'new' }] });
    m.metadataService.updateDocumentMetadata.mockResolvedValue({ data: saved });
    m.metadataService.getDocumentMetadata.mockResolvedValue({ data: saved });
    const supplier = textbox(section, 'Proveedor');
    await user.clear(supplier);
    await user.type(supplier, 'new');
    await user.click(saveButton(section));
    expect(await screen.findByText('Metadata saved')).toBeInTheDocument();
    await act(async () =>
      slow.resolve({ data: metadata({ values: [{ field_id: 'f1', value: 'old' }] }) }),
    );
    expect(textbox(section, 'Proveedor')).toHaveValue('new');
  });

  it('keeps what is typed while a save is on its way', async () => {
    load(metadata());
    const answer = deferred<{ data: unknown }>();
    m.metadataService.updateDocumentMetadata.mockReturnValue(answer.promise);
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.type(textbox(section, 'Proveedor'), 'ACME');
    await user.click(saveButton(section));
    await user.type(textbox(section, 'Proveedor'), ' SL{Enter}');
    expect(sent()).toHaveLength(1);
    await act(async () =>
      answer.resolve({ data: metadata({ values: [{ field_id: 'f1', value: 'ACME' }] }) }),
    );
    expect(textbox(section, 'Proveedor')).toHaveValue('ACME SL');
  });

  it('keeps the old text typed again while a save is on its way', async () => {
    load(metadata({ values: [{ field_id: 'f1', value: 'A' }] }));
    const answer = deferred<{ data: unknown }>();
    m.metadataService.updateDocumentMetadata.mockReturnValueOnce(answer.promise);
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    const supplier = textbox(section, 'Proveedor');
    await user.type(supplier, '{Backspace}B');
    await user.click(saveButton(section));
    await user.type(supplier, '{Backspace}A');
    await act(async () =>
      answer.resolve({ data: metadata({ values: [{ field_id: 'f1', value: 'B' }] }) }),
    );
    expect(supplier).toHaveValue('A');
    await user.click(saveButton(section));
    await waitFor(() => expect(sent()).toHaveLength(2));
    expect(sent()[1]).toEqual([{ field_id: 'f1', value: 'A' }]);
  });

  it('keeps the inputs themselves across tabs, for a half-typed date only they know of', async () => {
    load(metadata({ fields: [generalField, dueDate] }));
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    const due = within(section).getByLabelText('Fecha factura');
    await user.click(screen.getByRole('tab', { name: 'Details' }));
    expect(due).not.toBeVisible();
    await user.click(screen.getByRole('tab', { name: 'Metadata' }));
    expect(screen.getByLabelText('Fecha factura')).toBe(due);
    expect(due).toBeVisible();
  });

  it('says that a save failed when another tab is showing', async () => {
    load(metadata());
    let refuse: (error: unknown) => void = () => {};
    m.metadataService.updateDocumentMetadata.mockReturnValue(
      new Promise((_resolve, reject) => (refuse = reject)),
    );
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.type(textbox(section, 'Proveedor'), 'ACME');
    await user.click(saveButton(section));
    await user.click(screen.getByRole('tab', { name: 'Details' }));
    await act(async () => refuse(refusal('METADATA_INTERNAL_ERROR')));
    expect(await screen.findByText('Could not save the metadata.')).toBeInTheDocument();
    await user.click(screen.getByRole('tab', { name: 'Metadata' }));
    expect(screen.getByText('Server error. Please try again later.')).toBeVisible();
  });

  it('edits text with line breaks in a text area, even once the last break is gone', async () => {
    load(metadata({ values: [{ field_id: 'f1', value: 'ACME\nMadrid' }] }));
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    const supplier = textbox(section, 'Proveedor');
    expect(supplier).toHaveValue('ACME\nMadrid');
    await user.type(supplier, ' 28001');
    await user.click(saveButton(section));
    await waitFor(() =>
      expect(sent()).toEqual([[{ field_id: 'f1', value: 'ACME\nMadrid 28001' }]]),
    );
    await user.clear(supplier);
    await user.type(supplier, 'ACME');
    expect(textbox(section, 'Proveedor')).toBe(supplier);
  });

  it("names a field by the document's label when it is not the reader's own", async () => {
    load(
      metadata({
        fields: [field('g', null, 'Amount', 'number'), field('l', 't1', 'Amount', 'number')],
        values: [
          { field_id: 'g', value: 1 },
          { field_id: 'l', value: 2 },
        ],
      }),
    );
    m.labelService.getDocumentLabels.mockResolvedValue({
      data: [{ id: 't1', name: 'Invoice', color: '#000000' }],
    });
    const user = userEvent.setup();
    const section = await openMetadataTab(user, {
      user: { id: 'admin', username: 'root', email: 'r@example.com', role: 'admin' },
    });
    expect(await within(section).findByText('Amount (Invoice)')).toBeInTheDocument();
  });

  it('names the fields that stopped applying and keeps the other drafts', async () => {
    load(metadata({ fields: [generalField, amount] }));
    m.metadataService.updateDocumentMetadata.mockRejectedValue(
      refusal('METADATA_FIELD_NOT_APPLICABLE'),
    );
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.type(textbox(section, 'Proveedor'), 'ACME');
    await user.type(textbox(section, 'Importe'), '12');
    m.metadataService.getDocumentMetadata.mockResolvedValue({ data: metadata() });
    await user.click(saveButton(section));
    expect(
      await screen.findByText(/^Nothing was saved, because this document no longer has: Importe\./),
    ).toBeInTheDocument();
    expect(within(section).queryByRole('textbox', { name: 'Importe' })).not.toBeInTheDocument();
    expect(textbox(section, 'Proveedor')).toHaveValue('ACME');

    m.metadataService.updateDocumentMetadata.mockResolvedValue({ data: metadata() });
    await user.click(saveButton(section));
    await waitFor(() => expect(sent()).toHaveLength(2));
    expect(sent()[1]).toEqual([{ field_id: 'f1', value: 'ACME' }]);
    await waitFor(() => expect(screen.queryByText(/^Nothing was saved/)).not.toBeInTheDocument());
  });

  it('says so when a refused save leaves no fields at all', async () => {
    load(metadata());
    m.metadataService.updateDocumentMetadata.mockRejectedValue(refusal('METADATA_FIELD_NOT_FOUND'));
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.type(textbox(section, 'Proveedor'), 'ACME');
    m.metadataService.getDocumentMetadata.mockResolvedValue({ data: metadata({ fields: [] }) });
    await user.click(saveButton(section));
    expect(await screen.findByText(/no longer has: Proveedor/)).toBeInTheDocument();
  });

  it('tells apart two fields with the same name', async () => {
    load(
      metadata({
        fields: [field('g', null, 'Amount', 'number'), field('l', 't1', 'Amount', 'number')],
      }),
    );
    m.labelService.list.mockResolvedValue({
      data: [{ id: 't1', name: 'Invoice', color: '#000000' }],
    });
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    expect(textbox(section, 'Amount')).toBeInTheDocument();
    expect(
      await within(section).findByRole('textbox', { name: 'Amount (Invoice)' }),
    ).toBeInTheDocument();
  });

  it('shows values for the language without editing controls for another user', async () => {
    load(
      metadata({
        fields: [generalField, amount, dueDate, paid, currency],
        values: [
          { field_id: 'f1', value: 'ACME' },
          { field_id: 'f3', value: 1234.5 },
          { field_id: 'f5', value: '2026-12-23' },
          { field_id: 'f6', value: false },
        ],
      }),
    );
    const user = userEvent.setup();
    const section = await openMetadataTab(user, {
      user: { id: 'other-user', username: 'bob', email: 'b@example.com', role: 'user' },
    });
    for (const text of ['ACME', '1234.5', 'Dec 23, 2026', 'No']) {
      expect(within(section).getByText(text)).toBeInTheDocument();
    }
    expect(within(section).queryByText('Moneda')).not.toBeInTheDocument();
    expect(within(section).queryByRole('button', { name: 'Save' })).not.toBeInTheDocument();
  });

  it('shows a labelled placeholder, retries after a failure and handles documents without fields', async () => {
    load(metadata({ fields: [] }));
    const first = deferred<never>();
    m.metadataService.getDocumentMetadata.mockReturnValueOnce(first.promise);
    const user = userEvent.setup();
    renderDrawer();
    await screen.findByRole('dialog', { name: 'invoice.pdf' });
    await user.click(screen.getByRole('tab', { name: 'Metadata' }));
    expect(screen.getByRole('status', { name: 'Loading document metadata…' })).toBeInTheDocument();
    await act(async () => first.resolve({} as never));
    expect(await screen.findByText("Couldn't load custom metadata.")).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Try again' }));
    expect(
      await screen.findByText('No custom metadata fields for this document.'),
    ).toBeInTheDocument();
  });
});

describe('leaving the drawer with unsaved edits', () => {
  const url = () => screen.getByRole('status', { name: 'location', hidden: true }).textContent;
  const question = () =>
    screen.findByRole('alertdialog', { name: 'Discard unsaved changes?' }, { timeout: 5000 });
  const askedOnReload = () => {
    const event = new Event('beforeunload', { cancelable: true });
    window.dispatchEvent(event);
    return event.defaultPrevented;
  };

  async function edit(user: User) {
    load(metadata());
    const section = await openMetadataTab(user, {
      path: '/documents?document=doc-1',
      list: { ids: ['doc-1', 'doc-2'] },
    });
    await user.type(textbox(section, 'Proveedor'), 'ACME');
    return section;
  }

  it.each([
    ['Escape', (user: User) => user.keyboard('{Escape}')],
    ['the close button', (user: User) => user.click(screen.getByRole('button', { name: 'Close' }))],
  ])('asks before %s closes it, and keeps the draft when told to', async (_name, leave) => {
    const user = userEvent.setup();
    const section = await edit(user);
    await leave(user);
    await user.click(within(await question()).getByRole('button', { name: 'Keep editing' }));
    await waitFor(() => expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument());
    expect(url()).toBe('/documents?document=doc-1');
    expect(textbox(section, 'Proveedor')).toHaveValue('ACME');
    // Focus returns a frame after the question closes; Escape pressed before that is lost.
    const drawer = screen.getByRole('dialog', { name: 'invoice.pdf' });
    await waitFor(() => expect(drawer).toContainElement(document.activeElement as HTMLElement));

    await leave(user);
    await user.click(within(await question()).getByRole('button', { name: 'Discard' }));
    await waitFor(() => expect(url()).toBe('/documents'));
  });

  describe('by an address that changes on its own', () => {
    let go: NavigateFunction;
    const Navigator = () => {
      go = useNavigate();
      return null;
    };
    /** Opens the document over the list, as a click there does. */
    const start = async (user: User) => {
      load(metadata());
      renderDrawer({ path: '/documents', browserHistory: true, extra: <Navigator /> });
      act(() => go('/documents?document=doc-1', { state: { drawers: { document: true } } }));
      await screen.findByRole('dialog', { name: 'invoice.pdf' });
      await user.click(screen.getByRole('tab', { name: 'Metadata' }));
      return screen.findByRole('region', { name: 'Custom metadata' });
    };
    const redirected = () => {
      go('/settings');
      go('/settings/ocr', { replace: true });
    };

    it.each([
      ['Back', () => go(-1), '/documents'],
      ['a link to another page', () => go('/home'), '/home'],
      ['a link that redirects', redirected, '/settings/ocr'],
      [
        'another document in its place',
        () => go('/documents?document=doc-2', { replace: true }),
        '/documents?document=doc-2',
      ],
    ])('asks after %s, and undoes it or lets the edits go', async (_name, leave, destination) => {
      const user = userEvent.setup();
      const section = await start(user);
      const supplier = textbox(section, 'Proveedor');
      await user.type(supplier, 'ACME');
      act(leave);
      const dialog = await question();
      expect(url()).toBe(destination);
      await user.click(within(dialog).getByRole('button', { name: 'Keep editing' }));
      await waitFor(() => expect(url()).toBe('/documents?document=doc-1'));
      await waitFor(() => expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument());
      expect(supplier).toHaveValue('ACME');

      act(leave);
      await user.click(within(await question()).getByRole('button', { name: 'Discard' }));
      await waitFor(() => expect(section).not.toBeInTheDocument());
      expect(url()).toBe(destination);
      expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();
    });

    it.each([
      ['Back', () => go(-1)],
      ['a link that redirects', redirected],
    ])('after staying despite %s, closing returns to the list', async (_name, leave) => {
      const user = userEvent.setup();
      const section = await start(user);
      const supplier = textbox(section, 'Proveedor');
      await user.type(supplier, 'ACME');
      act(leave);
      await user.click(within(await question()).getByRole('button', { name: 'Keep editing' }));
      await waitFor(() => expect(url()).toBe('/documents?document=doc-1'));
      await user.clear(supplier);
      await user.click(screen.getByRole('button', { name: 'Close' }));
      await waitFor(() => expect(url()).toBe('/documents'));
    });

    it('goes at once without edits', async () => {
      const section = await start(userEvent.setup());
      act(() => go(-1));
      await waitFor(() => expect(section).not.toBeInTheDocument());
      expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();
    });
  });

  it('asks about a date that is only half typed', async () => {
    load(metadata({ fields: [dueDate] }));
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    const input = within(section).getByLabelText('Fecha factura');
    Object.defineProperty(input, 'validity', { value: { badInput: true }, configurable: true });
    act(() => input.focus());
    await user.keyboard('1');
    await user.click(screen.getByRole('button', { name: 'Close' }));
    expect(await question()).toBeInTheDocument();
  });

  it('forgets a half-typed date together with the last field', async () => {
    const due = field('f5', 't1', 'Fecha factura', 'date');
    load(metadata({ fields: [due] }));
    m.labelService.getDocumentLabels.mockResolvedValue({
      data: [{ id: 't1', name: 'Factura', color: '#000000' }],
    });
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    const input = within(section).getByLabelText('Fecha factura');
    Object.defineProperty(input, 'validity', { value: { badInput: true } });
    act(() => input.focus());
    await user.keyboard('1');
    expect(askedOnReload()).toBe(true);
    m.metadataService.getDocumentMetadata.mockResolvedValue({ data: metadata({ fields: [] }) });
    await user.click(screen.getByRole('button', { name: 'Remove Factura' }));
    await screen.findByText('No custom metadata fields for this document.');
    expect(askedOnReload()).toBe(false);
  });

  it('names the edits of a removed label also below an earlier save error', async () => {
    load(metadata({ fields: [generalField, invoiceNumber] }));
    m.labelService.getDocumentLabels.mockResolvedValue({
      data: [{ id: 't1', name: 'Factura', color: '#000000' }],
    });
    m.metadataService.updateDocumentMetadata.mockRejectedValue(new Error('offline'));
    const user = userEvent.setup();
    const section = await openMetadataTab(user);
    await user.type(textbox(section, 'Proveedor'), 'ACME');
    await user.click(saveButton(section));
    await screen.findByText('Could not save the metadata.');
    await user.type(textbox(section, 'Nº factura'), 'F-1');
    m.metadataService.getDocumentMetadata.mockResolvedValue({ data: metadata() });
    await user.click(screen.getByRole('button', { name: 'Remove Factura' }));
    expect(await screen.findByText(/no longer has: Nº factura\./)).toBeInTheDocument();
    expect(screen.getByText('Could not save the metadata.')).toBeInTheDocument();
  });

  it('asks before ↓ moves to the next document', async () => {
    const user = userEvent.setup();
    const section = await edit(user);
    act(() => saveButton(section).focus());
    await user.keyboard('{ArrowDown}');
    const dialog = await question();
    expect(url()).toBe('/documents?document=doc-1');
    await user.click(within(dialog).getByRole('button', { name: 'Discard' }));
    await waitFor(() => expect(url()).toBe('/documents?document=doc-2'));
  });

  it('asks about an edit to a field that left with its label, and brings it back', async () => {
    const user = userEvent.setup();
    const invoice = { id: 't1', name: 'Factura', color: '#000000' };
    load(metadata({ fields: [generalField, invoiceNumber] }));
    m.labelService.getDocumentLabels.mockResolvedValue({ data: [invoice] });
    const section = await openMetadataTab(user, { path: '/documents?document=doc-1' });
    await user.type(textbox(section, 'Nº factura'), 'F-1');
    m.metadataService.getDocumentMetadata.mockResolvedValue({ data: metadata() });
    await user.click(screen.getByRole('button', { name: 'Remove Factura' }));
    expect(await screen.findByText(/no longer has: Nº factura\./)).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Close' }));
    await user.click(within(await question()).getByRole('button', { name: 'Keep editing' }));
    await waitFor(() => expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument());

    // A save answers with the fields as they are now: the label is back.
    m.metadataService.updateDocumentMetadata.mockResolvedValue({
      data: metadata({ fields: [generalField, invoiceNumber] }),
    });
    await user.type(textbox(section, 'Proveedor'), 'ACME');
    await user.click(saveButton(section));
    expect(await within(section).findByRole('textbox', { name: 'Nº factura' })).toHaveValue('F-1');
    expect(screen.queryByText(/no longer has/)).not.toBeInTheDocument();
  });

  it.each([
    ['still stored', [{ field_id: 'f2', value: 'F-1' }], true],
    ['cleared elsewhere meanwhile', [], false],
  ])(
    'keeps a cleared value of a field that left with its label: %s',
    async (_name, stored, unsaved) => {
      const user = userEvent.setup();
      const withInvoice = (values: { field_id: string; value: string }[]) =>
        metadata({ fields: [generalField, invoiceNumber], values });
      load(withInvoice([{ field_id: 'f2', value: 'F-1' }]));
      m.labelService.getDocumentLabels.mockResolvedValue({
        data: [{ id: 't1', name: 'Factura', color: '#000000' }],
      });
      const section = await openMetadataTab(user, { path: '/documents?document=doc-1' });
      await user.clear(textbox(section, 'Nº factura'));
      m.metadataService.getDocumentMetadata.mockResolvedValue({ data: metadata() });
      await user.click(screen.getByRole('button', { name: 'Remove Factura' }));
      await screen.findByText(/no longer has: Nº factura\./);

      // Another field is saved; by then the label is back, and its field with what is stored.
      m.metadataService.updateDocumentMetadata.mockResolvedValue({ data: withInvoice(stored) });
      await user.type(textbox(section, 'Proveedor'), 'ACME');
      await user.click(saveButton(section));
      expect(await within(section).findByRole('textbox', { name: 'Nº factura' })).toHaveValue('');
      await waitFor(() => expect(askedOnReload()).toBe(unsaved));
    },
  );

  it('closes at once when the edits were saved', async () => {
    const user = userEvent.setup();
    const section = await edit(user);
    await user.click(saveButton(section));
    await screen.findByText('Metadata saved');
    await user.keyboard('{Escape}');
    await waitFor(() => expect(url()).toBe('/documents'));
  });

  it('asks the browser to confirm a reload only while something is unsaved', async () => {
    const user = userEvent.setup();
    const section = await edit(user);
    expect(askedOnReload()).toBe(true);
    await user.clear(textbox(section, 'Proveedor'));
    expect(askedOnReload()).toBe(false);
  });

  it('asks about an unposted comment too, from any tab', async () => {
    load(metadata());
    const user = userEvent.setup();
    renderDrawer();
    await screen.findByRole('dialog', { name: 'invoice.pdf' });
    await user.click(screen.getByRole('tab', { name: 'Comments' }));
    await user.type(await screen.findByRole('textbox', { name: 'New comment' }), 'Check page 4');
    // Another tab only hides it.
    await user.click(screen.getByRole('tab', { name: 'Details' }));
    await user.click(screen.getByRole('button', { name: 'Close' }));
    expect(await question()).toBeInTheDocument();
  });
});
