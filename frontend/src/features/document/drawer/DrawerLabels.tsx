import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import Label from '../../labels/Label';
import LabelSelector from '../../labels/LabelSelector';
import type { LabelData } from '../../labels';
import { Button, Notice } from '../../../ui';
import { Add, Edit } from '../../../ui/icons';
import type { UseDocumentLabelsResult } from '../hooks/useDocumentLabels';
import styles from './DocumentDrawer.module.css';

export interface DrawerLabelsProps {
  labels: UseDocumentLabelsResult;
  tags: string[];
  /** Only a document's owner may change its labels. */
  editable: boolean;
  /** Saves `next`, reporting a failure; the chips update at once. */
  onSave: (next: LabelData[]) => void;
}

/** Tags and labels as chips (× removes a label), and an editor that saves every change at once. */
export function DrawerLabels({ labels, tags, editable, onSave }: DrawerLabelsProps) {
  const { t } = useTranslation();
  const [editing, setEditing] = useState(false);
  // While the labels are unknown, an edit would replace them all.
  const canEdit = editable && !labels.failed;
  const empty = labels.labels.length === 0 && tags.length === 0;

  return (
    <div className={styles.labels}>
      <div className={styles.chips} role="group" aria-label={t('document.pass.labels', 'Labels')}>
        {tags.map((tag) => (
          <span key={`tag-${tag}`} className={styles.tag}>
            {tag}
          </span>
        ))}
        {labels.labels.map((label) => (
          <Label
            key={label.id}
            label={label}
            size="medium"
            deletable={canEdit && !editing}
            onDelete={(id) => onSave(labels.labels.filter((l) => l.id !== id))}
          />
        ))}
        {canEdit ? (
          <Button
            variant="ghost"
            size="sm"
            icon={empty ? <Add fontSize="inherit" /> : <Edit fontSize="inherit" />}
            aria-expanded={editing}
            onPress={() => setEditing((open) => !open)}
          >
            {editing
              ? t('document.labels.done', 'Done')
              : empty
                ? t('document.labels.add', 'Add label')
                : t('document.pass.editLabels', 'Edit labels')}
          </Button>
        ) : null}
      </div>
      {labels.failed ? (
        <Notice
          tone="danger"
          action={
            <Button size="sm" variant="ghost" isPending={labels.isLoading} onPress={labels.reload}>
              {t('document.retry', 'Try again')}
            </Button>
          }
        >
          {t('document.labels.loadFailed', "Couldn't load the labels.")}
        </Notice>
      ) : null}
      {canEdit && editing ? (
        <section
          className={styles.labelEditor}
          aria-label={t('document.labels.editor', 'Edit labels')}
        >
          <LabelSelector
            selectedLabels={labels.labels}
            availableLabels={labels.available}
            onLabelsChange={onSave}
            onCreateLabel={labels.create}
            placeholder={t('document.labels.placeholder', 'Search or create labels…')}
            size="small"
            disabled={labels.isLoading}
          />
        </section>
      ) : null}
    </div>
  );
}
