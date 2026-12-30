import { useContext, useMemo, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AuthContext, isAdmin } from '../../contexts/AuthContext';
import { BulkRetryModal } from '../../components/BulkRetryModal';
import { documentService } from '../../services/api';
import { labelService } from '../../services/api/labels';
import { BulkActionBar, Button, Dialog, useToast } from '../../ui';
import { BookmarkBorder, Delete, Download, Label as LabelIcon, Refresh, Tune } from '../../ui/icons';
import { LabelSelector, canEditSharedDocumentMetadata, isAssignable, notifyLabelsChanged, toLabelData, type LabelData, type LabelDraft } from '../labels';
import { bulkDeleteResult, toneOf } from '../intake/attention/outcome';
import { BulkMetadataDialog } from './BulkMetadataDialog';
import { displayName, type LibraryRow } from './data';
import type { MetadataFieldsLoader } from './MetadataFieldsState';
import styles from './Library.module.css';

interface BulkActionsProps {
  selected: LibraryRow[];
  onClear: () => void;
  availableLabels: LabelData[];
  onLabelCreated: (label: LabelData) => void;
  /**
   * The user's metadata fields. The bar leaves out the metadata action only when there are none;
   * while they load or after a failure the dialog says so and can try again.
   */
  metadataFields: MetadataFieldsLoader;
  /** Refetch the page after a change that affects many rows. */
  onChanged: () => void;
  /** Called with the ids that were deleted. */
  onDeleted?: (ids: string[]) => void;
  /** Offers "Save as collection" first in the bar (the Search page). */
  onSaveCollection?: () => void;
}

type Open = 'label' | 'metadata' | 'retry' | 'delete' | null;

