import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import type { MetadataFieldFacet } from '../../types/generated';
import { useLoader } from '../intake/shared/useLoader';
import { LABELS_CHANGED_EVENT, type LabelData } from '../labels';
import { METADATA_CHANGED_EVENT } from '../metadata/metadataData';
import {
  fetchFacets,
  fetchLabels,
  fetchMetadataFields,
  fetchRows,
  fetchSources,
  isTooManyResults,
  listParams,
  searchParams,
  type LibraryRow,
  type LibrarySource,
  WATCH_SOURCE_TYPE,
} from './data';
import { ocrState } from './format';
import type { MetadataFieldsLoader } from './MetadataFieldsState';
import { mimeTypesFor } from './mime';
import { isSearch, type LibraryQuery, type useLibraryQuery } from './urlState';

export type RowsStatus = 'loading' | 'ready' | 'error' | 'tooMany';

/** How often the page re-reads its rows while one of them is still waiting for or in OCR. */
export const LIBRARY_OCR_POLL_MS = 10_000;

const inOcr = (row: Pick<LibraryRow, 'ocr_status'>) => {
  const state = ocrState(row.ocr_status);
  return state === 'pending' || state === 'processing';
};

const NO_LABELS: LabelData[] = [];
const NO_SOURCES: LibrarySource[] = [];
const NO_FACETS: MetadataFieldFacet[] = [];

/** Filter values: labels, connections, the MIME types present in the library and metadata. */
export function useFacets() {
  const { t } = useTranslation();
  const labels = useLoader(fetchLabels, []);
  const sources = useLoader(fetchSources, []);
  // Without the counts the filters still work, so only a failure to read the fields is shown.
  const counts = useLoader(fetchFacets, []);
  const fields = useLoader(async () => {
    try {
      return await fetchMetadataFields();
    } catch {
      throw new Error(
        t('library.filters.metadataFieldsFailed', 'The metadata fields could not be loaded'),
      );
    }
  }, []);

  const { reload: reloadLabels, setData: setLabels } = labels;
  const { reload: reloadFields } = fields;
  const { reload: reloadCounts } = counts;
  const reloadMetadata = useCallback(async () => {
    await Promise.all([reloadFields(), reloadCounts()]);
  }, [reloadFields, reloadCounts]);

  // Labels changed anywhere, and values saved in the drawer or in bulk, refresh these choices.
  useEffect(() => {
    const onLabelsChanged = () => {
      void reloadLabels();
      void reloadMetadata();
    };
    const onMetadataChanged = () => void reloadMetadata();
    window.addEventListener(LABELS_CHANGED_EVENT, onLabelsChanged);
    window.addEventListener(METADATA_CHANGED_EVENT, onMetadataChanged);
    return () => {
      window.removeEventListener(LABELS_CHANGED_EVENT, onLabelsChanged);
      window.removeEventListener(METADATA_CHANGED_EVENT, onMetadataChanged);
    };
  }, [reloadLabels, reloadMetadata]);

  const addLabel = useCallback(
    (label: LabelData) =>
      setLabels((prev = []) => (prev.some((l) => l.id === label.id) ? prev : [...prev, label])),
    [setLabels],
  );

  return {
    labels: labels.data ?? NO_LABELS,
    addLabel,
    sources: sources.data ?? NO_SOURCES,
    mimeTypes: counts.data?.mimeTypes ?? null,
    mimeReady: counts.data !== undefined || Boolean(counts.error),
    metadataFields: { ...fields, reload: reloadMetadata } satisfies MetadataFieldsLoader,
    metadataFacets: counts.data?.metadataFacets ?? NO_FACETS,
  };
}

/**
 * Goes up when metadata is saved or labels change while `query` filters by metadata: what matches
 * may have changed, as a label's fields apply only to documents that carry the label.
 */
export function useMetadataRevision(query: LibraryQuery): number {
  const [revision, setRevision] = useState(0);
  const active = query.metadata.length > 0;
  useEffect(() => {
    if (!active) return undefined;
    const onChanged = () => setRevision((n) => n + 1);
    const events = [METADATA_CHANGED_EVENT, LABELS_CHANGED_EVENT];
    for (const event of events) window.addEventListener(event, onChanged);
    return () => {
      for (const event of events) window.removeEventListener(event, onChanged);
    };
  }, [active]);
  return revision;
}

/**
 * The current page of rows for the query. A single-character query is not searched (the list
 * shows unsearched), and only the newest request may update the rows.
 */
