import { fireEvent, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import MetadataSection from '../metadata/MetadataSection';
import { apiMock, httpError, ok, plainUser, renderSettings } from './settingsTestUtils';

vi.mock('../../../services/api/client', async () => {
  const { apiMock: client } = await import('./apiMock');
  return { default: client, api: client };
});

const label = {
  id: 't1',
  user_id: 'u-admin',
  name: 'Factura',
  description: 'Invoices from suppliers',
  color: '#0969da',
  background_color: null,
  icon: null,
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
  document_count: 2,
  source_count: 0,
};
const field = (
  id: string,
  labelId: string | null,
  name: string,
  extra: Record<string, unknown> = {},
) => ({
  id,
  user_id: 'u-admin',
  label_id: labelId,
  name,
  description: null,
  field_type: 'text',
  options: null,
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
  ...extra,
});
const mockFields = [
  field('f1', null, 'Proveedor'),
  field('f2', 't1', 'Importe', { field_type: 'number' }),
  field('f3', 't1', 'Moneda', {
    field_type: 'select',
    options: ['EUR', 'USD'],
    description: 'Currency',
  }),
];
const render = () => renderSettings(<MetadataSection />, { path: '/settings/metadata' });

const serveLists = () => {
  apiMock.get.mockImplementation((url: string) =>
    Promise.resolve(
      ok(
        String(url).startsWith('/labels')
          ? [label]
          : String(url).startsWith('/metadata/fields')
            ? mockFields
            : [],
      ),
    ),
  );
};

beforeEach(() => {
  serveLists();
  apiMock.post.mockResolvedValue(ok(mockFields[0], 201));
  apiMock.put.mockResolvedValue(ok(mockFields[0]));
  apiMock.delete.mockResolvedValue(ok(null, 204));
});

describe('MetadataSection', () => {
  it('loads labels with counts and fields, grouped by scope', async () => {
    render();
    const general = await screen.findByRole('region', { name: 'General fields' });
    expect(apiMock.get).toHaveBeenCalledWith('/labels', { params: { include_counts: true } });
    expect(apiMock.get).toHaveBeenCalledWith('/metadata/fields');
    expect(within(general).getByText('Proveedor')).toBeInTheDocument();
    const labelCard = screen.getByText('Factura').closest('li') as HTMLElement;
    expect(within(labelCard).getByText('Importe')).toBeInTheDocument();
    expect(within(labelCard).getByText('Select: EUR, USD')).toBeInTheDocument();
    expect(within(labelCard).getByText('Documents: 2')).toBeInTheDocument();
    expect(within(labelCard).getByText('Fields: 2')).toBeInTheDocument();
    expect(within(labelCard).getByText('Personal')).toBeInTheDocument();
  });

  it('shows shared labels to administrators and lets them add fields to one', async () => {
    const sharedLabel = {
      ...label,
      id: 't-shared',
      name: 'Facturas compartidas',
      user_id: null,
      kind: 'shared',
    };
    apiMock.get.mockImplementation((url: string) =>
      Promise.resolve(
        ok(
          String(url).startsWith('/labels')
            ? [label, sharedLabel]
            : String(url).startsWith('/metadata/fields')
              ? mockFields
              : [],
        ),
      ),
    );
    const user = userEvent.setup();
    render();
    const card = (await screen.findByText('Facturas compartidas')).closest('li') as HTMLElement;
    expect(within(card).getByText('Shared')).toBeInTheDocument();
    await user.click(within(card).getByRole('button', { name: 'Add field' }));
    const dialog = await screen.findByRole('dialog', { name: 'New metadata field' });
    await user.type(within(dialog).getByRole('textbox', { name: 'Name' }), 'Importe');
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(apiMock.post).toHaveBeenCalledWith(
        '/metadata/fields',
        expect.objectContaining({ name: 'Importe', label_id: 't-shared' }),
      ),
    );
  });

  it('shows shared labels and their fields read-only to other users', async () => {
    const sharedLabel = {
      ...label,
      id: 't-shared',
      name: 'Facturas compartidas',
      user_id: null,
      kind: 'shared',
    };
    const sharedField = field('f-shared', 't-shared', 'Proveedor compartido');
    apiMock.get.mockImplementation((url: string) =>
      Promise.resolve(
        ok(
          String(url).startsWith('/labels')
            ? [label, sharedLabel]
            : String(url).startsWith('/metadata/fields')
              ? [...mockFields, sharedField]
              : [],
        ),
      ),
    );
    const user = userEvent.setup();
    renderSettings(<MetadataSection />, { path: '/settings/metadata', user: plainUser });
    const sharedCard = (await screen.findByText('Facturas compartidas')).closest(
      'li',
    ) as HTMLElement;
    expect(within(sharedCard).getByText('Shared')).toBeInTheDocument();
    expect(within(sharedCard).getByText('Proveedor compartido')).toBeInTheDocument();
    expect(within(sharedCard).queryByRole('button', { name: 'Add field' })).not.toBeInTheDocument();
    expect(
      within(sharedCard).queryByRole('button', { name: 'Edit field Proveedor compartido' }),
    ).not.toBeInTheDocument();
    expect(
      within(sharedCard).queryByRole('button', { name: 'Delete field Proveedor compartido' }),
    ).not.toBeInTheDocument();

    // Own labels stay editable, and their field dialog does not offer shared scopes.
    const personalCard = screen.getByText('Factura').closest('li') as HTMLElement;
    await user.click(within(personalCard).getByRole('button', { name: 'Add field' }));
    const dialog = await screen.findByRole('dialog', { name: 'New metadata field' });
    await user.click(within(dialog).getByRole('button', { name: /Applies to/ }));
    expect(await screen.findByRole('option', { name: 'Factura' })).toBeInTheDocument();
    expect(screen.queryByRole('option', { name: 'Facturas compartidas' })).not.toBeInTheDocument();
  });

  it('shows loading, empty and error states', async () => {
    apiMock.get.mockImplementation(() => new Promise(() => {}));
    const { unmount } = render();
    expect(screen.getByRole('status', { name: 'Loading document metadata…' })).toBeInTheDocument();
    unmount();

    apiMock.get.mockResolvedValue(ok([]));
    const empty = renderSettings(<MetadataSection />, { path: '/settings/metadata' });
    expect(
      await screen.findByText(
        'No labels yet. Create labels in the Labels section to attach metadata fields.',
      ),
    ).toBeInTheDocument();
    expect(screen.getByText('No general fields yet.')).toBeInTheDocument();
    empty.unmount();
  });

  it('offers a retry after a failed load instead of claiming there are no fields', async () => {
    const user = userEvent.setup();
    apiMock.get.mockRejectedValue(new Error('API Error'));
    render();
    const notice = await screen.findByRole('alert');
    expect(notice).toHaveTextContent('API Error');
    expect(screen.queryByText('No general fields yet.')).not.toBeInTheDocument();
    expect(screen.queryByText(/^No labels yet/)).not.toBeInTheDocument();

    serveLists();
    await user.click(within(notice).getByRole('button', { name: 'Try again' }));
    expect(await screen.findByText('Proveedor')).toBeInTheDocument();
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });

  it('keeps the lists when a refresh fails, and lets the user dismiss the error', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Delete field Importe' }));
    apiMock.get.mockRejectedValue(new Error('API Error'));
    await user.click(
      within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'Delete' }),
    );
    await waitFor(() => expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument());
    const notice = await screen.findByRole('alert');
    expect(notice).toHaveTextContent('API Error');
    expect(screen.getByText('Proveedor')).toBeInTheDocument();
    expect(screen.getByText('Factura')).toBeInTheDocument();
    await user.click(within(notice).getByRole('button', { name: 'Close' }));
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
  });

  it('keeps the dialog while the first field is saved, then returns focus', async () => {
    const user = userEvent.setup();
    let finishRefresh = () => {};
    const refresh = new Promise<void>((resolve) => {
      finishRefresh = resolve;
    });
    apiMock.get.mockResolvedValue(ok([]));
    render();
    const add = await screen.findByRole('button', { name: 'Add field' });
    await user.click(add);
    const dialog = await screen.findByRole('dialog', { name: 'New metadata field' });
    await user.type(within(dialog).getByRole('textbox', { name: 'Name' }), 'NIF');
    apiMock.get.mockImplementation(() => refresh.then(() => ok([])));
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    await waitFor(() => expect(apiMock.get).toHaveBeenCalledTimes(4));
    expect(dialog).toBeInTheDocument();

    finishRefresh();
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    await waitFor(() => expect(add).toHaveFocus());
  });

  it('creates general fields and label-scoped select fields', async () => {
    const user = userEvent.setup();
    render();
    const general = await screen.findByRole('region', { name: 'General fields' });
    await user.click(within(general).getByRole('button', { name: 'Add field' }));
    let dialog = await screen.findByRole('dialog', { name: 'New metadata field' });
    await user.type(within(dialog).getByRole('textbox', { name: 'Name' }), 'NIF');
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(apiMock.post).toHaveBeenCalledWith(
        '/metadata/fields',
        expect.objectContaining({ name: 'NIF', field_type: 'text', label_id: undefined }),
      ),
    );
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());

    const labelCard = (await screen.findByText('Factura')).closest('li') as HTMLElement;
    await user.click(within(labelCard).getByRole('button', { name: 'Add field' }));
    dialog = await screen.findByRole('dialog', { name: 'New metadata field' });
    await user.type(within(dialog).getByRole('textbox', { name: 'Name' }), 'Moneda');
    await user.click(within(dialog).getByRole('button', { name: /Field type/ }));
    await user.click(await screen.findByRole('option', { name: 'Select' }));
    await user.type(
      within(dialog).getByRole('textbox', { name: 'Options (one per line)' }),
      'EUR\nUSD',
    );
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(apiMock.post).toHaveBeenCalledWith(
        '/metadata/fields',
        expect.objectContaining({
          name: 'Moneda',
          field_type: 'select',
          options: ['EUR', 'USD'],
          label_id: 't1',
        }),
      ),
    );
  });

  it('validates name and select options and shows API errors', async () => {
    const user = userEvent.setup();
    apiMock.post.mockRejectedValue(
      httpError(409, { error: 'duplicate', code: 'METADATA_DUPLICATE_FIELD_NAME' }),
    );
    render();
    const general = await screen.findByRole('region', { name: 'General fields' });
    await user.click(within(general).getByRole('button', { name: 'Add field' }));
    const dialog = await screen.findByRole('dialog', { name: 'New metadata field' });
    const name = within(dialog).getByRole('textbox', { name: 'Name' });
    await user.type(name, 'Proveedor');
    await user.click(within(dialog).getByRole('button', { name: /Field type/ }));
    await user.click(await screen.findByRole('option', { name: 'Select' }));
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    expect(await within(dialog).findByText('Add at least one option.')).toBeInTheDocument();

    fireEvent.change(name, { target: { value: 'x'.repeat(256) } });
    await user.type(
      within(dialog).getByRole('textbox', { name: 'Options (one per line)' }),
      'A\nA',
    );
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    expect(
      await within(dialog).findByText('Names can be at most 255 characters.'),
    ).toBeInTheDocument();
    expect(await within(dialog).findByText('Options must be unique.')).toBeInTheDocument();
    expect(apiMock.post).not.toHaveBeenCalled();

    fireEvent.change(name, { target: { value: 'Proveedor' } });
    fireEvent.change(within(dialog).getByRole('textbox', { name: 'Options (one per line)' }), {
      target: { value: 'A' },
    });
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    expect(
      await within(dialog).findByText('A metadata field with this name already exists'),
    ).toBeInTheDocument();
  });

  it('edits fields keeping type and scope immutable', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Edit field Importe' }));
    const dialog = await screen.findByRole('dialog', { name: 'Edit metadata field' });
    expect(within(dialog).getByRole('button', { name: /Field type/ })).toBeDisabled();
    expect(within(dialog).getByRole('button', { name: /Applies to/ })).toBeDisabled();
    const name = within(dialog).getByRole('textbox', { name: 'Name' });
    await user.clear(name);
    await user.type(name, 'Total');
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(apiMock.put).toHaveBeenCalledWith('/metadata/fields/f2', {
        name: 'Total',
        description: undefined,
        options: undefined,
      }),
    );
  });

  it('leaves the options out when only the name of a select field changed', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Edit field Moneda' }));
    let dialog = await screen.findByRole('dialog', { name: 'Edit metadata field' });
    await user.type(within(dialog).getByRole('textbox', { name: 'Name' }), ' 2');
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    await waitFor(() => expect(apiMock.put).toHaveBeenCalledTimes(1));
    expect(apiMock.put.mock.calls[0][1].options).toBeUndefined();
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());

    await user.click(await screen.findByRole('button', { name: 'Edit field Moneda' }));
    dialog = await screen.findByRole('dialog', { name: 'Edit metadata field' });
    await user.type(
      within(dialog).getByRole('textbox', { name: 'Options (one per line)' }),
      '\nGBP',
    );
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    await waitFor(() => expect(apiMock.put).toHaveBeenCalledTimes(2));
    expect(apiMock.put.mock.calls[1][1].options).toEqual(['EUR', 'USD', 'GBP']);
  });

  it.each([
    ['METADATA_OPTION_IN_USE', 'Options (one per line)'],
    ['METADATA_DUPLICATE_FIELD_NAME', 'Name'],
    ['METADATA_DESCRIPTION_TOO_LONG', 'Description (optional)'],
  ])('shows %s on the field it is about', async (code, fieldName) => {
    const user = userEvent.setup();
    apiMock.put.mockRejectedValue(httpError(400, { error: 'refused', code }));
    render();
    await user.click(await screen.findByRole('button', { name: 'Edit field Moneda' }));
    const dialog = await screen.findByRole('dialog', { name: 'Edit metadata field' });
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(within(dialog).getByRole('textbox', { name: fieldName })).toBeInvalid(),
    );
    expect(within(dialog).queryByRole('alert')).not.toBeInTheDocument();
  });

  it('deletes a field and keeps the dialog open on failure', async () => {
    const user = userEvent.setup();
    apiMock.delete.mockRejectedValueOnce(
      httpError(409, { error: 'in use', code: 'METADATA_OPTION_IN_USE' }),
    );
    render();
    await user.click(await screen.findByRole('button', { name: 'Delete field Proveedor' }));
    let dialog = await screen.findByRole('alertdialog', { name: 'Delete metadata field' });
    await user.click(within(dialog).getByRole('button', { name: 'Delete' }));
    expect(
      await within(dialog).findByText(/^Documents still use an option you removed or renamed\./),
    ).toBeInTheDocument();
    await user.click(within(dialog).getByRole('button', { name: 'Cancel' }));
    expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument();

    await user.click(await screen.findByRole('button', { name: 'Delete field Proveedor' }));
    dialog = await screen.findByRole('alertdialog');
    await user.click(within(dialog).getByRole('button', { name: 'Delete' }));
    await waitFor(() => expect(apiMock.delete).toHaveBeenCalledWith('/metadata/fields/f1'));
    await waitFor(() => expect(screen.queryByRole('alertdialog')).not.toBeInTheDocument());
  });

  it('refreshes the list when the edited field was deleted elsewhere', async () => {
    const user = userEvent.setup();
    apiMock.put.mockRejectedValue(
      httpError(404, { error: 'gone', code: 'METADATA_FIELD_NOT_FOUND' }),
    );
    render();
    await user.click(await screen.findByRole('button', { name: 'Edit field Proveedor' }));
    const dialog = await screen.findByRole('dialog');
    await user.type(within(dialog).getByRole('textbox', { name: 'Name' }), ' 2');
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    await waitFor(() => expect(apiMock.get).toHaveBeenCalledTimes(4));
    expect(dialog).toBeInTheDocument();
  });

  it('closes the dialog and refreshes when the field was already deleted', async () => {
    const user = userEvent.setup();
    apiMock.delete.mockRejectedValue(
      httpError(404, { error: 'gone', code: 'METADATA_FIELD_NOT_FOUND' }),
    );
    render();
    await user.click(await screen.findByRole('button', { name: 'Delete field Proveedor' }));
    await user.click(
      within(await screen.findByRole('alertdialog')).getByRole('button', { name: 'Delete' }),
    );
    expect(await screen.findByText('This field was already deleted.')).toBeInTheDocument();
    // The toast is an alertdialog too, so ask for the confirmation by name.
    await waitFor(() =>
      expect(
        screen.queryByRole('alertdialog', { name: 'Delete metadata field' }),
      ).not.toBeInTheDocument(),
    );
    expect(apiMock.get).toHaveBeenCalledTimes(4);
  });
});
