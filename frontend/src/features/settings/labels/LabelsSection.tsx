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
import SharedLabels from './SharedLabels';
import styles from './Labels.module.css';
import { useLabels } from './useLabels';

/** Label management: search, cards with usage counts, create/edit/delete. */
export default function LabelsSection() {
  const { t } = useTranslation();
  const isAdmin = useIsAdmin();
  const { loader, createLabel, updateLabel, deleteLabel } = useLabels();
  const [search, setSearch] = useState('');
  const [createOpen, setCreateOpen] = useState(false);
  const [editing, setEditing] = useState<LabelData | null>(null);
  const [toDelete, setToDelete] = useState<LabelData | null>(null);
  // The closing dialog keeps its text while it animates out.
  const shownToDelete = useLastDefined(toDelete);
  // Shared labels are managed by administrators in their own block below.
  const labels = loader.data?.filter((l) => l.kind !== 'shared');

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

  return (
    <div className={shared.stack}>
      <div className={shared.sectionHead}>
        <p className={shared.sectionIntro}>
          {t(
            'settings.labels.intro',
            'Labels organise documents and sources. Counts show how often each label is used.',
          )}
        </p>
        {createButton}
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
              {filtered.map((label) => (
                <LabelCard
                  key={label.id}
                  label={label}
                  onEdit={setEditing}
                  onDelete={setToDelete}
                />
              ))}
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

      {isAdmin ? <SharedLabels /> : null}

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

      <ConfirmDeleteDialog
        isOpen={toDelete !== null}
        onClose={() => setToDelete(null)}
        onDelete={async () => {
          if (toDelete) await deleteLabel(toDelete.id);
        }}
        title={t('labels.dialogs.delete.title')}
      >
        <p>
          {t('labels.dialogs.delete.message', { name: shownToDelete?.name })}
          {(shownToDelete?.document_count || 0) > 0
            ? t('labels.dialogs.delete.inUseWarning', { count: shownToDelete?.document_count })
            : null}
        </p>
        <p>{t('labels.dialogs.delete.metadataWarning')}</p>
      </ConfirmDeleteDialog>
    </div>
  );
}
