import { useTranslation } from 'react-i18next';
import { IconButton } from '../../../ui';
import { AdminPanelSettings, Delete, Edit } from '../../../ui/icons';
import Label, { type LabelData } from '../../labels/Label';
import { Tag } from '../shared/Facts';
import shared from '../shared/shared.module.css';
import styles from './Labels.module.css';

export interface LabelCardProps {
  label: LabelData;
  onPermissions?: (label: LabelData) => void;
  onEdit?: (label: LabelData) => void;
  onDelete?: (label: LabelData) => void;
}

export function LabelCard({ label, onPermissions, onEdit, onDelete }: LabelCardProps) {
  const { t } = useTranslation();
  return (
    <li className={styles.card}>
      <div className={styles.cardHead}>
        <Label label={label} showCount />
        <span className={styles.cardActions}>
          {onPermissions ? (
            <IconButton
              size="sm"
              label={t('settings.sharedLabels.permissions', 'Permissions of {{name}}', {
                name: label.name,
              })}
              icon={<AdminPanelSettings fontSize="inherit" />}
              onPress={() => onPermissions(label)}
            />
          ) : null}
          {onEdit ? (
            <IconButton
              size="sm"
              label={`${t('labels.actions.editLabel')} ${label.name}`}
              icon={<Edit fontSize="inherit" />}
              onPress={() => onEdit(label)}
            />
          ) : null}
          {onDelete ? (
            <IconButton
              size="sm"
              variant="ghost"
              label={`${t('labels.actions.deleteLabel')} ${label.name}`}
              icon={<Delete fontSize="inherit" />}
              onPress={() => onDelete(label)}
            />
          ) : null}
        </span>
      </div>
      {label.description ? <p className={shared.cardDescription}>{label.description}</p> : null}
      <p className={shared.cardCounts}>
        <span>{t('labels.stats.documents', { count: label.document_count || 0 })}</span>
        <span>{t('labels.stats.sources', { count: label.source_count || 0 })}</span>
      </p>
      <div className={shared.cardKind}>
        <Tag>
          {label.kind === 'shared'
            ? t('labels.kind.shared', 'Shared')
            : t('labels.kind.personal', 'Personal')}
        </Tag>
      </div>
    </li>
  );
}
