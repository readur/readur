import { useContext, useLayoutEffect, useRef, useState, type HTMLInputTypeAttribute } from 'react';
import {
  Input,
  InputContext,
  TextArea,
  TextField as RACTextField,
  type InputProps,
  type TextFieldProps as RACTextFieldProps,
} from 'react-aria-components';
import { cx, FieldHelp, FieldLabel, type FieldChromeProps } from '../shared/FieldParts';
import styles from '../shared/field.module.css';

export interface TextFieldProps extends Omit<RACTextFieldProps, 'children' | 'className'>, FieldChromeProps {
  placeholder?: string;
  /** Render a multi-line textarea instead of an input. */
  multiline?: boolean;
  rows?: number;
  type?: HTMLInputTypeAttribute;
  className?: string;
}

/**
 * A date input React does not control. A controlled one gets its `value` attribute rewritten on
 * every change, and Firefox then empties a half-typed date on blur and forgets it was incomplete
 * (`validity.badInput`), so a form would take it for a cleared date.
 */
function DateInput(props: InputProps) {
  const field = useContext(InputContext) as InputProps;
  const value = String(field.value ?? '');
  const [defaultValue] = useState(value);
  const ref = useRef<HTMLInputElement>(null);
  useLayoutEffect(() => {
    if (ref.current && ref.current.value !== value) ref.current.value = value;
  }, [value]);
  return (
    <InputContext.Provider value={{ ...field, value: undefined, defaultValue }}>
      <Input {...props} ref={ref} />
    </InputContext.Provider>
  );
}

export function TextField({
  label,
  description,
  errorMessage,
  placeholder,
  multiline,
  rows,
  className,
  ...rest
}: TextFieldProps) {
  return (
    <RACTextField {...rest} className={cx(styles.field, className)}>
      <FieldLabel label={label} />
      {multiline ? (
        <TextArea className={styles.control} placeholder={placeholder} rows={rows} />
      ) : rest.type === 'date' ? (
        <DateInput className={styles.control} placeholder={placeholder} />
      ) : (
        <Input className={styles.control} placeholder={placeholder} />
      )}
      <FieldHelp description={description} errorMessage={errorMessage} />
    </RACTextField>
  );
}
