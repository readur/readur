import { useEffect, useState, type Key } from 'react';
import { useTranslation } from 'react-i18next';
import {
  ErrorHelper,
  groupService,
  labelService,
  type Group,
} from '../../../services/api';
import { Button, Dialog, IconButton, Notice, Select, SelectItem } from '../../../ui';
import { Delete } from '../../../ui/icons';
import type { LabelData } from '../../labels';
import shared from '../shared/shared.module.css';
import styles from './Labels.module.css';

type Role = 'viewer' | 'contributor';
interface GrantDraft {
  group_id: string;
  role: Role;
}

const message = (error: unknown, fallback: string) =>
  ErrorHelper.formatErrorForDisplay(error, true).message || fallback;

export interface GrantsDialogProps {
  label: LabelData | null;
  onClose: () => void;
  onSaved: () => Promise<void>;
}

/** The groups a shared label grants a role to; saving replaces them all. */
export function GrantsDialog({ label, onClose, onSaved }: GrantsDialogProps) {
  const { t } = useTranslation();
  const [groups, setGroups] = useState<Group[]>([]);
  const [grants, setGrants] = useState<GrantDraft[]>([]);
  const [picked, setPicked] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  // Saving replaces every grant, so it stays blocked until the current ones were read.
  const [loaded, setLoaded] = useState(false);

  useEffect(() => {
    if (!label) return undefined;
    let active = true;
    setPicked(null);
    setError(null);
    setLoaded(false);
    setGrants([]);
    setGroups([]);
    Promise.all([labelService.listGrants(label.id), groupService.list()])
      .then(([grantsResponse, groupsResponse]) => {
        if (!active) return;
        setGroups(groupsResponse.data ?? []);
        setGrants(
          (grantsResponse.data ?? []).map((grant) => ({
            group_id: grant.group_id,
            role: grant.role as Role,
          })),
        );
        setLoaded(true);
      })
      .catch((err) => {
        if (active) {
          setError(
            message(err, t('settings.sharedLabels.loadGrantsFailed', 'Could not load the permissions.')),
          );
        }
      });
    return () => {
      active = false;
    };
  }, [label?.id, t]);

  if (!label) return null;

  const nameOf = (id: string) => groups.find((group) => group.id === id)?.name ?? id;
  const available = groups.filter((group) => !grants.some((g) => g.group_id === group.id));

  const save = async () => {
    if (!loaded) return;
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
          <Button
            variant="primary"
            onPress={() => void save()}
            isPending={saving}
            isDisabled={!loaded}
          >
            {t('common.actions.save', 'Save')}
          </Button>
        </>
      }
    >
      <div className={styles.grantsDialog}>
        {error ? <Notice tone="danger">{error}</Notice> : null}
        {!loaded ? (
          error ? null : (
            <p className={shared.meta}>
              {t('settings.sharedLabels.loadingGrants', 'Loading permissions…')}
            </p>
          )
        ) : grants.length === 0 ? (
          <p className={shared.meta}>
            {t('settings.sharedLabels.noGrants', 'No groups have access yet')}
          </p>
        ) : (
          <ul className={styles.grantList}>
            {grants.map((grant) => (
              <li key={grant.group_id} className={styles.grantRow}>
                <span className={styles.grantName}>{nameOf(grant.group_id)}</span>
                <Select
                  className={styles.grantRole}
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
        {loaded && available.length > 0 ? (
          <div className={styles.addGrantRow}>
            <div className={styles.addGrantSelect}>
              <Select
                label={t('settings.sharedLabels.group', 'Group')}
                placeholder={t('settings.sharedLabels.selectGroup', 'Select a group')}
                selectedKey={picked}
                onSelectionChange={(key: Key | null) =>
                  setPicked(key === null ? null : String(key))
                }
              >
                {available.map((group) => (
                  <SelectItem key={group.id} id={group.id} textValue={group.name}>
                    {group.name}
                  </SelectItem>
                ))}
              </Select>
            </div>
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
