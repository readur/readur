import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { groupService } from '../../../services/api/groups';
import GroupsSection from '../groups/GroupsSection';
import { adminUser, apiMock, ok, renderSettings } from './settingsTestUtils';

vi.mock('../../../services/api', async (importOriginal) =>
  (await import('./apiMock')).mockApiModule(importOriginal),
);

vi.mock('../../../services/api/groups', () => ({
  groupService: {
    list: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    remove: vi.fn(),
    listMembers: vi.fn(),
    addMember: vi.fn(),
    removeMember: vi.fn(),
  },
}));

const GROUP = {
  id: 'g1',
  name: 'Finance',
  description: 'Invoices',
  created_by: adminUser.id,
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
  member_count: 1,
};

const MEMBER = {
  group_id: 'g1',
  user_id: 'u2',
  username: 'bob',
  email: 'bob@example.com',
  is_active: true,
  added_at: '2026-01-02T00:00:00Z',
};

const render = () => renderSettings(<GroupsSection />, { path: '/settings/groups' });

beforeEach(() => {
  vi.mocked(groupService.list).mockResolvedValue(ok([GROUP]) as never);
  vi.mocked(groupService.create).mockResolvedValue(ok(GROUP) as never);
  vi.mocked(groupService.update).mockResolvedValue(ok(GROUP) as never);
  vi.mocked(groupService.remove).mockResolvedValue(ok(null) as never);
  vi.mocked(groupService.listMembers).mockResolvedValue(ok([MEMBER]) as never);
  vi.mocked(groupService.addMember).mockResolvedValue(ok(null) as never);
  vi.mocked(groupService.removeMember).mockResolvedValue(ok(null) as never);
  apiMock.get.mockResolvedValue(ok([{ id: 'u2', username: 'bob', email: 'bob@example.com' }]));
});

describe('GroupsSection', () => {
  it('lists groups in a table', async () => {
    render();
    const grid = await screen.findByRole('grid', { name: 'Groups' });
    expect(within(grid).getByRole('row', { name: /Finance/ })).toHaveTextContent('Invoices');
  });

  it('shows an empty state when there are no groups', async () => {
    vi.mocked(groupService.list).mockResolvedValue(ok([]) as never);
    render();
    expect(await screen.findByText('No groups yet')).toBeInTheDocument();
  });

  it('creates a group', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Add group' }));
    const dialog = await screen.findByRole('dialog', { name: 'Create group' });
    await user.type(within(dialog).getByRole('textbox', { name: /Name/ }), 'Legal');
    await user.click(within(dialog).getByRole('button', { name: 'Create' }));
    await waitFor(() =>
      expect(groupService.create).toHaveBeenCalledWith({ name: 'Legal', description: undefined }),
    );
  });

  it('refuses an empty name without calling the API', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Add group' }));
    const dialog = await screen.findByRole('dialog', { name: 'Create group' });
    await user.click(within(dialog).getByRole('button', { name: 'Create' }));
    expect(within(dialog).getByText('Enter a name.')).toBeInTheDocument();
    expect(groupService.create).not.toHaveBeenCalled();
  });

  it('renames a group', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Edit Finance' }));
    const dialog = await screen.findByRole('dialog', { name: 'Edit group' });
    const name = within(dialog).getByRole('textbox', { name: /Name/ });
    await user.clear(name);
    await user.type(name, 'Finance 2026');
    await user.click(within(dialog).getByRole('button', { name: 'Update' }));
    await waitFor(() =>
      expect(groupService.update).toHaveBeenCalledWith('g1', {
        name: 'Finance 2026',
        description: 'Invoices',
      }),
    );
  });

  it('clears a group description with an empty string', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Edit Finance' }));
    const dialog = await screen.findByRole('dialog', { name: 'Edit group' });
    await user.clear(within(dialog).getByRole('textbox', { name: 'Description' }));
    await user.click(within(dialog).getByRole('button', { name: 'Update' }));
    await waitFor(() =>
      expect(groupService.update).toHaveBeenCalledWith('g1', {
        name: 'Finance',
        description: '',
      }),
    );
  });

  it('lists the members of a group and removes one', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Members of Finance' }));
    const dialog = await screen.findByRole('dialog', { name: 'Members of Finance' });
    expect(within(dialog).getByText('bob@example.com')).toBeInTheDocument();
    await user.click(within(dialog).getByRole('button', { name: 'Remove bob' }));
    await waitFor(() => expect(groupService.removeMember).toHaveBeenCalledWith('g1', 'u2'));
    // The group's member count on the table behind the dialog follows the change.
    await waitFor(() => expect(groupService.list).toHaveBeenCalledTimes(2));
  });

  it('deletes a group after confirming', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Delete Finance' }));
    const dialog = await screen.findByRole('alertdialog');
    await user.click(within(dialog).getByRole('button', { name: 'Delete' }));
    await waitFor(() => expect(groupService.remove).toHaveBeenCalledWith('g1'));
  });
});
