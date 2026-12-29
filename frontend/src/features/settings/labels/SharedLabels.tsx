import { useCallback, useEffect, useState, type Key } from 'react';
import { useTranslation } from 'react-i18next';
import {
  ErrorHelper,
  groupService,
  labelService,
  type Group,
  type LabelWithRole,
} from '../../../services/api';
import {
  BoardTable,
  Button,
  Dialog,
  EmptyState,
  IconButton,
  Notice,
  Select,
  SelectItem,
  useToast,
  type BoardColumn,
} from '../../../ui';
import { Add, Delete, Edit } from '../../../ui/icons';
import { LabelCreateDialog, notifyLabelsChanged } from '../../labels';
import { ConfirmDeleteDialog } from '../shared/ConfirmDeleteDialog';
import shared from '../shared/shared.module.css';

type Role = 'viewer' | 'contributor';
interface GrantDraft {
  group_id: string;
  role: Role;
}

const message = (error: unknown, fallback: string) =>
  ErrorHelper.formatErrorForDisplay(error, true).message || fallback;

interface GrantsDialogProps {
  label: LabelWithRole | null;
  groups: Group[];
  onClose: () => void;
  onSaved: () => Promise<void>;
}

/** The groups a shared label grants a role to; saving replaces them all. */
function GrantsDialog({ label, groups, onClose, onSaved }: GrantsDialogProps) {
  const { t } = useTranslation();
  const [grants, setGrants] = useState<GrantDraft[]>([]);
  const [picked, setPicked] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!label) return;
    setPicked(null);
    setError(null);
    labelService
      .listGrants(label.id)
      .then((response) =>
        setGrants(
          (response.data ?? []).map((grant) => ({
            group_id: grant.group_id,
            role: grant.role as Role,
          })),
        ),
      )
      .catch((err) =>
        setError(message(err, t('settings.sharedLabels.loadGrantsFailed', 'Could not load the permissions.'))),
      );
  }, [label?.id, t]);

  if (!label) return null;

  const nameOf = (id: string) => groups.find((group) => group.id === id)?.name ?? id;
  const available = groups.filter((group) => !grants.some((g) => g.group_id === group.id));

  const save = async () => {
    setSaving(true);
    setError(null);
    try {
      await labelService.replaceGrants(label.id, { grants });
      await onSaved();
      onClose();
    } catch (err) {
      setError(message(err, t('settings.sharedLabels.saveFailed', 'Could not save the permissions.')));
    } finally {
      setSaving(false);
    }
  };

  return (
    <Dialog
      isOpen
      onOpenChange={(open) => !open && !saving && onClose()}
      title={t('settings.sharedLabels.permissions', 'Permissions of {{name}}', { name: label.name })}
      actions={
        <>
          <Button variant="ghost" onPress={onClose} isDisabled={saving}>
            {t('common.actions.cancel')}
          </Button>
          <Button variant="primary" onPress={() => void save()} isPending={saving}>
            {t('common.actions.save', 'Save')}
          </Button>
        </>
      }
    >
      <div className={shared.stack}>
        {error ? <Notice tone="danger">{error}</Notice> : null}
        {grants.length === 0 ? (
          <p className={shared.meta}>{t('settings.sharedLabels.noGrants', 'No groups yet')}</p>
        ) : (
          <ul className={shared.stack}>
            {grants.map((grant) => (
              <li key={grant.group_id} className={shared.row}>
                <span>{nameOf(grant.group_id)}</span>
                <Select
                  label={t('settings.sharedLabels.role', 'Role')}
                  selectedKey={grant.role}
                  onSelectionChange={(key: Key | null) =>
                    setGrants((prev) =>
                      prev.map((g) =>
                        g.group_id === grant.group_id ? { ...g, role: String(key) as Role } : g,
                      ),
                    )
                  }
                >
                  <SelectItem id="viewer" textValue={t('settings.sharedLabels.roleViewer', 'Viewer')}>
                    {t('settings.sharedLabels.roleViewer', 'Viewer')}
                  </SelectItem>
                  <SelectItem
                    id="contributor"
                    textValue={t('settings.sharedLabels.roleContributor', 'Contributor')}
                  >
                    {t('settings.sharedLabels.roleContributor', 'Contributor')}
                  </SelectItem>
                </Select>
                <IconButton
                  size="sm"
                  variant="ghost"
                  label={t('settings.sharedLabels.removeGrant', 'Remove {{name}}', {
                    name: nameOf(grant.group_id),
                  })}
                  icon={<Delete fontSize="inherit" />}
                  onPress={() =>
                    setGrants((prev) => prev.filter((g) => g.group_id !== grant.group_id))
                  }
                />
              </li>
            ))}
          </ul>
        )}
        {available.length > 0 ? (
          <div className={shared.row}>
            <Select
              label={t('settings.sharedLabels.group', 'Group')}
              selectedKey={picked}
              onSelectionChange={(key: Key | null) => setPicked(key === null ? null : String(key))}
            >
              {available.map((group) => (
                <SelectItem key={group.id} id={group.id} textValue={group.name}>
                  {group.name}
                </SelectItem>
              ))}
            </Select>
            <Button
              isDisabled={!picked}
              onPress={() => {
                if (!picked) return;
                setGrants((prev) => [...prev, { group_id: picked, role: 'viewer' }]);
                setPicked(null);
              }}
            >
              {t('settings.sharedLabels.addGrant', 'Add group')}
            </Button>
          </div>
        ) : null}
      </div>
    </Dialog>
  );
}

