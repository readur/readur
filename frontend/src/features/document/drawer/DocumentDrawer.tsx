import { lazy, Suspense, useEffect, useId, useMemo, useRef, useState, type Key } from 'react';
import { useTranslation } from 'react-i18next';
import { useSearchParams } from 'react-router-dom';
import { RetryHistoryModal } from '../../../components/RetryHistoryModal';
import { documentService } from '../../../services/api';
import {
  Button,
  EmptyState,
  Notice,
  Skeleton,
  SlideOver,
  SplitHandle,
  Tab,
  TabList,
  TabPanel,
  Tabs,
  TruncatedText,
  useToast,
} from '../../../ui';
import { useAuth } from '../../../contexts/AuthContext';
import { isAdmin } from '../../../auth/roles';
import type { DocumentMetadataValueInput } from '../../../types/generated';
import { acknowledge } from '../../board/litStore';
import { canEditSharedDocumentMetadata, type LabelData } from '../../labels';
import { notifyMetadataChanged } from '../../metadata/metadataData';
import { CommentsPanel, useComments } from '../comments/CommentsPanel';
import { DocumentDetails } from '../details/DocumentDetails';
import { useDocumentMetadata } from '../hooks/useDocumentMetadata';
import { useMetadataDraft } from '../hooks/useMetadataDraft';
import { DeleteDocumentDialog, ProcessedImageDialog } from '../DocumentDialogs';
import { saveBlob } from '../download';
import { fileKind } from '../format';
import { useDocument } from '../hooks/useDocument';
import { useDocumentLabels } from '../hooks/useDocumentLabels';
import { useOcrText } from '../hooks/useOcrText';
import { useRetryHistory } from '../hooks/useRetryHistory';
import { useSourceName } from '../hooks/useSourceName';
import { DocumentViewer } from '../reading/DocumentViewer';
import { OcrTextPanel } from '../reading/OcrTextPanel';
import { SharedLinksManager } from '../sharing/SharedLinksManager';
import {
  notifyDocumentsChanged,
  useDocumentList,
  type DocumentListProvider,
} from './DocumentDrawerContext';
import { DrawerActions, DrawerHead } from './DrawerHead';
import { DrawerLabels } from './DrawerLabels';
import { UnsavedChangesGuard, useUnsavedChanges, type ConfirmLeave } from './UnsavedChanges';
import { PREVIEW_MIN, usePreviewHeight } from './usePreviewHeight';
import { ocrRetryOutcome } from '../../../lib/ocrRetry';
import styles from './DocumentDrawer.module.css';

// Metadata editors are only needed when a document has metadata fields; loading them lazily
// keeps opening other documents light.
const DocumentMetadataEditor = lazy(() => import('../details/DocumentMetadataEditor'));

export type DocumentTab = 'text' | 'details' | 'metadata' | 'comments' | 'links';

/** Stepping through records waits this long before loading a preview, so ↑/↓ stays light. */
export const PREVIEW_DELAY_MS = 200;

export interface DocumentDrawerProps {
  /** The document shown (kept while the drawer animates closed). */
  id: string;
  isOpen: boolean;
  onClose: () => void;
  /** Moves to another document without adding history (↑/↓). */
  onStep: (id: string) => void;
}

/**
 * Everything about one document in a drawer over the current page: status, facts and actions,
 * labels, the file itself, then its text, details, metadata, comments and share links in tabs.
 */
export function DocumentDrawer({ id, isOpen, ...rest }: DocumentDrawerProps) {
  return (
    <UnsavedChangesGuard target={isOpen ? id : null}>
      {(shown, confirmLeave) => (
        <DrawerPanel
          id={shown ?? id}
          isOpen={shown !== null}
          confirmLeave={confirmLeave}
          {...rest}
        />
      )}
    </UnsavedChangesGuard>
  );
}

