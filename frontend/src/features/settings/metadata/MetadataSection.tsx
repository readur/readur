import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button, Card, Dialog, IconButton, Notice, Skeleton } from '../../../ui';
import { Add, Delete, Edit } from '../../../ui/icons';
import type {
  CreateMetadataField,
  MetadataField,
  UpdateMetadataField,
} from '../../../types/generated';
import { fieldTypeLabel, metadataErrorMessage } from '../../metadata/metadataData';
import shared from '../shared/shared.module.css';
import { MetadataFieldDialog } from './MetadataFieldDialog';
import styles from './Metadata.module.css';
import { useMetadataSettings } from './useMetadataSettings';

interface FieldListProps {
  fields: MetadataField[];
  emptyText: string;
  onEdit: (field: MetadataField) => void;
  onDelete: (field: MetadataField) => void;
}

function FieldList({ fields, emptyText, onEdit, onDelete }: FieldListProps) {
  const { t } = useTranslation();
  if (fields.length === 0) return <p className={shared.meta}>{emptyText}</p>;
  return (
    <ul className={styles.fieldList}>
      {fields.map((field) => (
        <li key={field.id} className={styles.fieldRow}>
          <div className={styles.fieldMain}>
            <span className={styles.fieldName}>{field.name}</span>
            <span className={shared.meta}>
              {fieldTypeLabel(t, field.field_type)}
              {field.field_type === 'select' && field.options?.length
                ? `: ${field.options.join(', ')}`
                : ''}
            </span>
            {field.description ? <span className={shared.meta}>{field.description}</span> : null}
          </div>
          <span className={styles.fieldActions}>
            <IconButton
              size="sm"
              label={`${t('metadata.actions.editField', 'Edit field')} ${field.name}`}
              icon={<Edit fontSize="inherit" />}
              onPress={() => onEdit(field)}
            />
            <IconButton
              size="sm"
              variant="ghost"
              label={`${t('metadata.actions.deleteField', 'Delete field')} ${field.name}`}
              icon={<Delete fontSize="inherit" />}
              onPress={() => onDelete(field)}
            />
          </span>
        </li>
      ))}
    </ul>
  );
}

