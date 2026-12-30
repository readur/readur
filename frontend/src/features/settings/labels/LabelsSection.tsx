import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button, EmptyState, SearchField } from '../../../ui';
import { Add } from '../../../ui/icons';
import LabelCreateDialog from '../../labels/LabelCreateDialog';
import type { LabelData } from '../../labels/Label';
import { useLastDefined } from '../../../lib/useLastDefined';
import { ConfirmDeleteDialog } from '../shared/ConfirmDeleteDialog';
import { LoadErrorNotice } from '../shared/LoadErrorNotice';
import { useIsAdmin } from '../shared/useIsAdmin';
import shared from '../shared/shared.module.css';
import { LabelCard } from './LabelCard';
import { GrantsDialog } from './SharedLabels';
import styles from './Labels.module.css';
import { useLabels } from './useLabels';

/** Label management: search, cards with usage counts, create/edit/delete, and shared permissions. */
export default function LabelsSection() {
  const { t } = useTranslation();
  const isAdmin = useIsAdmin();
  const { loader, createLabel, createSharedLabel, updateLabel, deleteLabel } = useLabels();
  const [search, setSearch] = useState('');
  const [createOpen, setCreateOpen] = useState(false);
  const [createSharedOpen, setCreateSharedOpen] = useState(false);
  const [editing, setEditing] = useState<LabelData | null>(null);
  const [toDelete, setToDelete] = useState<LabelData | null>(null);
  const [grantsFor, setGrantsFor] = useState<LabelData | null>(null);
  // The closing dialog keeps its text while it animates out.
  const shownToDelete = useLastDefined(toDelete);
  // Shared labels are visible to members of a granted group; only administrators may change them.
  const labels = loader.data;

  const q = search.toLowerCase();
  const filtered = labels?.filter(
    (l) => l.name.toLowerCase().includes(q) || (l.description || '').toLowerCase().includes(q),
  );

  if (!labels && !loader.error) {
    return (
      <p className={shared.meta} role="status">
        {t('labels.loading')}
      </p>
    );
  }

  const createButton = (
    <Button variant="primary" icon={<Add fontSize="inherit" />} onPress={() => setCreateOpen(true)}>
      {t('labels.actions.createLabel')}
    </Button>
  );
  const createSharedButton = isAdmin ? (
    <Button
      variant="primary"
      icon={<Add fontSize="inherit" />}
      onPress={() => setCreateSharedOpen(true)}
    >
      {t('settings.sharedLabels.create', 'Create shared label')}
    </Button>
  ) : null;

  return (
    <div className={shared.stack}>
      <div className={shared.sectionHead}>
        <p className={shared.sectionIntro}>
          {t(
            'settings.labels.intro',
            'Labels organise documents and sources. Counts show how often each label is used.',
          )}
        </p>
        <div className={styles.headActions}>
          {createButton}
          {createSharedButton}
        </div>
      </div>

      <LoadErrorNotice loader={loader} />

      {filtered ? (
        <>
          <div className={styles.filters}>
            <SearchField
              aria-label={t('labels.search.placeholder')}
              placeholder={t('labels.search.placeholder')}
              value={search}
              onChange={setSearch}
              className={styles.search}
            />
          </div>

          {filtered.length > 0 ? (
            <ul className={styles.grid} aria-label={t('settings.labels.list', 'Labels')}>
              {filtered.map((label) => {
                const canManage = isAdmin || label.kind !== 'shared';
                return (
                  <LabelCard
                    key={label.id}
                    label={label}
                    onPermissions={
                      isAdmin && label.kind === 'shared' ? setGrantsFor : undefined
                    }
                    onEdit={canManage ? setEditing : undefined}
                    onDelete={canManage ? setToDelete : undefined}
                  />
                );
              })}
            </ul>
          ) : (
            <EmptyState
              headingAs="h3"
              title={t('labels.empty.title')}
              description={
                search ? t('labels.empty.noMatch', { query: search }) : t('labels.empty.noLabels')
              }
              action={
                search ? undefined : (
                  <Button
                    variant="primary"
                    icon={<Add fontSize="inherit" />}
                    onPress={() => setCreateOpen(true)}
                  >
                    {t('labels.empty.createFirst')}
                  </Button>
                )
              }
            />
          )}
        </>
      ) : null}

      <LabelCreateDialog
        open={createOpen || editing !== null}
        onClose={() => {
          setCreateOpen(false);
          setEditing(null);
        }}
        onSubmit={async (data) => {
          if (editing) {
            await updateLabel(editing.id, data);
            setEditing(null);
          } else {
            await createLabel(data);
          }
        }}
        editingLabel={editing ?? undefined}
      />

      {isAdmin ? (
        <LabelCreateDialog
          open={createSharedOpen}
          onClose={() => setCreateSharedOpen(false)}
          onSubmit={async (data) => {
            await createSharedLabel(data);
          }}
        />
      ) : null}

      <GrantsDialog
        label={grantsFor}
        onClose={() => setGrantsFor(null)}
        onSaved={async () => {
          await loader.reload();
        }}
      />

      <ConfirmDeleteDialog
        isOpen={toDelete !== null}
        onClose={() => setToDelete(null)}
        onDelete={async () => {
          if (toDelete) await deleteLabel(toDelete.id);
        }}
        title={
          shownToDelete?.kind === 'shared'
            ? t('settings.sharedLabels.deleteTitle', 'Delete shared label')
            : t('labels.dialogs.delete.title')
        }
      >
        {shownToDelete?.kind === 'shared' ? (
          <p>
            {t('settings.sharedLabels.deleteMessage', {
              name: shownToDelete?.name,
              defaultValue:
                'Delete {{name}}? It is removed from every document, and those documents stop being shared unless another shared label keeps them visible.',
            })}
          </p>
        ) : (
          <>
            <p>
              {t('labels.dialogs.delete.message', { name: shownToDelete?.name })}
              {(shownToDelete?.document_count || 0) > 0
                ? t('labels.dialogs.delete.inUseWarning', { count: shownToDelete?.document_count })
                : null}
            </p>
            <p>{t('labels.dialogs.delete.metadataWarning')}</p>
          </>
        )}
      </ConfirmDeleteDialog>
    </div>
  );
}
