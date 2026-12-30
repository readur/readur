import { act, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import i18n from 'i18next';
import { I18nextProvider } from 'react-i18next';
import { beforeEach, describe, expect, test, vi } from 'vitest';
import '../../../test/test-utils';
import type { MetadataField, MetadataFieldType } from '../../../types/generated';
import { AuthContext } from '../../../contexts/AuthContext';
import { ToastProvider } from '../../../ui';
import { toLabelData, type LabelData } from '../../labels';
import { METADATA_CHANGED_EVENT } from '../../metadata/metadataData';
import { BulkActions } from '../BulkActions';
import { toRow, type LibraryRow } from '../data';
import type { MetadataFieldsLoader } from '../MetadataFieldsState';
import { LABELS, doc, label, loadedFields } from './serviceMocks';

const bulkUpdate = vi.hoisted(() => vi.fn());
const getDocumentMetadata = vi.hoisted(() => vi.fn());

vi.mock('../../../services/api', async () => ({
  ...(await import('./serviceMocks')).apiModule(),
  metadataService: { bulkUpdateDocumentMetadata: bulkUpdate, getDocumentMetadata },
}));
vi.mock('../../../services/api/labels', async () =>
  (await import('./serviceMocks')).labelsModule(),
);
vi.mock('../../../components/BulkRetryModal', async () =>
  (await import('./serviceMocks')).retryModalModule(),
);

const field = (
  id: string,
  name: string,
  field_type: MetadataFieldType,
  label_id: string | null = null,
  options: string[] | null = null,
): MetadataField => ({
  id,
  user_id: 'u1',
  label_id,
  name,
  description: null,
  field_type,
  options,
  created_at: '',
  updated_at: '',
});

const [TAX, HOME] = LABELS;
const paid = field('f-paid', 'Paid', 'boolean');
const supplier = field('f-supplier', 'Supplier', 'text');
const amount = field('f-amount', 'Amount', 'number');
const due = field('f-due', 'Due', 'date');
const taxYear = field('f-year', 'Tax year', 'number', TAX.id);
const room = field('f-room', 'Room', 'text', HOME.id);
const FIELDS = [paid, supplier, amount, due, taxYear, room];

const ROWS = [
  toRow(doc('d1', 'a.pdf', { labels: [TAX, HOME] })),
  toRow(doc('d2', 'b.pdf', { labels: [TAX] })),
];

const HIDDEN_FIELDS =
  'Fields are offered only when they apply to every selected document.';
const VALUE_REQUIRED = 'Enter a value. To remove the current one, choose “Clear the value”.';

type User = ReturnType<typeof userEvent.setup>;

const onChanged = vi.fn();
const onClear = vi.fn();

const auth = {
  user: { id: 'u1', username: 'ada', email: 'ada@example.com', role: 'user' as const },
  loading: false,
  login: async () => {},
  register: async () => {},
  logout: () => {},
};

function ui(
  metadataFields: MetadataFieldsLoader,
  selected: LibraryRow[],
  availableLabels: LabelData[] = LABELS.map(toLabelData),
) {
  return (
    <I18nextProvider i18n={i18n}>
      <ToastProvider>
        <AuthContext.Provider value={auth}>
          <BulkActions
            selected={selected}
            onClear={onClear}
            availableLabels={availableLabels}
            onLabelCreated={() => undefined}
            metadataFields={metadataFields}
            onChanged={onChanged}
          />
        </AuthContext.Provider>
      </ToastProvider>
    </I18nextProvider>
  );
}

async function openDialog(user: User, fields = FIELDS, rows = ROWS) {
  const view = render(ui(loadedFields(fields), rows));
  await user.click(screen.getByRole('button', { name: 'Edit metadata' }));
  const dialog = await screen.findByRole('dialog', { name: /^Edit metadata of/ });
  return { dialog, view };
}

const fieldSelect = (dialog: HTMLElement) => within(dialog).getByRole('button', { name: /Field$/ });

async function chooseField(user: User, dialog: HTMLElement, name: string) {
  await user.click(fieldSelect(dialog));
  await user.click(await screen.findByRole('option', { name }));
}

const press = (user: User, dialog: HTMLElement, name: string) =>
  user.click(within(dialog).getByRole('button', { name }));

const refusal = (code: string) => ({
  response: { status: 400, data: { error: 'server text', code } },
});

/** Runs `action` and returns how often the page was told that metadata changed. */
async function changeEvents(action: () => Promise<void>) {
  const heard = vi.fn();
  window.addEventListener(METADATA_CHANGED_EVENT, heard);
  await action();
  window.removeEventListener(METADATA_CHANGED_EVENT, heard);
  return heard.mock.calls.length;
}

describe('Editing metadata of several documents', () => {
  beforeEach(() => {
    bulkUpdate.mockImplementation(async (ids: string[]) => ({
      data: { documents_updated: ids.length },
    }));
  });

  test('the bar has no metadata action without fields', () => {
    render(ui(loadedFields([]), ROWS));
    expect(screen.getByRole('button', { name: 'Add label' })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Edit metadata' })).not.toBeInTheDocument();
  });

  test('offers general fields and those of labels every document has, and says why others are missing', async () => {
    const user = userEvent.setup();
    const { dialog } = await openDialog(user);
    expect(dialog).toHaveAccessibleName('Edit metadata of 2 documents');
    expect(within(dialog).getByText(HIDDEN_FIELDS)).toBeInTheDocument();
    expect(within(dialog).getByRole('button', { name: 'Apply' })).toBeDisabled();
    await user.click(fieldSelect(dialog));
    const options = await screen.findAllByRole('option');
    expect(options.map((o) => o.textContent)).toEqual([
      'Paid',
      'Supplier',
      'Amount',
      'Due',
      'Tax year',
    ]);
  });

  test('keeps the action when the fields could not be read, and offers to try again', async () => {
    const user = userEvent.setup();
    const reload = vi.fn(async () => undefined);
    const failed = { data: undefined, error: new Error('No fields'), reload };
    const view = render(ui(loadedFields([], failed), ROWS));
    await user.click(screen.getByRole('button', { name: 'Edit metadata' }));
    const dialog = await screen.findByRole('dialog', { name: 'Edit metadata of 2 documents' });
    expect(within(dialog).getByRole('alert')).toHaveTextContent('No fields');
    expect(within(dialog).getByRole('button', { name: 'Apply' })).toBeDisabled();
    await press(user, dialog, 'Try again');
    expect(reload).toHaveBeenCalledTimes(1);
    view.rerender(ui(loadedFields([], { data: undefined, isLoading: true }), ROWS));
    expect(within(dialog).getByRole('status')).toHaveAccessibleName('Loading metadata fields');
    view.rerender(ui(loadedFields(FIELDS), ROWS));
    await chooseField(user, dialog, 'Paid');
    expect(within(dialog).getByRole('button', { name: 'Set Paid on 2 documents' })).toBeEnabled();
  });

  test('offers the fields valid for another owner’s shared document', async () => {
    const user = userEvent.setup();
    const shared = {
      ...label('l-shared', 'Invoices', { kind: 'shared', user_id: null }),
      my_role: 'contributor' as const,
    };
    const ownerField = field('f-owner', 'Contract', 'text');
    const foreignRow = toRow(
      doc('d-shared', 'shared.pdf', { user_id: 'u2', username: 'bob', labels: [shared] }),
    );
    getDocumentMetadata.mockResolvedValue({
      data: { document_id: 'd-shared', fields: [ownerField], values: [] },
    });
    render(ui(loadedFields(FIELDS), [foreignRow], [toLabelData(shared)]));
    await user.click(screen.getByRole('button', { name: 'Edit metadata' }));
    const dialog = await screen.findByRole('dialog', { name: 'Edit metadata of 1 document' });
    await chooseField(user, dialog, 'Contract');
    expect(getDocumentMetadata).toHaveBeenCalledWith('d-shared');
    expect(screen.queryByRole('option', { name: 'Paid' })).not.toBeInTheDocument();
    expect(within(dialog).getByRole('button', { name: 'Set Contract on 1 document' })).toBeEnabled();
  });

  test('says nothing about missing fields when all are offered', async () => {
    const user = userEvent.setup();
    const { dialog } = await openDialog(user, [paid, taxYear]);
    expect(within(dialog).queryByText(HIDDEN_FIELDS)).not.toBeInTheDocument();
  });

  test('explains itself when no field applies to all documents', async () => {
    const user = userEvent.setup();
    const { dialog } = await openDialog(user, [room]);
    expect(within(dialog).getByText('No field applies to all of them')).toBeInTheDocument();
    expect(within(dialog).getByText(HIDDEN_FIELDS)).toBeInTheDocument();
    expect(fieldSelect(dialog)).toBeDisabled();
    expect(within(dialog).getByRole('button', { name: 'Apply' })).toBeDisabled();
  });

  test('sets one value on all documents in one request', async () => {
    const user = userEvent.setup();
    const { dialog } = await openDialog(user);
    await chooseField(user, dialog, 'Paid');
    expect(within(dialog).getByRole('radio', { name: 'Set a value' })).toBeChecked();
    await user.click(within(dialog).getByRole('button', { name: /Value$/ }));
    await user.click(await screen.findByRole('option', { name: 'Yes' }));

    const events = await changeEvents(async () => {
      await press(user, dialog, 'Set Paid on 2 documents');
      expect(await screen.findByText('Paid set on 2 documents')).toBeInTheDocument();
    });

    expect(bulkUpdate.mock.calls).toEqual([[['d1', 'd2'], [{ field_id: 'f-paid', value: true }]]]);
    expect(events).toBe(1);
    expect(onChanged).toHaveBeenCalledTimes(1);
    expect(onClear).not.toHaveBeenCalled();
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  });

  test('clears only after "Clear the value" was chosen', async () => {
    const user = userEvent.setup();
    const { dialog } = await openDialog(user, FIELDS, [ROWS[0]]);
    await chooseField(user, dialog, 'Supplier');
    await user.click(within(dialog).getByRole('radio', { name: 'Clear the value' }));
    expect(within(dialog).queryByRole('textbox')).not.toBeInTheDocument();
    await press(user, dialog, 'Clear Supplier on 1 document');
    expect(await screen.findByText('Supplier cleared on 1 document')).toBeInTheDocument();
    expect(bulkUpdate.mock.calls).toEqual([[['d1'], [{ field_id: 'f-supplier', value: null }]]]);
  });

  test('choosing another field goes back to setting a value and drops the typed one', async () => {
    const user = userEvent.setup();
    const { dialog } = await openDialog(user);
    await chooseField(user, dialog, 'Supplier');
    await user.type(within(dialog).getByRole('textbox', { name: 'Value' }), 'ACME');
    await user.click(within(dialog).getByRole('radio', { name: 'Clear the value' }));
    await chooseField(user, dialog, 'Amount');
    expect(within(dialog).getByRole('radio', { name: 'Set a value' })).toBeChecked();
    expect(within(dialog).getByRole('textbox', { name: 'Value' })).toHaveValue('');
  });

  test.each(['Supplier', 'Paid', 'Due'])('an empty %s is an error, not a clear', async (name) => {
    const user = userEvent.setup();
    const { dialog } = await openDialog(user);
    await chooseField(user, dialog, name);
    await press(user, dialog, `Set ${name} on 2 documents`);
    expect(await within(dialog).findByText(VALUE_REQUIRED)).toBeInTheDocument();
    // For yes/no the visible control is a button, not the hidden native select behind it.
    const control =
      name === 'Paid'
        ? within(dialog).getByRole('button', { name: /Value$/ })
        : within(dialog).getByLabelText('Value');
    expect(control).toHaveFocus();
    expect(bulkUpdate).not.toHaveBeenCalled();
  });

  test('refuses an unreadable number and a half-typed date', async () => {
    const user = userEvent.setup();
    const { dialog } = await openDialog(user);
    await chooseField(user, dialog, 'Amount');
    await user.type(within(dialog).getByRole('textbox', { name: 'Value' }), '12e');
    await press(user, dialog, 'Set Amount on 2 documents');
    expect(await within(dialog).findByText(/^Enter a number/)).toBeInTheDocument();

    await chooseField(user, dialog, 'Due');
    // jsdom has no half-typed dates; browsers report them like this, with an empty value.
    Object.defineProperty(within(dialog).getByLabelText('Value'), 'validity', {
      value: { badInput: true },
    });
    await press(user, dialog, 'Set Due on 2 documents');
    expect(
      await within(dialog).findByText('Enter a complete date from the year 1000 onwards.'),
    ).toBeInTheDocument();
    expect(bulkUpdate).not.toHaveBeenCalled();
  });

  test.each([
    [
      'METADATA_DOCUMENT_NOT_FOUND',
      'A document is not yours or no longer exists. You can only change the metadata of your own documents.',
    ],
    [
      'METADATA_FIELD_NOT_APPLICABLE',
      'This field belongs to a label, and a document does not have that label.',
    ],
    ['METADATA_FIELD_NOT_FOUND', 'This metadata field no longer exists.'],
    ['METADATA_TOO_MANY_DOCUMENTS', 'Too many documents at once. Select fewer and try again.'],
  ])(
    'a refusal with %s keeps the dialog and the value, and refreshes the page',
    async (code, text) => {
      bulkUpdate.mockRejectedValue(refusal(code));
      const user = userEvent.setup();
      const { dialog } = await openDialog(user);
      await chooseField(user, dialog, 'Supplier');
      await user.type(within(dialog).getByRole('textbox', { name: 'Value' }), 'ACME');
      const events = await changeEvents(async () => {
        await press(user, dialog, 'Set Supplier on 2 documents');
        expect(await within(dialog).findByRole('alert')).toHaveTextContent(text);
      });
      expect(within(dialog).getByRole('textbox', { name: 'Value' })).toHaveValue('ACME');
      expect(events).toBe(1);
      expect(onChanged).toHaveBeenCalledTimes(1);
    },
  );

  test('a failed connection keeps the page as it is', async () => {
    bulkUpdate.mockRejectedValue(new Error('network'));
    const user = userEvent.setup();
    const { dialog } = await openDialog(user);
    await chooseField(user, dialog, 'Supplier');
    await user.type(within(dialog).getByRole('textbox', { name: 'Value' }), 'ACME');
    await press(user, dialog, 'Set Supplier on 2 documents');
    expect(await within(dialog).findByRole('alert')).toBeInTheDocument();
    expect(onChanged).not.toHaveBeenCalled();
  });

  test('a chosen field that stops applying has to be chosen again', async () => {
    const user = userEvent.setup();
    const { dialog, view } = await openDialog(user);
    await chooseField(user, dialog, 'Tax year');
    view.rerender(ui(loadedFields(FIELDS), [ROWS[0], { ...ROWS[1], labels: [] }]));
    expect(within(dialog).getByText('Choose a field')).toBeInTheDocument();
    expect(within(dialog).getByRole('button', { name: 'Apply' })).toBeDisabled();
  });

  test('stays open and sends once while the request runs', async () => {
    let finish!: () => void;
    bulkUpdate.mockImplementation(
      () => new Promise((resolve) => (finish = () => resolve({ data: { documents_updated: 2 } }))),
    );
    const user = userEvent.setup();
    const { dialog } = await openDialog(user);
    await chooseField(user, dialog, 'Supplier');
    await user.type(within(dialog).getByRole('textbox', { name: 'Value' }), 'ACME{Enter}{Enter}');
    await user.keyboard('{Escape}');
    expect(screen.getByRole('dialog')).toBe(dialog);
    expect(bulkUpdate).toHaveBeenCalledTimes(1);
    await act(async () => finish());
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  });
});
