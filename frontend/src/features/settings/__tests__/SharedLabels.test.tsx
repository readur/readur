import { act, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import LabelsSection from '../labels/LabelsSection';
import { apiMock, ok, renderSettings } from './settingsTestUtils';

vi.mock('../../../services/api/client', async () => {
  const { apiMock: client } = await import('./apiMock');
  return { default: client, api: client };
});

const base = {
  user_id: null,
  background_color: null,
  icon: null,
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
  document_count: 3,
  source_count: 0,
};
const SHARED = {
  ...base,
  id: 'l-shared',
  name: 'Invoices',
  description: 'Bills',
  color: '#0969da',
  kind: 'shared' as const,
  my_role: 'contributor' as const,
};
const PERSONAL = {
  ...base,
  id: 'l-mine',
  name: 'Private',
  description: null,
  color: '#d73a49',
  kind: 'personal' as const,
  my_role: null,
  user_id: 'u-admin',
};
const GROUP = {
  id: 'g1',
  name: 'Finance',
  description: null,
  created_by: null,
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
  member_count: 1,
};
const GRANT = {
  label_id: 'l-shared',
  group_id: 'g1',
  role: 'viewer' as const,
  created_at: '2026-01-01T00:00:00Z',
};

const serve = (grants: (typeof GRANT)[] = [GRANT]) => {
  apiMock.get.mockImplementation((url: string) => {
    if (url === '/labels') return Promise.resolve(ok([SHARED, PERSONAL]));
    if (url === '/labels/l-shared/grants') return Promise.resolve(ok(grants));
    if (url === '/groups') return Promise.resolve(ok([GROUP]));
    return Promise.resolve(ok([]));
  });
};

const render = () => renderSettings(<LabelsSection />, { path: '/settings/labels' });

beforeEach(() => {
  serve();
  apiMock.post.mockResolvedValue(ok(SHARED, 201));
  apiMock.put.mockResolvedValue(ok([GRANT]));
  apiMock.delete.mockResolvedValue(ok(null, 204));
});

describe('LabelsSection: shared labels', () => {
  it('lists shared and personal labels in the same grid', async () => {
    render();
    expect(await screen.findByText('Invoices')).toBeInTheDocument();
    expect(screen.getByText('Private')).toBeInTheDocument();
    const grid = screen.getByRole('list', { name: 'Labels' });
    expect(within(grid).getAllByRole('listitem')).toHaveLength(2);
    expect(within(grid).getByText('Shared')).toBeInTheDocument();
    expect(within(grid).getByText('Personal')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Permissions of Invoices' })).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Permissions of Private' })).not.toBeInTheDocument();
  });

  it('creates a shared label', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Create shared label' }));
    const dialog = await screen.findByRole('dialog');
    await user.type(within(dialog).getByRole('textbox', { name: /Name/ }), 'Contracts');
    await user.click(within(dialog).getByRole('button', { name: /^Create/ }));
    await waitFor(() =>
      expect(apiMock.post).toHaveBeenCalledWith(
        '/labels/shared',
        expect.objectContaining({ name: 'Contracts' }),
      ),
    );
  });

  it('saves the permissions of a shared label', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Permissions of Invoices' }));
    const dialog = await screen.findByRole('dialog', { name: 'Permissions of Invoices' });
    expect(await within(dialog).findByText('Finance')).toBeInTheDocument();
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(apiMock.put).toHaveBeenCalledWith('/labels/l-shared/grants', {
        grants: [{ group_id: 'g1', role: 'viewer' }],
      }),
    );
  });

  it('blocks saving while the grants are still loading', async () => {
    let resolveGrants: (value: unknown) => void = () => undefined;
    const pending = new Promise((resolve) => {
      resolveGrants = resolve;
    });
    apiMock.get.mockImplementation((url: string) => {
      if (url === '/labels') return Promise.resolve(ok([SHARED, PERSONAL]));
      if (url === '/labels/l-shared/grants') return pending;
      if (url === '/groups') return Promise.resolve(ok([GROUP]));
      return Promise.resolve(ok([]));
    });
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Permissions of Invoices' }));
    const dialog = await screen.findByRole('dialog', { name: 'Permissions of Invoices' });
    const save = within(dialog).getByRole('button', { name: 'Save' });
    expect(save).toBeDisabled();
    expect(within(dialog).getByText('Loading permissions…')).toBeInTheDocument();
    await user.click(save);
    expect(apiMock.put).not.toHaveBeenCalled();
    await act(async () => {
      resolveGrants(ok([GRANT]));
    });
    expect(await within(dialog).findByText('Finance')).toBeInTheDocument();
    expect(save).toBeEnabled();
  });

  it('blocks saving when the grants could not be loaded', async () => {
    apiMock.get.mockImplementation((url: string) => {
      if (url === '/labels') return Promise.resolve(ok([SHARED, PERSONAL]));
      if (url === '/labels/l-shared/grants') return Promise.reject(new Error('down'));
      if (url === '/groups') return Promise.resolve(ok([GROUP]));
      return Promise.resolve(ok([]));
    });
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Permissions of Invoices' }));
    const dialog = await screen.findByRole('dialog', { name: 'Permissions of Invoices' });
    await waitFor(() =>
      expect(within(dialog).queryByText('Loading permissions…')).not.toBeInTheDocument(),
    );
    const save = within(dialog).getByRole('button', { name: 'Save' });
    expect(save).toBeDisabled();
    await user.click(save);
    expect(apiMock.put).not.toHaveBeenCalled();
  });

  it('adds a group to the grants', async () => {
    serve([]);
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Permissions of Invoices' }));
    const dialog = await screen.findByRole('dialog', { name: 'Permissions of Invoices' });
    await user.click(within(dialog).getByRole('button', { name: /Group/ }));
    await user.click(await screen.findByRole('option', { name: 'Finance' }));
    await user.click(within(dialog).getByRole('button', { name: 'Add group' }));
    await user.click(within(dialog).getByRole('button', { name: 'Save' }));
    await waitFor(() =>
      expect(apiMock.put).toHaveBeenCalledWith('/labels/l-shared/grants', {
        grants: [{ group_id: 'g1', role: 'viewer' }],
      }),
    );
  });

  it('deletes a shared label after confirming', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Delete label Invoices' }));
    const dialog = await screen.findByRole('alertdialog', { name: 'Delete shared label' });
    await user.click(within(dialog).getByRole('button', { name: 'Delete' }));
    await waitFor(() => expect(apiMock.delete).toHaveBeenCalledWith('/labels/l-shared'));
  });
});
