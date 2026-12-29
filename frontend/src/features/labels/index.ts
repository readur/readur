export { default as Label } from './Label';
export type { LabelProps } from './Label';
export { default as LabelSelector } from './LabelSelector';
export type { LabelSelectorProps } from './LabelSelector';
export { default as LabelCreateDialog } from './LabelCreateDialog';
export type { LabelCreateDialogProps } from './LabelCreateDialog';
export {
  DEFAULT_LABEL_COLOR,
  LABEL_COLORS,
  LABEL_ICONS,
  canEditSharedDocumentMetadata,
  isAssignable,
  isHexColor,
  labelIcon,
  toLabelData,
} from './labelData';
export type { LabelData, LabelDraft } from './labelData';
export { LABELS_CHANGED_EVENT, notifyLabelsChanged } from './labelEvents';
export { ColorChoices } from './ColorChoices';
export type { ColorChoicesProps } from './ColorChoices';
