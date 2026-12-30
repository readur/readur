import { useEffect, useState, type FormEvent, type Key } from 'react';
import { useTranslation } from 'react-i18next';
import type { Group, GroupMember } from '../../../services/api';
import {
  BoardTable,
  Button,
  Dialog,
  EmptyState,
  IconButton,
  Notice,
  Select,
  SelectItem,
  TextField,
  type BoardColumn,
} from '../../../ui';
import { Add, Delete, Edit, Person } from '../../../ui/icons';
import { ConfirmDeleteDialog } from '../shared/ConfirmDeleteDialog';
import shared from '../shared/shared.module.css';
import formStyles from '../form/form.module.css';
import { useUsers } from '../users/useUsers';
import { useGroups, type GroupForm } from './useGroups';
import styles from './Groups.module.css';

const EMPTY_FORM: GroupForm = { name: '', description: '' };

interface GroupDialogProps {
  isOpen: boolean;
  group: Group | null;
  onClose: () => void;
  onSubmit: (form: GroupForm, existing: Group | null) => Promise<void>;
}

function GroupDialog({ isOpen, group, onClose, onSubmit }: GroupDialogProps) {
  const { t } = useTranslation();
  const [form, setForm] = useState<GroupForm>(EMPTY_FORM);
  const [nameError, setNameError] = useState<string | null>(null);
  const [submitError, setSubmitError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!isOpen) return;
    setForm(group ? { name: group.name, description: group.description ?? '' } : EMPTY_FORM);
    setNameError(null);
    setSubmitError(null);
  }, [isOpen, group]);

  const submit = async (e?: FormEvent) => {
    e?.preventDefault();
    if (!form.name.trim()) {
      setNameError(t('settings.groupManagement.nameRequired', 'Enter a name.'));
      return;
    }
    setSaving(true);
    setSubmitError(null);
    try {
      await onSubmit(form, group);
      onClose();
    } catch (err) {
      setSubmitError(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <Dialog
      isOpen={isOpen}
      onOpenChange={(open) => !open && !saving && onClose()}
      title={
        group
          ? t('settings.groupManagement.editTitle', 'Edit group')
          : t('settings.groupManagement.createTitle', 'Create group')
      }
      actions={
        <>
          <Button variant="ghost" onPress={onClose} isDisabled={saving}>
            {t('common.actions.cancel')}
          </Button>
          <Button variant="primary" onPress={() => void submit()} isPending={saving}>
            {group ? t('common.actions.update', 'Update') : t('common.actions.create', 'Create')}
          </Button>
        </>
      }
    >
      <form className={formStyles.form} onSubmit={submit} noValidate>
        <TextField
          label={t('settings.groupManagement.name', 'Name')}
          value={form.name}
          onChange={(value) => setForm((f) => ({ ...f, name: value }))}
          isRequired
          isInvalid={Boolean(nameError)}
          errorMessage={nameError ?? undefined}
          validationBehavior="aria"
          autoFocus
        />
        <TextField
          label={t('settings.groupManagement.description', 'Description')}
          value={form.description}
          onChange={(value) => setForm((f) => ({ ...f, description: value }))}
          validationBehavior="aria"
        />
        {submitError ? <Notice tone="danger">{submitError}</Notice> : null}
      </form>
    </Dialog>
  );
}

interface MembersDialogProps {
  group: Group | null;
  onClose: () => void;
  listMembers: (groupId: string) => Promise<GroupMember[]>;
  addMember: (groupId: string, userId: string) => Promise<void>;
  removeMember: (groupId: string, userId: string) => Promise<void>;
}

function MembersDialog({ group, onClose, listMembers, addMember, removeMember }: MembersDialogProps) {
  const { t } = useTranslation();
  const { users } = useUsers();
  const [members, setMembers] = useState<GroupMember[]>([]);
  const [picked, setPicked] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const reload = async (groupId: string) => {
    try {
      setMembers(await listMembers(groupId));
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  useEffect(() => {
    if (!group) return;
    setPicked(null);
    void reload(group.id);
  }, [group?.id]);

  if (!group) return null;

  const memberIds = new Set(members.map((m) => m.user_id));
  const candidates = users.filter((u) => !memberIds.has(u.id));

  const run = async (action: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    try {
      await action();
      await reload(group.id);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      isOpen
      onOpenChange={(open) => !open && onClose()}
      title={t('settings.groupManagement.membersOf', 'Members of {{name}}', { name: group.name })}
      actions={
        <Button variant="primary" onPress={onClose}>
          {t('common.actions.close', 'Close')}
        </Button>
      }
    >
      <div className={styles.membersDialog}>
        {error ? <Notice tone="danger">{error}</Notice> : null}
        {members.length === 0 ? (
          <p className={shared.meta}>{t('settings.groupManagement.noMembers', 'No members yet')}</p>
        ) : (
          <ul
            className={styles.memberList}
            aria-label={t('settings.groupManagement.members', 'Members')}
          >
            {members.map((member) => (
              <li key={member.user_id} className={styles.memberRow}>
                <span className={styles.memberInfo}>
                  <span className={styles.memberName}>{member.username}</span>
                  <span className={shared.meta}>{member.email}</span>
                </span>
                <IconButton
                  size="sm"
                  variant="ghost"
                  label={t('settings.groupManagement.removeMember', 'Remove {{name}}', {
                    name: member.username,
                  })}
                  icon={<Delete fontSize="inherit" />}
                  isDisabled={busy}
                  onPress={() => void run(() => removeMember(group.id, member.user_id))}
                />
              </li>
            ))}
          </ul>
        )}
        {candidates.length > 0 ? (
          <div className={styles.addMemberRow}>
            <div className={styles.addSelect}>
              <Select
                label={t('settings.groupManagement.addMember', 'Add member')}
                selectedKey={picked}
                onSelectionChange={(key: Key | null) => setPicked(key === null ? null : String(key))}
              >
                {candidates.map((user) => (
                  <SelectItem key={user.id} id={user.id} textValue={user.username}>
                    {user.username}
                  </SelectItem>
                ))}
              </Select>
            </div>
            <Button
              onPress={() => picked && void run(() => addMember(group.id, picked))}
              isDisabled={!picked || busy}
            >
              {t('settings.groupManagement.addMemberButton', 'Add')}
            </Button>
          </div>
        ) : null}
      </div>
    </Dialog>
  );
}

/** Group management for administrators: groups, their members, and deletion. */
export default function GroupsSection() {
  const { t } = useTranslation();
  const {
    groups,
    isLoading,
    loadError,
    saveGroup,
    deleteGroup,
    listMembers,
    addMember,
    removeMember,
  } = useGroups();
  const [editing, setEditing] = useState<{ group: Group | null } | null>(null);
  const [membersOf, setMembersOf] = useState<Group | null>(null);
  const [toDelete, setToDelete] = useState<Group | null>(null);

  const columns: BoardColumn<Group>[] = [
    { id: 'name', label: t('settings.groupManagement.name', 'Name'), render: (g) => g.name },
    {
      id: 'description',
      hideOnNarrow: true,
      label: t('settings.groupManagement.description', 'Description'),
      render: (g) => g.description ?? '',
    },
    {
      id: 'members',
      label: t('settings.groupManagement.members', 'Members'),
      mono: true,
      width: 100,
      render: (g) => g.member_count,
    },
    {
      id: 'actions',
      label: t('settings.userManagement.tableHeaders.actions', 'Actions'),
      width: 140,
      render: (g) => (
        <span className={shared.row}>
          <IconButton
            size="sm"
            label={t('settings.groupManagement.membersOf', 'Members of {{name}}', { name: g.name })}
            icon={<Person fontSize="inherit" />}
            onPress={() => setMembersOf(g)}
          />
          <IconButton
            size="sm"
            label={t('settings.groupManagement.edit', 'Edit {{name}}', { name: g.name })}
            icon={<Edit fontSize="inherit" />}
            onPress={() => setEditing({ group: g })}
          />
          <IconButton
            size="sm"
            variant="ghost"
            label={t('settings.groupManagement.delete', 'Delete {{name}}', { name: g.name })}
            icon={<Delete fontSize="inherit" />}
            onPress={() => setToDelete(g)}
          />
        </span>
      ),
    },
  ];

  return (
    <div className={shared.stack}>
      <div className={shared.sectionHead}>
        <p className={shared.sectionIntro}>
          {t(
            'settings.groupManagement.intro',
            'Groups are sets of accounts. A shared label grants a role to a group, and every member of the group gets it.',
          )}
        </p>
        <Button
          variant="primary"
          icon={<Add fontSize="inherit" />}
          onPress={() => setEditing({ group: null })}
        >
          {t('settings.groupManagement.add', 'Add group')}
        </Button>
      </div>

      {loadError ? <Notice tone="danger">{loadError}</Notice> : null}

      <BoardTable
        aria-label={t('settings.sections.groups', 'Groups')}
        columns={columns}
        rows={groups}
        getRowId={(g) => g.id}
        isLoading={isLoading}
        emptyState={
          <EmptyState headingAs="h3" title={t('settings.groupManagement.empty', 'No groups yet')} />
        }
      />

      <GroupDialog
        isOpen={editing !== null}
        group={editing?.group ?? null}
        onClose={() => setEditing(null)}
        onSubmit={saveGroup}
      />

      <MembersDialog
        group={membersOf}
        onClose={() => setMembersOf(null)}
        listMembers={listMembers}
        addMember={addMember}
        removeMember={removeMember}
      />

      <ConfirmDeleteDialog
        isOpen={toDelete !== null}
        onClose={() => setToDelete(null)}
        onDelete={async () => {
          if (toDelete) await deleteGroup(toDelete);
        }}
        title={t('settings.groupManagement.deleteTitle', 'Delete group')}
      >
        <p>
          {t('settings.groupManagement.deleteMessage', {
            name: toDelete?.name,
            defaultValue:
              'Delete {{name}}? Its members lose access to every shared label the group was granted.',
          })}
        </p>
      </ConfirmDeleteDialog>
    </div>
  );
}
