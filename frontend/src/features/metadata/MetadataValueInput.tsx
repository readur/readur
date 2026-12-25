import { useRef } from 'react';
import { useTranslation } from 'react-i18next';
import { Select, SelectItem, TextField } from '../../ui';
import type { MetadataField } from '../../types/generated';
import { metadataValueLabel } from './metadataData';

const CLEAR_KEY = 'clear';
/** Options are free text, so they are prefixed to never equal the "Not set" key. */
const OPTION_PREFIX = 'o:';

export interface MetadataValueInputProps {
  field: MetadataField;
  label: string;
  /** Draft text, as `draftToValue` reads it; '' is "not set". */
  value: string;
  onChange: (value: string) => void;
  error?: string;
  isDisabled?: boolean;
  description?: string;
  name?: string;
}

/** The input for one metadata field, by its type. */
export function MetadataValueInput({
  field,
  label,
  value,
  onChange,
  error,
  isDisabled,
  description,
  name,
}: MetadataValueInputProps) {
  const { t, i18n } = useTranslation();
  // A single-line input drops line breaks. Once needed, the text area stays, so that deleting the
  // last break does not replace the control someone is typing in.
  const multiline = useRef(false);
  if (field.field_type === 'text' && /[\r\n]/.test(value)) multiline.current = true;
  const shared = {
    label,
    description,
    name,
    isDisabled,
    isInvalid: Boolean(error),
    errorMessage: error,
  };

  if (field.field_type === 'select' || field.field_type === 'boolean') {
    const options = field.field_type === 'boolean' ? ['true', 'false'] : (field.options ?? []);
    const notSet = t('metadata.document.notSet', 'Not set');
    return (
      <Select
        {...shared}
        selectedKey={value ? OPTION_PREFIX + value : CLEAR_KEY}
        onSelectionChange={(key) => {
          if (key === null) return;
          onChange(key === CLEAR_KEY ? '' : String(key).slice(OPTION_PREFIX.length));
        }}
      >
        <SelectItem id={CLEAR_KEY} textValue={notSet}>
          {notSet}
        </SelectItem>
        {options.map((option) => {
          const text = metadataValueLabel(field, option, i18n.language, t);
          return (
            <SelectItem key={option} id={OPTION_PREFIX + option} textValue={text}>
              {text}
            </SelectItem>
          );
        })}
      </Select>
    );
  }

  // Numbers are plain text inputs: type="number" hides what it can't read, and which decimal
  // separator it accepts depends on the browser's language. Nor inputMode="decimal": the iPhone's
  // keypad for it has no minus sign.
  return (
    <TextField
      {...shared}
      value={value}
      onChange={onChange}
      multiline={multiline.current}
      type={field.field_type === 'date' ? 'date' : 'text'}
    />
  );
}
