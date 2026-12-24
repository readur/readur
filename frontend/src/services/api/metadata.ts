import api from './client';
import type {
  CreateMetadataField,
  DocumentMetadataResponse,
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

  /** Replace a document's metadata values. */
  setDocumentMetadata: (documentId: string, data: SetDocumentMetadataRequest) => {
    return api.put<DocumentMetadataResponse>(`/metadata/documents/${documentId}`, data);
  },
};