function DrawerPanel({
  id,
  isOpen,
  onClose,
  onStep,
  confirmLeave,
}: DocumentDrawerProps & { confirmLeave: ConfirmLeave }) {
  const { t } = useTranslation();
  const list = useDocumentList();
  const [tab, setTab] = useState<DocumentTab>('text');
  const [title, setTitle] = useState<string | null>(null);
  const previous = useRef<string | null>(null);
  const stepped = previous.current !== null && previous.current !== id;
  useEffect(() => {
    previous.current = isOpen ? id : null;
  }, [id, isOpen]);
  // A fresh opening starts on the text.
  useEffect(() => {
    if (isOpen) return;
    setTab('text');
  }, [isOpen]);

  const index = list ? list.ids.indexOf(id) : -1;
  const name = title ?? list?.peek?.(id)?.name ?? t('document.drawer.title', 'Document');

  return (
    <SlideOver
      title={<TruncatedText>{name}</TruncatedText>}
      isOpen={isOpen}
      onOpenChange={(open) => !open && confirmLeave(onClose)}
      onNavigate={
        list && index >= 0
          ? (direction) => {
              const next = list.ids[index + (direction === 'next' ? 1 : -1)];
              if (next) confirmLeave(() => onStep(next));
            }
          : undefined
      }
      resizable
      storageKey="document"
      defaultShare={0.6}
      layout="fill"
    >
      <DocumentBody
        key={id}
        id={id}
        list={list}
        tab={tab}
        onTabChange={setTab}
        delayPreview={stepped}
        onTitle={setTitle}
        onClose={onClose}
      />
    </SlideOver>
  );
}

export default DocumentDrawer;

interface DocumentBodyProps {
  id: string;
  list: DocumentListProvider | null;
  tab: DocumentTab;
  onTabChange: (tab: DocumentTab) => void;
  delayPreview: boolean;
  onTitle: (title: string | null) => void;
  onClose: () => void;
}

