import { useContext, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { ChangeTag as Tag, StatusMark, Tooltip, TooltipTrigger } from '../../ui';
import { AuthContext } from '../../contexts/AuthContext';
import { useShownLit } from '../board/litStore';
import { litTagOf } from '../board/litTag';
import { DocumentThumbnail } from '../document/DocumentThumbnail';
import { Label } from '../labels';
import { displayName, type LibraryRow } from './data';
import { formatDateTime, formatRelative, ocrState } from './format';
import styles from './Library.module.css';

/** NEW / CHANGED tag for rows that changed since the user last opened them. */
export function ChangeTag({ id }: { id: string }) {
  const { t } = useTranslation();
  const { lit, reason } = useShownLit('document', id);
  if (!lit) return null;
  return (
    <Tag className={styles.changeTag}>
      {litTagOf(reason) === 'new' ? t('library.tag.new', 'NEW') : t('library.tag.changed', 'CHANGED')}
    </Tag>
  );
}

export function NameCell({ row }: { row: LibraryRow }) {
  const { t } = useTranslation();
  // The context is optional here: a row renders in tests and previews without a session.
  const user = useContext(AuthContext)?.user;
  // A document shared through a shared label belongs to someone else.
  const shared = Boolean(row.user_id && user && row.user_id !== user.id);
  return (
    <span className={styles.nameCell}>
      <span className={styles.thumb}>
        <DocumentThumbnail documentId={row.id} mimeType={row.mime_type} size="row" lazy fallbackIcon={false} />
      </span>
      <span className={styles.name}>{displayName(row)}</span>
      <ChangeTag id={row.id} />
      {shared ? (
        <span className={styles.owner}>
          {row.username
            ? t('library.sharedBy', { name: row.username, defaultValue: 'Shared by {{name}}' })
            : t('library.sharedWithYou', 'Shared with you')}
        </span>
      ) : null}
    </span>
  );
}

export function StatusCell({ row }: { row: LibraryRow }) {
  const progress =
    row.ocr_progress_total && row.ocr_progress_total > 0
      ? { current: row.ocr_progress_current ?? 0, total: row.ocr_progress_total }
      : undefined;
  return <StatusMark state={ocrState(row.ocr_status)} progress={progress} size="sm" />;
}

export function LabelsCell({ row }: { row: LibraryRow }) {
  const { t } = useTranslation();
  if (row.labels.length === 0) return <span className={styles.none}>—</span>;
  const extra = row.labels.length - 2;
  return (
    <span className={styles.labelsCell}>
      {row.labels.slice(0, 2).map((l) => (
        <Label key={l.id} label={l} size="small" />
      ))}
      {extra > 0 ? (
        <span className={styles.more} aria-label={t('library.labelsMore', { count: extra, defaultValue: '{{count}} more' })}>
          +{extra}
        </span>
      ) : null}
    </span>
  );
}

/** Relative time, with the full date in a tooltip on hover and as text for assistive tech. */
export function AddedCell({ value }: { value: string }) {
  const { i18n } = useTranslation();
  const ref = useRef<HTMLSpanElement>(null);
  const [open, setOpen] = useState(false);
  const absolute = formatDateTime(value, i18n.language);
  return (
    <TooltipTrigger isOpen={open} onOpenChange={setOpen}>
      <span ref={ref} className={styles.added} onMouseEnter={() => setOpen(true)} onMouseLeave={() => setOpen(false)}>
        <time dateTime={value} aria-hidden="true">
          {formatRelative(value, i18n.language)}
        </time>
        <span className={styles.srOnly}>{absolute}</span>
      </span>
      <Tooltip triggerRef={ref}>{absolute}</Tooltip>
    </TooltipTrigger>
  );
}
