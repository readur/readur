import { useCallback, useEffect, useRef, useState } from 'react';
import { labelService } from '../../../services/api';
import { isAssignable, notifyLabelsChanged, toLabelData, type LabelData } from '../../labels';

export type NewLabel = Omit<
  LabelData,
  'id' | 'created_at' | 'updated_at' | 'document_count' | 'source_count' | 'kind' | 'my_role'
>;

export interface LabelSaveResult {
  ok: boolean;
  /** After a failure: the labels rolled back to, or null when a newer save kept its own. */
  restored: LabelData[] | null;
}

export interface UseDocumentLabelsResult {
  labels: LabelData[];
  available: LabelData[];
  isLoading: boolean;
  /** The document's labels were read. `save` replaces them all, so before that it refuses. */
  isRead: boolean;
  /** The document's labels could not be read. */
  failed: boolean;
  /** Reads the labels again after a failure. */
  reload: () => void;
  /**
   * Shows `next` at once and saves it. A failed save rolls the labels back to the last ones the
   * server accepted and resolves with those, unless a newer save has started since (an older
   * failure must not undo a newer change); then nothing rolls back and `restored` is null. Refuses
   * without sending anything until `isRead`.
   */
  save: (next: LabelData[]) => Promise<LabelSaveResult>;
  create: (label: NewLabel) => Promise<LabelData>;
}

/** Labels on one document plus the user's label catalogue. */
export function useDocumentLabels(documentId: string | undefined): UseDocumentLabelsResult {
  const [labels, setLabels] = useState<LabelData[]>([]);
  const [available, setAvailable] = useState<LabelData[]>([]);
  const [isLoading, setLoading] = useState(false);
  const [isRead, setRead] = useState(false);
  const [failed, setFailed] = useState(false);
  const [attempt, setAttempt] = useState(0);
  // The newest save started, and the newest labels the server accepted.
  const latest = useRef(0);
  const saved = useRef<LabelData[] | null>(null);
  // A save replaces the whole set, so two on the way at once could land in the wrong order.
  const previousSave = useRef<Promise<unknown>>(Promise.resolve());

  useEffect(() => {
    if (!documentId) return undefined;
    let cancelled = false;
    setLoading(true);
    Promise.allSettled([labelService.getDocumentLabels(documentId), labelService.list(false)]).then(
      ([mine, all]) => {
        if (cancelled) return;
        const read = mine.status === 'fulfilled' && Array.isArray(mine.value?.data);
        setFailed(!read);
        setRead(read);
        if (read) {
          const labels = mine.value.data.map(toLabelData);
          setLabels(labels);
          saved.current = labels;
        }
        if (all.status === 'fulfilled' && Array.isArray(all.value?.data)) {
          // A shared label the caller only views cannot be put on a document.
          setAvailable(all.value.data.map(toLabelData).filter(isAssignable));
        }
        setLoading(false);
      },
    );
    return () => {
      cancelled = true;
    };
  }, [documentId, attempt]);

  const reload = useCallback(() => setAttempt((n) => n + 1), []);

  const save = useCallback(
    async (next: LabelData[]): Promise<LabelSaveResult> => {
      if (!documentId || saved.current === null) return { ok: false, restored: null };
      const seq = ++latest.current;
      setLabels(next);
      const request = previousSave.current.then(() =>
        labelService.setDocumentLabels(
          documentId,
          next.map((l) => l.id),
        ),
      );
      previousSave.current = request.catch(() => {});
      try {
        await request;
        saved.current = next;
        notifyLabelsChanged();
        return { ok: true, restored: null };
      } catch {
        if (latest.current !== seq) return { ok: false, restored: null };
        setLabels(saved.current);
        return { ok: false, restored: saved.current };
      }
    },
    [documentId],
  );

  const create = useCallback(async (label: NewLabel) => {
    const res = await labelService.create(label);
    const created = toLabelData(res.data);
    setAvailable((prev) => [...prev, created]);
    return created;
  }, []);

  return { labels, available, isLoading, isRead, failed, reload, save, create };
}
