import { useCallback, useRef } from 'react';
import {
  metadataService,
  type DocumentMetadataResponse,
  type DocumentMetadataValueInput,
} from '../../../services/api';
import { useLoader } from '../../intake/shared/useLoader';

export interface UseDocumentMetadataResult {
  /** The last answer from the server; kept while it is read again and when that fails. */
  metadata: DocumentMetadataResponse | null;
  isLoading: boolean;
  /** The last read failed. */
  failed: boolean;
  /** Reads the applicable fields and values again, for example after labels change. */
  reload: () => Promise<void>;
  /** Saves changes to the listed fields and shows the server's answer; throws when refused. */
  save: (values: DocumentMetadataValueInput[]) => Promise<void>;
}

function parseMetadata(response: { data?: unknown }): DocumentMetadataResponse {
  const data = response?.data as Partial<DocumentMetadataResponse> | null | undefined;
  if (!data || !Array.isArray(data.fields) || !Array.isArray(data.values)) {
    throw new Error('Invalid metadata response');
  }
  return data as DocumentMetadataResponse;
}

/** Custom metadata of one document: the fields that apply to it and their values. */
export function useDocumentMetadata(documentId: string): UseDocumentMetadataResult {
  const { data, error, isLoading, reload, setData } = useLoader(
    async () => parseMetadata(await metadataService.getDocumentMetadata(documentId)),
    [documentId],
  );
  const failed = Boolean(error);
  const needsReading = useRef(false);
  needsReading.current = isLoading || failed;

  const save = useCallback(
    async (values: DocumentMetadataValueInput[]) => {
      setData(parseMetadata(await metadataService.updateDocumentMetadata(documentId, values)));
      // A read under way may hold the values from before this save, so start it again. After a
      // failed one, a new read clears the failure.
      if (needsReading.current) void reload();
    },
    [documentId, reload, setData],
  );

  return { metadata: data ?? null, isLoading, failed, reload, save };
}
