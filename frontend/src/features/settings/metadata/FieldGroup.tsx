import { useId, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { Button, Card, IconButton } from '../../../ui';
import { Add, Delete, Edit } from '../../../ui/icons';
import type { MetadataField } from '../../../types/generated';
import { fieldTypeLabel } from '../../metadata/metadataData';
import shared from '../shared/shared.module.css';
import styles from './Metadata.module.css';

/** What a group lets the person do with its fields. */
export interface FieldActions {
  /** `labelId` is null for general fields. */
  onAdd: (labelId: string | null) => void;
  onEdit: (field: MetadataField) => void;
  onDelete: (field: MetadataField) => void;
}

interface FieldGroupProps {
  as: 'section' | 'li';
  headingAs: 'h3' | 'h4';
  title: string;
  /** Lines under the title, e.g. the label's description and counts. */
  details?: ReactNode;
  /** Content at the bottom of the card, after its fields. */
  footer?: ReactNode;
  labelId: string | null;
  fields: MetadataField[];
  emptyText: string;
  /** Omitted when the fields are read-only for the caller. */
  actions?: FieldActions;
}

/** The fields that apply to every document, or those of one label. */
export function FieldGroup({
  as,
  headingAs: Heading,
  title,
  details,
  footer,
  labelId,
  fields,
  emptyText,
  actions,
}: FieldGroupProps) {
  const { t } = useTranslation();
  const headingId = useId();
  return (
    <Card as={as} padding="sm" aria-labelledby={headingId} className={styles.group}>
      <div className={styles.groupHead}>
        <div className={styles.groupMain}>
          <Heading id={headingId} className={styles.groupTitle}>
            {title}
          </Heading>
          {details}
        </div>
        {actions ? (
          <Button
            size="sm"
            icon={<Add fontSize="inherit" />}
            aria-describedby={headingId}
            onPress={() => actions.onAdd(labelId)}
          >
            {t('metadata.actions.addField', 'Add field')}
          </Button>
        ) : null}
      </div>
      {fields.length === 0 ? (
        <p className={shared.meta}>{emptyText}</p>
      ) : (
        <ul className={styles.fieldList}>
          {fields.map((field) => (
            <FieldRow key={field.id} field={field} actions={actions} />
          ))}
        </ul>
      )}
      {footer ? <div className={shared.cardKind}>{footer}</div> : null}
    </Card>
  );
}

function FieldRow({ field, actions }: { field: MetadataField; actions?: FieldActions }) {
  const { t } = useTranslation();
  return (
    <li className={styles.fieldRow}>
      <div className={styles.fieldMain}>
        <span className={styles.fieldName}>{field.name}</span>
        <span className={shared.meta}>
          {fieldTypeLabel(t, field.field_type)}
          {field.options?.length ? `: ${field.options.join(', ')}` : ''}
        </span>
        {field.description ? <span className={shared.meta}>{field.description}</span> : null}
      </div>
      {actions ? (
        <span className={styles.fieldActions}>
          <IconButton
            size="sm"
            label={`${t('metadata.actions.editField', 'Edit field')} ${field.name}`}
            icon={<Edit fontSize="inherit" />}
            onPress={() => actions.onEdit(field)}
          />
          <IconButton
            size="sm"
            variant="ghost"
            label={`${t('metadata.actions.deleteField', 'Delete field')} ${field.name}`}
            icon={<Delete fontSize="inherit" />}
            onPress={() => actions.onDelete(field)}
          />
        </span>
      ) : null}
    </li>
  );
}