export function useRows(
  query: LibraryQuery,
  knownMimeTypes: string[] | null,
  mimeReady: boolean,
  enabled = true,
) {
  const [rows, setRows] = useState<LibraryRow[]>([]);
  const [total, setTotal] = useState(0);
  const [status, setStatus] = useState<RowsStatus>('loading');
  const [reloadTick, setReloadTick] = useState(0);
  const metadataRevision = useMetadataRevision(query);
  const latest = useRef(0);
  // Bumped by every load, poll and row patch: a poll's rows apply only if nothing happened since
  // it was sent, so a slow poll cannot bring back older rows or undo a change made in the drawer.
  const changes = useRef(0);

  const mimes = useMemo(
    () => mimeTypesFor(query.types, knownMimeTypes),
    [query.types, knownMimeTypes],
  );
  // Everything that changes the request, as one comparable key.
  const requestKey = useMemo(
    () =>
      JSON.stringify(
        isSearch(query) ? ['s', searchParams(query, mimes)] : ['l', listParams(query, mimes)],
      ),
    [query, mimes],
  );
  // A Type filter needs the MIME list first, so wait for the facets in that case.
  const waiting = !enabled || (query.types.length > 0 && !mimeReady);

  useEffect(() => {
    if (waiting) return;
    const id = ++latest.current;
    changes.current += 1;
    setStatus('loading');
    fetchRows(query, mimes)
      .then((page) => {
        if (id !== latest.current) return;
        setRows(page.rows);
        setTotal(page.total);
        setStatus('ready');
      })
      .catch((error) => {
        if (id !== latest.current) return;
        setRows([]);
        setTotal(0);
        setStatus(isTooManyResults(error) ? 'tooMany' : 'error');
      });
    // requestKey captures query and mimes.
  }, [requestKey, waiting, reloadTick, metadataRevision]);

  // While a row is pending or in OCR, re-read the same page in the background (no loading state)
  // so its status and OCR n/m progress move without a manual refresh.
  const polling = status === 'ready' && !waiting && rows.some(inOcr);
  useEffect(() => {
    if (!polling) return undefined;
    const timer = window.setInterval(() => {
      if (typeof document !== 'undefined' && document.hidden) return;
      const id = ++changes.current;
      fetchRows(query, mimes)
        .then((page) => {
          if (id !== changes.current) return;
          setRows(page.rows);
          setTotal(page.total);
        })
        .catch(() => undefined);
    }, LIBRARY_OCR_POLL_MS);
    return () => window.clearInterval(timer);
    // requestKey captures query and mimes.
  }, [polling, requestKey]);

  const reload = useCallback(() => setReloadTick((n) => n + 1), []);
  const patchRow = useCallback((id: string, patch: Partial<LibraryRow>) => {
    changes.current += 1;
    setRows((prev) => prev.map((r) => (r.id === id ? { ...r, ...patch } : r)));
  }, []);

  return { rows, total, status, reload, patchRow, mimes };
}

/**
 * Goes to the last page when the one in the URL lies beyond it, for example because its documents
 * were just marked as paid under an "unpaid" filter. Back does not return to the empty page.
 */
export function useLastPage({
  query,
  update,
  status,
  rows,
  total,
}: Pick<ReturnType<typeof useLibraryQuery>, 'query' | 'update'> &
  Pick<ReturnType<typeof useRows>, 'status' | 'rows' | 'total'>) {
  const lastPage = Math.ceil(total / query.size);
  const isBeyond = status === 'ready' && rows.length === 0 && total > 0 && query.page > lastPage;
  useEffect(() => {
    if (isBeyond) update({ page: lastPage }, { replace: true });
  }, [isBeyond, lastPage, update]);
}

/** A row's source as people know it: the connection's name, or "Upload". */
export function useSourceName(sources: readonly LibrarySource[]) {
  const { t } = useTranslation();
  const byId = useMemo(() => new Map(sources.map((s) => [s.id, s.name])), [sources]);
  return useCallback(
    (row: Pick<LibraryRow, 'source_id' | 'source_type'>) => {
      if (!row.source_id) {
        return row.source_type === WATCH_SOURCE_TYPE
          ? t('library.source.watch', 'Watch folder')
          : t('library.source.upload', 'Upload');
      }
      return (
        byId.get(row.source_id) ?? row.source_type ?? t('library.source.unknown', 'Connection')
      );
    },
    [byId, t],
  );
}
