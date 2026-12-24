import api from './client';
import type {
  CreateMetadataField,
  DocumentMetadataResponse,
  DocumentMetadataValueInput,
  MetadataField,
  SetDocumentMetadataRequest,
  UpdateMetadataField,
} from '../../types/generated';

export type {
  CreateMetadataField,
  DocumentMetadataResponse,
  DocumentMetadataResponse as DocumentMetadata,
  MetadataField,
  MetadataFieldType,
  SetDocumentMetadataRequest,
  UpdateMetadataField,
} from '../../types/generated';

export const metadataService = {
  /** The user's metadata fields: general ones first, then those of labels. */
  listFields: () => {
    return api.get<MetadataField[]>('/metadata/fields');
  },

  createField: (data: CreateMetadataField) => {
    return api.post<MetadataField>('/metadata/fields', data);
  },

  updateField: (id: string, data: UpdateMetadataField) => {
    return api.put<MetadataField>(`/metadata/fields/${id}`, data);
  },

  deleteField: (id: string) => {
    return api.delete(`/metadata/fields/${id}`);
  },

  /** GET /metadata/documents/:id — applicable fields and values of one document. */
  getDocumentMetadata: (documentId: string) => {
    return api.get<DocumentMetadataResponse>(`/metadata/documents/${documentId}`);
  },

  /** Set the listed fields; a null value clears its field and other fields keep their values. */
  updateDocumentMetadata: (documentId: string, values: DocumentMetadataValueInput[]) => {
    return api.patch<DocumentMetadataResponse>(`/metadata/documents/${documentId}`, { values });
  },

  /** The same changes on several of the user's documents, all or nothing. */
  bulkUpdateDocumentMetadata: (documentIds: string[], values: DocumentMetadataValueInput[]) => {
    return api.post<{ documents_updated: number }>('/metadata/bulk/documents', {
      document_ids: documentIds,
      values,
    });
  },

  /** Replace a document's metadata values. */
  setDocumentMetadata: (documentId: string, data: SetDocumentMetadataRequest) => {
    return api.put<DocumentMetadataResponse>(`/metadata/documents/${documentId}`, data);
  },
};
