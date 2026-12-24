import { useCallback, useEffect, useState } from 'react';
import {
  metadataService,
  type DocumentMetadataResponse,
  type SetDocumentMetadataRequest,
} from '../../../services/api';

export type DocumentMetadataLoadState = 'loading' | 'ready' | 'error';

export interface UseDocumentMetadataResult {
  metadata: DocumentMetadataResponse | null;
  state: DocumentMetadataLoadState;
  retry: () => void;
  /** Reloads the applicable fields and values, for example after labels change. */
  reload: () => void;
  /** Saves the values atomically and replaces the local copy with the server's answer. */
  save: (request: SetDocumentMetadataRequest) => Promise<DocumentMetadataResponse>;
}

function isMetadataResponse(value: unknown): value is DocumentMetadataResponse {
  if (!value || typeof value !== 'object') return false;
  const candidate = value as Partial<DocumentMetadataResponse>;
  return (
    typeof candidate.document_id === 'string' &&
    Array.isArray(candidate.fields) &&
    Array.isArray(candidate.values)
  );
}

/**
 * Custom metadata of one document (applicable fields and values). Loads once per document;
 * `retry` reloads after an error.
 */
export function useDocumentMetadata(documentId: string | undefined): UseDocumentMetadataResult {
  const [metadata, setMetadata] = useState<DocumentMetadataResponse | null>(null);
  const [state, setState] = useState<DocumentMetadataLoadState>('loading');
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    if (!documentId) {
      setMetadata(null);
      setState('error');
      return undefined;
    }
    let cancelled = false;
    setState('loading');
    metadataService
      .getDocumentMetadata(documentId)
      .then((response) => {
        if (cancelled) return;
        if (isMetadataResponse(response?.data)) {
          setMetadata(response.data);
          setState('ready');
        } else {
          setMetadata(null);
          setState('error');
        }
      })
      .catch(() => {
        if (cancelled) return;
        setMetadata(null);
        setState('error');
      });
    return () => {
      cancelled = true;
    };
  }, [documentId, attempt]);

  const reload = useCallback(() => setAttempt((n) => n + 1), []);

  const save = useCallback(
    async (request: SetDocumentMetadataRequest): Promise<DocumentMetadataResponse> => {
      if (!documentId) throw new Error('Missing document id');
      const response = await metadataService.setDocumentMetadata(documentId, request);
      if (!isMetadataResponse(response?.data)) throw new Error('Invalid metadata response');
      setMetadata(response.data);
      setState('ready');
      return response.data;
    },
    [documentId],
  );

  return { metadata, state, retry: reload, reload, save };
}
