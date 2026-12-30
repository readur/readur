import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Skeleton } from '../../../ui';
import type { MetadataField } from '../../../types/generated';
import { useLastDefined } from '../../../lib/useLastDefined';
import { ConfirmDeleteDialog } from '../shared/ConfirmDeleteDialog';
import { Tag } from '../shared/Facts';
import { LoadErrorNotice } from '../shared/LoadErrorNotice';
import { useIsAdmin } from '../shared/useIsAdmin';
import shared from '../shared/shared.module.css';
import { FieldGroup, type FieldActions } from './FieldGroup';
import { MetadataFieldDialog } from './MetadataFieldDialog';
import styles from './Metadata.module.css';
import { useMetadataSettings } from './useMetadataSettings';

/** Settings screen: general metadata fields and fields attached to each label. */
export default function MetadataSection() {
  const { t } = useTranslation();
  const isAdmin = useIsAdmin();
  const { loader, createField, updateField, deleteField } = useMetadataSettings();
  const [editor, setEditor] = useState<{ labelId: string | null; field?: MetadataField } | null>(
    null,
  );
  const [toDelete, setToDelete] = useState<MetadataField | null>(null);
  // Closing dialogs keep their text while they animate out.
  const shownEditor = useLastDefined(editor);
  const shownToDelete = useLastDefined(toDelete);

  const { data } = loader;
  if (!data && !loader.error) {
    return <Skeleton lines={5} label={t('metadata.loading', 'Loading document metadata...')} />;
  }

  const actions: FieldActions = {
    onAdd: (labelId) => setEditor({ labelId }),
    onEdit: (field) => setEditor({ labelId: field.label_id, field }),
    onDelete: setToDelete,
  };

  return (
    <div className={shared.stack}>
      <p className={shared.sectionIntro}>
        {t(
          'metadata.settings.intro',
          'Define metadata fields for documents. General fields apply to every document; a label’s fields apply only to documents carrying that label.',
        )}
      </p>

      <LoadErrorNotice loader={loader} />

      {data ? (
        <>
          <FieldGroup
            as="section"
            headingAs="h3"
            title={t('metadata.settings.generalFields', 'General fields')}
            labelId={null}
            fields={data.fields.filter((field) => field.label_id === null)}
            emptyText={t('metadata.settings.noGeneralFields', 'No general fields yet.')}
            actions={actions}
          />

          <section aria-labelledby="metadata-labels-heading">
            <h3 id="metadata-labels-heading" className={shared.subheading}>
              {t('metadata.settings.labels', 'Labels')}
            </h3>
            {data.labels.length > 0 ? (
              <ul className={styles.labelGrid}>
                {data.labels.map((label) => {
                  const fields = data.fields.filter((field) => field.label_id === label.id);
                  const readOnly = label.kind === 'shared' && !isAdmin;
                  return (
                    <FieldGroup
                      key={label.id}
                      as="li"
                      headingAs="h4"
                      title={label.name}
                      details={
                        <>
                          {label.description ? (
                            <p className={shared.cardDescription}>{label.description}</p>
                          ) : null}
                          <p className={shared.cardCounts}>
                            <span>
                              {t('metadata.counts.documents', {
                                count: label.document_count,
                                defaultValue: 'Documents: {{count}}',
                              })}
                            </span>
                            <span>
                              {t('metadata.counts.fields', {
                                count: fields.length,
                                defaultValue: 'Fields: {{count}}',
                              })}
                            </span>
                          </p>
                        </>
                      }
                      footer={
                        <Tag>
                          {label.kind === 'shared'
                            ? t('labels.kind.shared', 'Shared')
                            : t('labels.kind.personal', 'Personal')}
                        </Tag>
                      }
                      labelId={label.id}
                      fields={fields}
                      emptyText={t(
                        'metadata.settings.noLabelFields',
                        'No metadata fields for this label yet.',
                      )}
                      actions={readOnly ? undefined : actions}
                    />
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
            open={editor !== null}
            onClose={() => setEditor(null)}
            labels={
              isAdmin ? data.labels : data.labels.filter((label) => label.kind !== 'shared')
            }
            scopeLabelId={shownEditor?.labelId ?? null}
            editingField={shownEditor?.field}
            onCreate={createField}
            onUpdate={updateField}
          />
        </>
      ) : null}

      <ConfirmDeleteDialog
        isOpen={toDelete !== null}
        onClose={() => setToDelete(null)}
        onDelete={async () => {
          if (toDelete) await deleteField(toDelete.id);
        }}
        title={t('metadata.delete.fieldTitle', 'Delete metadata field')}
      >
        <p>
          {t(
            'metadata.delete.fieldMessage',
            'Delete “{{name}}”? Its values are removed from every document.',
            { name: shownToDelete?.name ?? '' },
          )}
        </p>
      </ConfirmDeleteDialog>
    </div>
  );
}
