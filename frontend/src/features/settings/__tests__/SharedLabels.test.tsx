import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { groupService } from '../../../services/api/groups';
import { labelService } from '../../../services/api/labels';
import SharedLabels from '../labels/SharedLabels';
import { ok, renderSettings } from './settingsTestUtils';

vi.mock('../../../services/api', async (importOriginal) =>
  (await import('./apiMock')).mockApiModule(importOriginal),
);

vi.mock('../../../services/api/groups', () => ({
  groupService: { list: vi.fn() },
}));

vi.mock('../../../services/api/labels', () => ({
  labelService: {
    list: vi.fn(),
    createShared: vi.fn(),
    listGrants: vi.fn(),
    replaceGrants: vi.fn(),
    remove: vi.fn(),
  },
}));

const base = {
  user_id: null,
  background_color: null,
  icon: null,
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
  document_count: 3,
  source_count: 0,
};

const SHARED = { ...base, id: 'l-shared', name: 'Invoices', description: 'Bills', color: '#0969da', kind: 'shared' as const, my_role: 'contributor' as const };
const PERSONAL = { ...base, id: 'l-mine', name: 'Private', description: null, color: '#d73a49', kind: 'personal' as const, my_role: null, user_id: 'u-admin' };
const GROUP = {
  id: 'g1',
  name: 'Finance',
  description: null,
  created_by: null,
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
  member_count: 1,
};
const GRANT = { label_id: 'l-shared', group_id: 'g1', role: 'viewer' as const, created_at: '2026-01-01T00:00:00Z' };

const render = () => renderSettings(<SharedLabels />, { path: '/settings/labels' });

beforeEach(() => {
  vi.mocked(labelService.list).mockResolvedValue(ok([SHARED, PERSONAL]) as never);
  vi.mocked(labelService.createShared).mockResolvedValue(ok(SHARED) as never);
  vi.mocked(labelService.listGrants).mockResolvedValue(ok([GRANT]) as never);
  vi.mocked(labelService.replaceGrants).mockResolvedValue(ok([GRANT]) as never);
  vi.mocked(labelService.remove).mockResolvedValue(ok(null) as never);
  vi.mocked(groupService.list).mockResolvedValue(ok([GROUP]) as never);
});

describe('SharedLabels', () => {
  it('lists only the shared labels', async () => {
    render();
    const grid = await screen.findByRole('grid', { name: 'Shared labels' });
    expect(within(grid).getByRole('row', { name: /Invoices/ })).toBeInTheDocument();
    expect(within(grid).queryByRole('row', { name: /Private/ })).not.toBeInTheDocument();
  });

  it('creates a shared label', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Create shared label' }));
    const dialog = await screen.findByRole('dialog');
    await user.type(within(dialog).getByRole('textbox', { name: /Name/ }), 'Contracts');
    await user.click(within(dialog).getByRole('button', { name: /^Create/ }));
    await waitFor(() =>
      expect(labelService.createShared).toHaveBeenCalledWith(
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
      expect(labelService.replaceGrants).toHaveBeenCalledWith('l-shared', {
        grants: [{ group_id: 'g1', role: 'viewer' }],
      }),
    );
  });

  it('deletes a shared label after confirming', async () => {
    const user = userEvent.setup();
    render();
    await user.click(await screen.findByRole('button', { name: 'Delete Invoices' }));
    const dialog = await screen.findByRole('alertdialog');
    await user.click(within(dialog).getByRole('button', { name: 'Delete' }));
    await waitFor(() => expect(labelService.remove).toHaveBeenCalledWith('l-shared'));
  });
});