/** Settings screen: general metadata fields and fields attached to each label. */
export default function MetadataSection() {
  const { t } = useTranslation();
  const { labels, fields, isLoading, error, setError, createField, updateField, deleteField } =
    useMetadataSettings();

  const [fieldDialogOpen, setFieldDialogOpen] = useState(false);
  const [editingField, setEditingField] = useState<MetadataField | null>(null);
  const [fieldScopeLabelId, setFieldScopeLabelId] = useState<string | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<MetadataField | null>(null);
  const [deleting, setDeleting] = useState(false);
  const [deleteError, setDeleteError] = useState<string | null>(null);

  const generalFields = fields.filter((field) => field.label_id === null);
  const fieldsFor = (labelId: string) => fields.filter((field) => field.label_id === labelId);

  const openCreateField = (labelId: string | null) => {
    setEditingField(null);
    setFieldScopeLabelId(labelId);
    setFieldDialogOpen(true);
  };

  const openEditField = (field: MetadataField) => {
    setEditingField(field);
    setFieldScopeLabelId(field.label_id);
    setFieldDialogOpen(true);
  };

  const confirmDelete = async () => {
    if (!deleteTarget) return;
    setDeleting(true);
    setDeleteError(null);
    try {
      await deleteField(deleteTarget.id);
      setDeleteTarget(null);
    } catch (err) {
      setDeleteError(
        metadataErrorMessage(err, t, t('metadata.errors.deleteFailed', 'Could not delete')),
      );
    } finally {
      setDeleting(false);
    }
  };

  if (isLoading && labels.length === 0 && fields.length === 0 && !error) {
    return <Skeleton lines={5} label={t('metadata.loading', 'Loading document metadata...')} />;
  }

  return (
    <div className={shared.stack}>
      <div className={shared.sectionHead}>
        <p className={shared.sectionIntro}>
          {t(
            'metadata.settings.intro',
            'Define metadata fields for documents. General fields apply to every document; a label’s fields apply only to documents carrying that label.',
          )}
        </p>
      </div>

      {error ? (
        <Notice tone="danger" onDismiss={() => setError(null)}>
          {error}
        </Notice>
      ) : null}

      <Card as="section" padding="sm" aria-labelledby="metadata-general-fields-heading">
        <div className={styles.panelHead}>
          <h3 id="metadata-general-fields-heading" className={styles.panelTitle}>
            {t('metadata.settings.generalFields', 'General fields')}
          </h3>
          <Button size="sm" icon={<Add fontSize="inherit" />} onPress={() => openCreateField(null)}>
            {t('metadata.actions.addField', 'Add field')}
          </Button>
        </div>
        <FieldList
          fields={generalFields}
          emptyText={t('metadata.settings.noGeneralFields', 'No general fields yet.')}
          onEdit={openEditField}
          onDelete={(field) => {
            setDeleteError(null);
            setDeleteTarget(field);
          }}
        />
      </Card>

      <section aria-labelledby="metadata-labels-heading">
        <h3 id="metadata-labels-heading" className={shared.subheading}>
          {t('metadata.settings.labels', 'Labels')}
        </h3>
        {labels.length > 0 ? (
          <ul className={styles.labelGrid}>
            {labels.map((label) => {
              const labelFields = fieldsFor(label.id);
              return (
                <Card as="li" key={label.id} padding="sm" className={styles.labelCard}>
                  <div className={styles.labelHead}>
                    <div className={styles.labelTitleWrap}>
                      <h4 className={styles.labelName}>{label.name}</h4>
                      {label.description ? (
                        <p className={styles.description}>{label.description}</p>
                      ) : null}
                      <p className={styles.counts}>
                        <span>
                          {t('metadata.counts.documents', {
                            count: label.document_count,
                            defaultValue: 'Documents: {{count}}',
                          })}
                        </span>
                        <span>
                          {t('metadata.counts.fields', {
                            count: labelFields.length,
                            defaultValue: 'Fields: {{count}}',
                          })}
                        </span>
                      </p>
                    </div>
                  </div>
                  <FieldList
                    fields={labelFields}
                    emptyText={t(
                      'metadata.settings.noLabelFields',
                      'No metadata fields for this label yet.',
                    )}
                    onEdit={openEditField}
                    onDelete={(field) => {
                      setDeleteError(null);
                      setDeleteTarget(field);
                    }}
                  />
                  <div>
                    <Button
                      size="sm"
                      icon={<Add fontSize="inherit" />}
                      onPress={() => openCreateField(label.id)}
                    >
                      {t('metadata.actions.addField', 'Add field')}
                    </Button>
                  </div>
                </Card>
              );
            })}
          </ul>
        ) : (
          <p className={shared.meta}>
            {t(
              'metadata.settings.noLabels',
              'No labels yet. Create labels in the Labels section to attach metadata fields.',
            )}
          </p>
        )}
      </section>

      <MetadataFieldDialog
        open={fieldDialogOpen}
        onClose={() => {
          setFieldDialogOpen(false);
          setEditingField(null);
        }}
        labels={labels}
        scopeLabelId={fieldScopeLabelId}
        editingField={editingField ?? undefined}
        onSubmit={async (draft) => {
          if (editingField) await updateField(editingField.id, draft as UpdateMetadataField);
          else await createField(draft as CreateMetadataField);
        }}
      />

      <Dialog
        role="alertdialog"
        size="sm"
        isOpen={deleteTarget !== null}
        onOpenChange={(open) => {
          if (!open && !deleting) setDeleteTarget(null);
        }}
        title={t('metadata.delete.fieldTitle', 'Delete metadata field')}
        actions={
          <>
            <Button variant="ghost" onPress={() => setDeleteTarget(null)} isDisabled={deleting}>
              {t('common.actions.cancel', 'Cancel')}
            </Button>
            <Button variant="danger" onPress={() => void confirmDelete()} isPending={deleting}>
              {t('common.actions.delete', 'Delete')}
            </Button>
          </>
        }
      >
        <div className={shared.stack}>
          <p>
            {t(
              'metadata.delete.fieldMessage',
              'Delete “{{name}}”? Its values are removed from every document.',
              { name: deleteTarget?.name ?? '' },
            )}
          </p>
          {deleteError ? <Notice tone="danger">{deleteError}</Notice> : null}
        </div>
      </Dialog>
    </div>
  );
}
