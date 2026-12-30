import type { ComponentType } from 'react';
import type { LabelResponse, LabelWithRole } from '../../services/api/labels';
import {
  Archive,
  Assignment,
  AttachMoney,
  BugReport,
  Build,
  BusinessCenter,
  Description,
  Folder,
  Label as LabelIcon,
  LocalHospital,
  Person,
  Receipt,
  Scale,
  Schedule,
  Star,
  Work,
} from '../../ui/icons';

/** A label as the label components take it. */
export interface LabelData {
  id: string;
  name: string;
  description?: string;
  color: string;
  background_color?: string;
  icon?: string;
  created_at: string;
  updated_at: string;
  document_count?: number;
  source_count?: number;
  /** `shared` for a category with group grants; `personal` (or absent) for the owner's own. */
  kind?: 'personal' | 'shared';
  /** The strongest role the caller holds on a shared label. */
  my_role?: 'viewer' | 'contributor' | null;
}

/** Fields a create/edit form hands back. */
export type LabelDraft = Omit<
  LabelData,
  'id' | 'created_at' | 'updated_at' | 'document_count' | 'source_count' | 'kind' | 'my_role'
>;

/** The API sends `null` for unset optional fields; the components take `undefined`. */
export function toLabelData(label: LabelResponse | LabelWithRole | LabelData): LabelData {
  return {
    id: label.id,
    name: label.name,
    description: label.description ?? undefined,
    color: label.color,
    background_color: label.background_color ?? undefined,
    icon: label.icon ?? undefined,
    created_at: label.created_at,
    updated_at: label.updated_at,
    document_count: label.document_count ?? undefined,
    source_count: label.source_count ?? undefined,
    kind: label.kind,
    my_role: 'my_role' in label ? label.my_role : undefined,
  };
}

/** Whether the caller may put this label on its own documents. */
export function isAssignable(label: LabelData): boolean {
  return label.kind !== 'shared' || label.my_role === 'contributor';
}

/**
 * Whether any shared label on the document gives the caller the contributor role, which allows
 * editing the metadata of a document shared with the caller. The catalogue supplies the caller's
 * role when the document's labels do not carry it.
 */
export function canEditSharedDocumentMetadata(
  documentLabels: readonly Pick<LabelData, 'id' | 'kind' | 'my_role'>[],
  catalogue: readonly Pick<LabelData, 'id' | 'my_role'>[],
): boolean {
  return documentLabels.some((label) => {
    if (label.kind !== 'shared') return false;
    const role = label.my_role ?? catalogue.find((item) => item.id === label.id)?.my_role;
    return role === 'contributor';
  });
}

type IconComponent = ComponentType<{ fontSize?: 'inherit' | 'small' }>;

/** Icons a label may carry. `key` is what the API stores; `nameKey` names it for people. */
export const LABEL_ICONS: {
  key: string;
  icon: IconComponent;
  nameKey: string;
  fallback: string;
}[] = [
  { key: 'star', icon: Star, nameKey: 'labels.icons.star', fallback: 'Star' },
  { key: 'archive', icon: Archive, nameKey: 'labels.icons.archive', fallback: 'Archive' },
  { key: 'person', icon: Person, nameKey: 'labels.icons.person', fallback: 'Person' },
  { key: 'work', icon: Work, nameKey: 'labels.icons.work', fallback: 'Work' },
  {
    key: 'briefcase',
    icon: BusinessCenter,
    nameKey: 'labels.icons.briefcase',
    fallback: 'Briefcase',
  },
  { key: 'receipt', icon: Receipt, nameKey: 'labels.icons.receipt', fallback: 'Receipt' },
  { key: 'scale', icon: Scale, nameKey: 'labels.icons.scale', fallback: 'Legal' },
  { key: 'medical', icon: LocalHospital, nameKey: 'labels.icons.medical', fallback: 'Medical' },
  { key: 'dollar', icon: AttachMoney, nameKey: 'labels.icons.dollar', fallback: 'Money' },
  { key: 'document', icon: Description, nameKey: 'labels.icons.document', fallback: 'Document' },
  { key: 'label', icon: LabelIcon, nameKey: 'labels.icons.label', fallback: 'Label' },
  { key: 'bug', icon: BugReport, nameKey: 'labels.icons.bug', fallback: 'Bug' },
  { key: 'build', icon: Build, nameKey: 'labels.icons.build', fallback: 'Build' },
  { key: 'folder', icon: Folder, nameKey: 'labels.icons.folder', fallback: 'Folder' },
  {
    key: 'assignment',
    icon: Assignment,
    nameKey: 'labels.icons.assignment',
    fallback: 'Assignment',
  },
  { key: 'schedule', icon: Schedule, nameKey: 'labels.icons.schedule', fallback: 'Schedule' },
];

// A Map, not a plain object: a stored icon such as `constructor` or `__proto__` must not resolve
// to a member of Object.prototype.
const ICON_BY_KEY = new Map<string, IconComponent>(LABEL_ICONS.map((i) => [i.key, i.icon]));
// Older labels stored `user` for the person icon.
ICON_BY_KEY.set('user', Person);

export function labelIcon(key: string | undefined): IconComponent | null {
  return key ? (ICON_BY_KEY.get(key) ?? null) : null;
}

/**
 * Preset label colours. Label colours are user data stored on the label (any hex value is
 * allowed), so these are values offered to pick from, not theme colours.
 */
export const LABEL_COLORS: { value: string; nameKey: string; fallback: string }[] = [
  { value: '#0969da', nameKey: 'labels.colors.blue', fallback: 'Blue' },
  { value: '#d73a49', nameKey: 'labels.colors.red', fallback: 'Red' },
  { value: '#28a745', nameKey: 'labels.colors.green', fallback: 'Green' },
  { value: '#ffd33d', nameKey: 'labels.colors.yellow', fallback: 'Yellow' },
  { value: '#8250df', nameKey: 'labels.colors.purple', fallback: 'Purple' },
  { value: '#fd7e14', nameKey: 'labels.colors.orange', fallback: 'Orange' },
  { value: '#20c997', nameKey: 'labels.colors.teal', fallback: 'Teal' },
  { value: '#6f42c1', nameKey: 'labels.colors.indigo', fallback: 'Indigo' },
  { value: '#e83e8c', nameKey: 'labels.colors.pink', fallback: 'Pink' },
  { value: '#6c757d', nameKey: 'labels.colors.gray', fallback: 'Gray' },
];

export const DEFAULT_LABEL_COLOR = LABEL_COLORS[0].value;

const HEX = /^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/;

export function isHexColor(value: string): boolean {
  return HEX.test(value.trim());
}

/** Label colour as a CSS custom property, or nothing when the stored value is not a hex colour. */
export function swatchStyle(color: string | undefined): Record<string, string> | undefined {
  return color && isHexColor(color) ? { '--label-color': color.trim() } : undefined;
}
