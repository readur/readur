import { useCallback, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { ErrorHelper, groupService, type Group, type GroupMember } from '../../../services/api';
import { useToast } from '../../../ui';

export interface GroupForm {
  name: string;
  description: string;
}

/** Groups and their members, for the administrator's Groups settings. */
export function useGroups() {
  const { t } = useTranslation();
  const toast = useToast();
  const [groups, setGroups] = useState<Group[]>([]);
  const [isLoading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const response = await groupService.list();
      setGroups(Array.isArray(response.data) ? response.data : []);
      setLoadError(null);
    } catch {
      setLoadError(t('settings.groupManagement.loadFailed', 'Failed to load groups'));
    } finally {
      setLoading(false);
    }
  }, [t]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const message = (error: unknown, fallback: string) =>
    ErrorHelper.formatErrorForDisplay(error, true).message || fallback;

  /** Resolves on success; rejects with the display message so a dialog can show it inline. */
  const saveGroup = async (form: GroupForm, existing: Group | null) => {
    const description = form.description.trim();
    const data = {
      name: form.name.trim(),
      // An empty string clears the description on an update; an omitted field leaves it as is.
      description: existing ? description : description || undefined,
    };
    try {
      if (existing) await groupService.update(existing.id, data);
      else await groupService.create(data);
    } catch (error) {
      throw new Error(message(error, t('settings.groupManagement.saveFailed', 'Could not save the group.')));
    }
    toast.show({
      title: existing
        ? t('settings.groupManagement.updated', 'Group updated')
        : t('settings.groupManagement.created', 'Group created'),
      tone: 'success',
    });
    await refresh();
  };

  const deleteGroup = async (group: Group) => {
    try {
      await groupService.remove(group.id);
    } catch (error) {
      throw new Error(
        message(error, t('settings.groupManagement.deleteFailed', 'Could not delete the group.')),
      );
    }
    toast.show({ title: t('settings.groupManagement.deleted', 'Group deleted'), tone: 'success' });
    await refresh();
  };

  const listMembers = async (groupId: string): Promise<GroupMember[]> => {
    const response = await groupService.listMembers(groupId);
    return Array.isArray(response.data) ? response.data : [];
  };

  const addMember = async (groupId: string, userId: string) => {
    try {
      await groupService.addMember(groupId, { user_id: userId });
    } catch (error) {
      throw new Error(
        message(error, t('settings.groupManagement.addMemberFailed', 'Could not add the member.')),
      );
    }
    // The group's member count is on the table behind the dialog.
    await refresh();
  };

  const removeMember = async (groupId: string, userId: string) => {
    try {
      await groupService.removeMember(groupId, userId);
    } catch (error) {
      throw new Error(
        message(
          error,
          t('settings.groupManagement.removeMemberFailed', 'Could not remove the member.'),
        ),
      );
    }
    await refresh();
  };

  return {
    groups,
    isLoading,
    loadError,
    refresh,
    saveGroup,
    deleteGroup,
    listMembers,
    addMember,
    removeMember,
  };
}