function DocumentBody({
  id,
  list,
  tab,
  onTabChange,
  delayPreview,
  onTitle,
  onClose,
}: DocumentBodyProps) {
  const { t } = useTranslation();
  const toast = useToast();
  const [params] = useSearchParams();
  const query = params.get('q') ?? '';

  const [awaitingRetry, setAwaitingRetry] = useState(false);
  const { document: doc, state, refresh, reload } = useDocument(id, awaitingRetry);
  const { ocr, state: ocrLoad } = useOcrText(doc);
  const { user } = useAuth();
  const labels = useDocumentLabels(id);
  const metadataState = useDocumentMetadata(id);
  const metadata = metadataState.metadata;
  // The document's labels first: on someone else's document they are not in the catalogue.
  const labelNames = useMemo(
    () => [...labels.labels, ...labels.available],
    [labels.labels, labels.available],
  );
  const metadataDraft = useMetadataDraft(metadataState, labelNames);
  useUnsavedChanges(metadataDraft.isDirty);
  const isOwner = Boolean(user && doc && user.id === doc.user_id);
  // A document shared with the caller through a shared label is read-only for them, except that
  // a contributor of one of its shared labels may edit its metadata.
  const canManage = isOwner || isAdmin(user);
  const canEditMetadata =
    isOwner || canEditSharedDocumentMetadata(labels.labels, labels.available);
  const retry = useRetryHistory(id, `${doc?.ocr_status ?? ''}:${awaitingRetry}`);
  const sourceName = useSourceName(doc?.source_id);
  const comments = useComments(id, { poll: tab === 'comments' });

  // Null once this document is no longer shown.
  const visibleTab = useRef<DocumentTab | null>(tab);
  useEffect(() => {
    visibleTab.current = tab;
    return () => {
      visibleTab.current = null;
    };
  }, [tab]);
  // Tabs with forms stay mounted once opened: a half-typed date or comment lives only in its input.
  const opened = useRef(new Set<DocumentTab>());
  opened.current.add(tab);

  const [retrying, setRetrying] = useState(false);
  const [downloading, setDownloading] = useState(false);
  const [deleteOpen, setDeleteOpen] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const [processedOpen, setProcessedOpen] = useState(false);
  const [historyOpen, setHistoryOpen] = useState(false);
  const [previewReady, setPreviewReady] = useState(!delayPreview);
  const detailsId = useId();
  const previewHeight = usePreviewHeight();
  const previewRef = useRef<HTMLElement>(null);

  useEffect(() => {
    acknowledge('document', id);
  }, [id]);

  useEffect(() => {
    onTitle(doc ? doc.original_filename : null);
  }, [doc, onTitle]);

  useEffect(() => {
    if (previewReady) return undefined;
    const timer = setTimeout(() => setPreviewReady(true), PREVIEW_DELAY_MS);
    return () => clearTimeout(timer);
  }, [previewReady]);

  // Tell the page's list when OCR moves on, so its row's status follows.
  const ocrStatus = doc?.ocr_status;
  const onChanged = list?.onChanged;
  useEffect(() => {
    if (ocrStatus !== undefined) onChanged?.(id, { ocr_status: ocrStatus });
  }, [id, ocrStatus, onChanged]);

  // Stop the post-retry polling once the job has left the failed state (or after a minute).
  useEffect(() => {
    if (!awaitingRetry) return undefined;
    if (ocrStatus && ocrStatus !== 'failed') {
      setAwaitingRetry(false);
      return undefined;
    }
    const timer = setTimeout(() => setAwaitingRetry(false), 60_000);
    return () => clearTimeout(timer);
  }, [awaitingRetry, ocrStatus]);

  if (state === 'loading') {
    return (
      <div
        className={styles.loading}
        role="status"
        aria-label={t('document.loading', 'Loading document')}
      >
        <Skeleton width="60%" height={16} />
        <Skeleton width="40%" height={28} />
        <Skeleton height={240} />
        <Skeleton lines={6} />
      </div>
    );
  }

  if (state === 'notFound' || state === 'error' || !doc) {
    const notFound = state !== 'error';
    return (
      <div className={styles.state}>
        <EmptyState
          headingAs="h3"
          title={
            notFound
              ? t('document.notFound', 'Document not found')
              : t('document.loadFailed', "Couldn't load this document")
          }
          description={
            notFound
              ? t('document.notFoundHint', 'It may have been deleted, or the link is wrong.')
              : t('document.loadFailedHint', 'Check your connection and try again.')
          }
          action={
            <div className={styles.stateActions}>
              {notFound ? null : (
                <Button onPress={reload}>{t('document.retry', 'Try again')}</Button>
              )}
              <Button variant={notFound ? 'primary' : 'secondary'} onPress={onClose}>
                {t('document.drawer.close', 'Close')}
              </Button>
            </div>
          }
        />
      </div>
    );
  }

  const download = async () => {
    setDownloading(true);
    try {
      const res = await documentService.download(doc.id);
      saveBlob(res.data, doc.original_filename);
    } catch {
      toast.show({
        title: t('document.toast.downloadFailed', "Couldn't download the file"),
        tone: 'danger',
      });
    } finally {
      setDownloading(false);
    }
  };

  const retryOcr = async () => {
    setRetrying(true);
    try {
      const res = await documentService.retryOcr(doc.id);
      const outcome = ocrRetryOutcome(res?.data);
      if (outcome === 'refused') {
        toast.show({
          title: t('document.toast.retryFailed', "Couldn't queue OCR again"),
          description: res.data.message,
          tone: 'danger',
        });
        return;
      }
      if (outcome === 'alreadyQueued') {
        toast.show({
          title: t('document.toast.retryAlreadyQueued', 'Already queued for OCR'),
          description: res.data.message,
          tone: 'info',
        });
      } else {
        toast.show({ title: t('document.toast.retryQueued', 'OCR queued again'), tone: 'success' });
      }
      setAwaitingRetry(true);
      await refresh();
    } catch {
      toast.show({
        title: t('document.toast.retryFailed', "Couldn't queue OCR again"),
        tone: 'danger',
      });
    } finally {
      setRetrying(false);
    }
  };

  const deleteDocument = async () => {
    setDeleting(true);
    try {
      await documentService.delete(doc.id);
      toast.show({ title: t('document.toast.deleted', 'Document deleted'), tone: 'success' });
      list?.onDeleted?.(doc.id);
      notifyDocumentsChanged({ deleted: [doc.id] });
      setDeleteOpen(false);
      onClose();
    } catch {
      toast.show({
        title: t('document.toast.deleteFailed', "Couldn't delete the document"),
        tone: 'danger',
      });
      setDeleting(false);
      setDeleteOpen(false);
    }
  };

  const saveLabels = async (next: LabelData[]) => {
    list?.onChanged?.(doc.id, { labels: next });
    const result = await labels.save(next);
    if (result.ok) {
      void metadataState.reload();
      return;
    }
    if (result.restored) list?.onChanged?.(doc.id, { labels: result.restored });
    toast.show({
      title: t('document.toast.labelsFailed', "Couldn't save the labels"),
      tone: 'danger',
    });
  };

  const saveMetadata = async (values: DocumentMetadataValueInput[]) => {
    if (values.length === 0) {
      toast.show({ title: t('metadata.document.noChanges', 'No changes to save'), tone: 'info' });
      return;
    }
    if (!(await metadataDraft.save(values))) {
      // The Metadata tab shows the reason itself.
      if (visibleTab.current !== 'metadata') {
        toast.show({
          title: t('metadata.document.saveFailed', 'Could not save the metadata.'),
          tone: 'danger',
        });
      }
      return;
    }
    notifyMetadataChanged();
    toast.show({ title: t('metadata.document.saved', 'Metadata saved'), tone: 'success' });
  };

  const metadataSkeleton = (
    <Skeleton lines={5} label={t('metadata.loading', 'Loading document metadata…')} />
  );
  const noPreview = fileKind(doc.mime_type) === 'other';

  return (
    <>
      <DrawerHead document={doc} ocr={ocr} sourceName={sourceName} />
      <DrawerLabels
        labels={labels}
        tags={doc.tags ?? []}
        editable={isOwner}
        onSave={(next) => void saveLabels(next)}
      />

      <section
        ref={previewRef}
        className={styles.preview}
        data-compact={noPreview || undefined}
        style={noPreview ? undefined : { height: previewHeight.height }}
        aria-label={t('document.drawer.preview', 'Preview')}
      >
        {previewReady ? (
          <DocumentViewer
            documentId={doc.id}
            filename={doc.original_filename}
            mimeType={doc.mime_type}
            openImageInNewTab
          />
        ) : (
          <Skeleton height="100%" label={t('document.viewer.loading', 'Loading preview')} />
        )}
      </section>
      {noPreview ? null : (
        <SplitHandle
          label={t('document.drawer.resizePreview', 'Resize preview')}
          value={previewHeight.height}
          min={PREVIEW_MIN}
          max={previewHeight.max(previewRef.current?.parentElement?.clientHeight ?? 0)}
          onChange={previewHeight.setHeight}
          onCommit={previewHeight.remember}
        />
      )}

      <Tabs
        className={styles.tabs}
        selectedKey={tab}
        onSelectionChange={(key: Key) => onTabChange(key as DocumentTab)}
      >
        <TabList
          aria-label={t('document.drawer.tabs', 'About this document')}
          className={styles.tabList}
        >
          <Tab id="text">{t('document.tabs.text', 'Text')}</Tab>
          <Tab id="details">{t('document.tabs.details', 'Details')}</Tab>
          <Tab id="metadata">{t('document.tabs.metadata', 'Metadata')}</Tab>
          <Tab id="comments">
            {t('document.tabs.comments', 'Comments')}
            {comments.count > 0 ? (
              <>
                {' '}
                <span className={styles.count}>{comments.count}</span>
              </>
            ) : null}
          </Tab>
          {canManage ? <Tab id="links">{t('document.tabs.links', 'Share links')}</Tab> : null}
        </TabList>
        <TabPanel id="text" className={styles.textPanel}>
          <OcrTextPanel
            document={doc}
            ocr={ocr}
            ocrState={ocrLoad}
            failure={doc.ocr_status === 'failed' ? retry.lastFailure : null}
            initialQuery={query}
          />
        </TabPanel>
        <TabPanel id="details" className={styles.panel}>
          <DocumentDetails
            id={detailsId}
            document={doc}
            ocr={ocr}
            retry={retry}
            onShowRetryHistory={() => setHistoryOpen(true)}
          />
        </TabPanel>
        <TabPanel
          id="metadata"
          className={styles.panel}
          shouldForceMount={opened.current.has('metadata')}
        >
          <div className={styles.detailsStack}>
            {metadata && metadata.fields.length > 0 ? (
              <Suspense fallback={metadataSkeleton}>
                <DocumentMetadataEditor
                  metadata={metadata}
                  draft={metadataDraft}
                  editable={canEditMetadata}
                  onSave={(values) => void saveMetadata(values)}
                />
              </Suspense>
            ) : metadata ? (
              <p className={styles.emptyMetadata}>
                {t('metadata.document.noFields', 'No custom metadata fields for this document.')}
              </p>
            ) : metadataState.isLoading ? (
              metadataSkeleton
            ) : null}
            {metadataDraft.saveError ? (
              <Notice tone="danger">{metadataDraft.saveError}</Notice>
            ) : null}
            {metadataDraft.hiddenEdits.length > 0 ? (
              <Notice tone="warning">
                {t('metadata.document.hiddenEdits', {
                  fields: metadataDraft.hiddenEdits.join(', '),
                  defaultValue:
                    'Not saved, because this document no longer has: {{fields}}. If the fields return, what you entered is still there; closing the document discards it.',
                })}
              </Notice>
            ) : null}
            {metadataState.failed && !metadataState.isLoading ? (
              <Notice
                tone="danger"
                action={
                  <Button size="sm" variant="ghost" onPress={() => void metadataState.reload()}>
                    {t('document.retry', 'Try again')}
                  </Button>
                }
              >
                {t('metadata.document.loadFailed', "Couldn't load custom metadata.")}
              </Notice>
            ) : null}
          </div>
        </TabPanel>
        <TabPanel
          id="comments"
          className={styles.panel}
          shouldForceMount={opened.current.has('comments')}
        >
          <CommentsPanel documentId={doc.id} comments={comments} />
        </TabPanel>
        {canManage ? (
          <TabPanel id="links" className={styles.panel}>
            <SharedLinksManager documentId={doc.id} />
          </TabPanel>
        ) : null}
      </Tabs>

      <DrawerActions
        document={doc}
        isRetrying={retrying}
        isDownloading={downloading}
        canManage={canManage}
        onDownload={download}
        onShare={() => onTabChange('links')}
        onRetry={retryOcr}
        onDelete={() => setDeleteOpen(true)}
        onViewProcessed={() => setProcessedOpen(true)}
      />

      <DeleteDocumentDialog
        filename={doc.original_filename}
        isOpen={deleteOpen}
        isDeleting={deleting}
        onOpenChange={setDeleteOpen}
        onConfirm={deleteDocument}
      />
      <ProcessedImageDialog
        documentId={doc.id}
        isOpen={processedOpen}
        onOpenChange={setProcessedOpen}
      />
      <RetryHistoryModal
        open={historyOpen}
        onClose={() => setHistoryOpen(false)}
        documentId={doc.id}
        documentName={doc.original_filename}
      />
    </>
  );
}