/** Shared labels (categories) for administrators: create them, grant groups a role, delete them. */
export default function SharedLabels() {
  const { t } = useTranslation();
  const toast = useToast();
  const [labels, setLabels] = useState<LabelWithRole[]>([]);
  const [groups, setGroups] = useState<Group[]>([]);
  const [isLoading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [createOpen, setCreateOpen] = useState(false);
  const [grantsFor, setGrantsFor] = useState<LabelWithRole | null>(null);
  const [toDelete, setToDelete] = useState<LabelWithRole | null>(null);

  const reload = useCallback(async () => {
    try {
      const [labelResponse, groupResponse] = await Promise.all([
        labelService.list(true),
        groupService.list(),
      ]);
      setLabels((labelResponse.data ?? []).filter((label) => label.kind === 'shared'));
      setGroups(groupResponse.data ?? []);
      setLoadError(null);
    } catch (err) {
      setLoadError(message(err, t('settings.sharedLabels.loadFailed', 'Failed to load shared labels')));
    } finally {
      setLoading(false);
    }
  }, [t]);

  useEffect(() => {
    void reload();
  }, [reload]);

  const columns: BoardColumn<LabelWithRole>[] = [
    { id: 'name', label: t('settings.groups.name', 'Name'), render: (l) => l.name },
    {
      id: 'description',
      hideOnNarrow: true,
      label: t('settings.groups.description', 'Description'),
      render: (l) => l.description ?? '',
    },
    {
      id: 'documents',
      label: t('settings.sharedLabels.documents', 'Documents'),
      mono: true,
      width: 110,
      render: (l) => l.document_count,
    },
    {
      id: 'actions',
      label: t('settings.userManagement.tableHeaders.actions', 'Actions'),
      width: 120,
      render: (l) => (
        <span className={shared.row}>
          <IconButton
            size="sm"
            label={t('settings.sharedLabels.permissions', 'Permissions of {{name}}', {
              name: l.name,
            })}
            icon={<Edit fontSize="inherit" />}
            onPress={() => setGrantsFor(l)}
          />
          <IconButton
            size="sm"
            variant="ghost"
            label={t('settings.sharedLabels.delete', 'Delete {{name}}', { name: l.name })}
            icon={<Delete fontSize="inherit" />}
            onPress={() => setToDelete(l)}
          />
        </span>
      ),
    },
  ];

  return (
    <section className={shared.stack}>
      <div className={shared.sectionHead}>
        <p className={shared.sectionIntro}>
          {t(
            'settings.sharedLabels.intro',
            'A shared label is a category with no owner. Members of a granted group see every document that carries it; contributors may also put it on their own documents.',
          )}
        </p>
        <Button variant="primary" icon={<Add fontSize="inherit" />} onPress={() => setCreateOpen(true)}>
          {t('settings.sharedLabels.create', 'Create shared label')}
        </Button>
      </div>

      {loadError ? <Notice tone="danger">{loadError}</Notice> : null}

      <BoardTable
        aria-label={t('settings.sharedLabels.title', 'Shared labels')}
        columns={columns}
        rows={labels}
        getRowId={(l) => l.id}
        isLoading={isLoading}
        emptyState={
          <EmptyState
            headingAs="h3"
            title={t('settings.sharedLabels.empty', 'No shared labels yet')}
          />
        }
      />

      <LabelCreateDialog
        open={createOpen}
        onClose={() => setCreateOpen(false)}
        onSubmit={async (draft) => {
          try {
            await labelService.createShared(draft);
          } catch (err) {
            throw new Error(
              message(err, t('settings.sharedLabels.createFailed', 'Could not create the label.')),
            );
          }
          notifyLabelsChanged();
          await reload();
        }}
      />

      <GrantsDialog
        label={grantsFor}
        groups={groups}
        onClose={() => setGrantsFor(null)}
        onSaved={reload}
      />

      <ConfirmDeleteDialog
        isOpen={toDelete !== null}
        onClose={() => setToDelete(null)}
        onDelete={async () => {
          if (!toDelete) return;
          try {
            await labelService.remove(toDelete.id);
          } catch (err) {
            throw new Error(
              message(err, t('settings.sharedLabels.deleteFailed', 'Could not delete the label.')),
            );
          }
          toast.show({
            title: t('settings.sharedLabels.deleted', 'Shared label deleted'),
            tone: 'success',
          });
          notifyLabelsChanged();
          await reload();
        }}
        title={t('settings.sharedLabels.deleteTitle', 'Delete shared label')}
      >
        <p>
          {t('settings.sharedLabels.deleteMessage', {
            name: toDelete?.name,
            defaultValue:
              'Delete {{name}}? It is removed from every document, and those documents stop being shared unless another shared label keeps them visible.',
          })}
        </p>
      </ConfirmDeleteDialog>
    </section>
  );
}