/** The floating bar for the rows the user ticked, and the dialogs behind its actions. */
export function BulkActions({
  selected,
  onClear,
  availableLabels,
  onLabelCreated,
  metadataFields,
  onChanged,
  onDeleted,
  onSaveCollection,
}: BulkActionsProps) {
  const { t } = useTranslation();
  const toast = useToast();
  const [open, setOpen] = useState<Open>(null);
  const [pickedLabels, setPickedLabels] = useState<LabelData[]>([]);
  const [busy, setBusy] = useState(false);
  const [downloading, setDownloading] = useState(false);
  const downloadingRef = useRef(false);
  const ids = useMemo(() => selected.map((r) => r.id), [selected]);
  const count = selected.length;
  // The context is optional here: a row renders without a session in tests.
  const currentUser = useContext(AuthContext)?.user;
  const currentUserId = currentUser?.id;
  const admin = isAdmin(currentUser);
  // A selected document owned by someone else is shared with the caller: other writes are not
  // allowed, but a contributor of one of its shared labels may edit its metadata. Administrators
  // may delete and retry OCR on any document; labels on another user's document stay owner-only.
  const ownsRow = (row: LibraryRow) =>
    !(row.user_id && currentUserId && row.user_id !== currentUserId);
  const hasForeign = selected.some((row) => !ownsRow(row));
  const canWriteAll = admin || !hasForeign;
  const canEditMetadata = selected.every(
    (row) => ownsRow(row) || canEditSharedDocumentMetadata(row.labels, availableLabels),
  );
  const showsMetadata =
    metadataFields.data?.length !== 0 || selected.some((row) => canEditSharedDocumentMetadata(row.labels, availableLabels));
  // Adding a label needs one the caller may assign; a shared label it only views is offered in
  // the filter but not here.
  const assignableLabels = useMemo(
    () => availableLabels.filter(isAssignable),
    [availableLabels],
  );

  const close = () => {
    if (busy) return;
    setOpen(null);
    setPickedLabels([]);
  };

  const addLabels = async () => {
    setBusy(true);
    try {
      await labelService.bulkAssign(ids, pickedLabels.map((l) => l.id), 'add');
      notifyLabelsChanged();
      toast.show({ title: t('library.bulk.labelled', { count, defaultValue: 'Labels added to {{count}} documents', defaultValue_one: 'Labels added to 1 document' }), tone: 'success' });
      setOpen(null);
      setPickedLabels([]);
      onChanged();
    } catch {
      toast.show({ title: t('library.bulk.labelFailed', 'Could not add the labels'), tone: 'danger' });
    } finally {
      setBusy(false);
    }
  };

  const remove = async () => {
    setBusy(true);
    try {
      const res = await documentService.bulkDelete(ids);
      // Only the documents the server confirms as deleted are reported and passed on.
      const { outcome, deleted, gone } = bulkDeleteResult(res.data, ids);
      if (outcome === 'none') {
        toast.show({ title: t('library.bulk.deleteNone', 'No documents were deleted'), tone: 'danger' });
        return;
      }
      toast.show({
        title:
          outcome === 'all'
            ? t('library.bulk.deleted', { count, defaultValue: '{{count}} documents deleted', defaultValue_one: '1 document deleted' })
            : t('library.bulk.deletedSome', '{{deleted}} of {{requested}} documents deleted', { deleted, requested: count }),
        tone: toneOf(outcome),
      });
      setOpen(null);
      onDeleted?.(ids.filter((id) => gone.has(id)));
      onClear();
      onChanged();
    } catch {
      toast.show({ title: t('library.bulk.deleteFailed', 'Could not delete the documents'), tone: 'danger' });
    } finally {
      setBusy(false);
    }
  };

  // The API has no archive download, so files download one after another. A second press while
  // a batch is running is ignored.
  const download = async () => {
    if (downloadingRef.current) return;
    downloadingRef.current = true;
    setDownloading(true);
    const rows = [...selected];
    let failed = 0;
    for (const row of rows) {
      try {
        await documentService.downloadFile(row.id, displayName(row));
      } catch {
        failed += 1;
      }
    }
    downloadingRef.current = false;
    setDownloading(false);
    const done = rows.length - failed;
    if (done > 0) {
      toast.show({
        title: t('library.bulk.downloaded', { count: done, defaultValue: '{{count}} documents downloaded', defaultValue_one: '1 document downloaded' }),
        tone: 'success',
      });
    }
    if (failed > 0) {
      toast.show({ title: t('library.bulk.downloadFailed', { count: failed, defaultValue: '{{count}} downloads failed', defaultValue_one: '1 download failed' }), tone: 'danger' });
    }
  };

  const createLabel = async (draft: LabelDraft) => {
    const res = await labelService.create(draft);
    const created = toLabelData(res.data);
    onLabelCreated(created);
    notifyLabelsChanged();
    return created;
  };

  return (
    <>
      <BulkActionBar
        count={count}
        onClear={onClear}
        note={
          !admin && hasForeign
            ? canEditMetadata
              ? t(
                  'library.bulk.sharedMetadataNote',
                  'Shared documents only allow download and metadata edits',
                )
              : t(
                  'library.bulk.readOnlyNote',
                  'Shared documents in the selection can only be downloaded',
                )
            : undefined
        }
        actions={[
          ...(onSaveCollection
            ? [{ id: 'collection', label: t('library.collection.action', 'Save as collection'), icon: <BookmarkBorder fontSize="small" />, isDisabled: !canWriteAll, onPress: onSaveCollection }]
            : []),
          { id: 'label', label: t('library.bulk.addLabel', 'Add label'), icon: <LabelIcon fontSize="small" />, isDisabled: hasForeign, onPress: () => setOpen('label') },
          ...(showsMetadata
            ? [{ id: 'metadata', label: t('library.bulk.editMetadata', 'Edit metadata'), icon: <Tune fontSize="small" />, isDisabled: !canEditMetadata, onPress: () => setOpen('metadata') }]
            : []),
          { id: 'retry', label: t('library.bulk.retry', 'Retry OCR'), icon: <Refresh fontSize="small" />, isDisabled: !canWriteAll, onPress: () => setOpen('retry') },
          {
            id: 'download',
            label: downloading ? t('library.bulk.downloading', 'Downloading…') : t('library.bulk.download', 'Download'),
            icon: <Download fontSize="small" />,
            isDisabled: downloading,
            onPress: () => void download(),
          },
          { id: 'delete', label: t('library.bulk.delete', 'Delete'), icon: <Delete fontSize="small" />, tone: 'danger', isDisabled: !canWriteAll, onPress: () => setOpen('delete') },
        ]}
      />

      <Dialog
        isOpen={open === 'label'}
        onOpenChange={(next) => (next ? undefined : close())}
        title={t('library.bulk.addLabelTitle', { count, defaultValue: 'Add labels to {{count}} documents', defaultValue_one: 'Add labels to 1 document' })}
        actions={
          <>
            <Button variant="ghost" onPress={close} isDisabled={busy}>
              {t('library.cancel', 'Cancel')}
            </Button>
            <Button variant="primary" isPending={busy} isDisabled={pickedLabels.length === 0} onPress={() => void addLabels()}>
              {t('library.bulk.apply', 'Add labels')}
            </Button>
          </>
        }
      >
        <div className={styles.dialogBody}>
          <LabelSelector
            label={t('library.columns.labels', 'Labels')}
            selectedLabels={pickedLabels}
            availableLabels={assignableLabels}
            onLabelsChange={setPickedLabels}
            onCreateLabel={createLabel}
          />
        </div>
      </Dialog>

      <Dialog
        role="alertdialog"
        size="sm"
        isOpen={open === 'delete'}
        onOpenChange={(next) => (next ? undefined : close())}
        title={t('library.bulk.deleteTitle', { count, defaultValue: 'Delete {{count}} documents?', defaultValue_one: 'Delete 1 document?' })}
        actions={
          <>
            <Button variant="ghost" onPress={close} isDisabled={busy}>
              {t('library.cancel', 'Cancel')}
            </Button>
            <Button variant="danger" isPending={busy} onPress={() => void remove()}>
              {t('library.bulk.delete', 'Delete')}
            </Button>
          </>
        }
      >
        {t('library.bulk.deleteBody', 'The documents and their text will be removed. This cannot be undone.')}
      </Dialog>

      {open === 'metadata' ? (
        <BulkMetadataDialog
          selected={selected}
          fields={metadataFields}
          labels={availableLabels}
          onClose={() => setOpen(null)}
          onChanged={onChanged}
        />
      ) : null}

      {open === 'retry' ? (
        <BulkRetryModal
          open
          onClose={() => setOpen(null)}
          selectedDocumentIds={ids}
          onSuccess={() => {
            setOpen(null);
            onChanged();
          }}
        />
      ) : null}
    </>
  );
}
