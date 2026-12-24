import { useRef, useState, type FormEvent, type ReactNode } from 'react';
import { Radio, RadioGroup } from 'react-aria-components';
import { useTranslation } from 'react-i18next';
import type {
  MetadataCondition,
  MetadataField,
  MetadataFieldFacet,
  MetadataOp,
} from '../../types/generated';
import type { JsonValue } from '../../types/generated/serde_json/JsonValue';
import { Button, Checkbox, IconButton, Segmented, Select, SelectItem } from '../../ui';
import { Close } from '../../ui/icons';
import { focusFirstInvalid, readMetadataForm, type MetadataDrafts } from '../metadata/draft';
import { MAX_METADATA_CONDITION_CHARS, MAX_METADATA_CONDITIONS } from '../metadata/limits';
import { metadataValueLabel } from '../metadata/metadataData';
import { MetadataValueInput } from '../metadata/MetadataValueInput';
import { addConditions, describeConditions, groupConditions } from './metadataFilter';
import { MetadataFieldsState, type MetadataFieldsLoader } from './MetadataFieldsState';
import styles from './Library.module.css';

export interface MetadataPanelProps {
  conditions: MetadataCondition[];
  fields: MetadataFieldsLoader;
  /** Names for the fields, by id. */
  names: ReadonlyMap<string, string>;
  /** How many documents have each value of the select and yes/no fields; null until known. */
  facets: MetadataFieldFacet[] | null;
  onChange: (conditions: MetadataCondition[]) => void;
}

/** The metadata conditions in use, each removable, and a way to add one: a field, then its value. */
export function MetadataPanel({
  conditions,
  fields: loader,
  names,
  facets,
  onChange,
}: MetadataPanelProps) {
  const { t, i18n } = useTranslation();
  const panel = useRef<HTMLDivElement>(null);
  const [fieldId, setFieldId] = useState<string | null>(null);
  const [refused, setRefused] = useState(false);
  const fields = loader.data ?? [];
  const field = fields.find((f) => f.id === fieldId);
  const isFull = conditions.length >= MAX_METADATA_CONDITIONS;

  const choose = (id: string | null) => {
    setFieldId(id);
    setRefused(false);
  };

  const commit = (next: MetadataCondition[]) => {
    // The button just pressed goes away with this change; keep the focus inside the popover.
    panel.current?.focus();
    choose(null);
    onChange(next);
  };

  const retry = () => {
    // As above: "Try again" goes away once it worked.
    panel.current?.focus();
    return loader.reload();
  };

  const apply = (added: MetadataCondition[]) => {
    const next = addConditions(conditions, added);
    if (next.length > MAX_METADATA_CONDITIONS) setRefused(true);
    else commit(next);
  };

  return (
    <div
      ref={panel}
      tabIndex={-1}
      role="group"
      aria-label={t('library.filters.metadata', 'Metadata')}
      className={styles.metadataPanel}
    >
      {conditions.length > 0 ? (
        <ul className={styles.conditions}>
          {groupConditions(conditions).map((group) => {
            const text = describeConditions(group, loader.data, names, i18n.language, t);
            return (
              <li key={JSON.stringify(group)} className={styles.condition}>
                <span className={styles.conditionText}>{text}</span>
                <IconButton
                  size="sm"
                  label={t('library.filters.removeCondition', {
                    condition: text,
                    defaultValue: 'Remove “{{condition}}”',
                  })}
                  icon={<Close fontSize="small" />}
                  onPress={() => commit(conditions.filter((c) => !group.includes(c)))}
                />
              </li>
            );
          })}
        </ul>
      ) : null}
      {fields.length === 0 ? <MetadataFieldsState loader={{ ...loader, reload: retry }} /> : null}
      {fields.length > 0 && !isFull ? (
        <Select
          label={t('library.filters.addCondition', 'Add a filter')}
          placeholder={t('library.filters.chooseField', 'Choose a field')}
          selectedKey={field ? field.id : null}
          onSelectionChange={(key) => choose(key === null ? null : String(key))}
        >
          {fields.map((f) => (
            <SelectItem key={f.id} id={f.id} textValue={names.get(f.id) ?? f.name}>
              {names.get(f.id) ?? f.name}
            </SelectItem>
          ))}
        </Select>
      ) : null}
      {isFull || refused ? (
        <p className={styles.panelEmpty} role={refused ? 'alert' : undefined}>
          {t('library.filters.conditionLimit', {
            max: MAX_METADATA_CONDITIONS,
            defaultValue:
              'You can combine up to {{max}} conditions, and a range with both ends counts as two. Remove one to add another.',
          })}
        </p>
      ) : null}
      {field && !isFull ? (
        field.field_type === 'select' || field.field_type === 'boolean' ? (
          <ChoiceForm
            key={field.id}
            field={field}
            // A field no document uses has no facet.
            used={facets && (facets.find((f) => f.field_id === field.id)?.values ?? [])}
            onApply={apply}
          />
        ) : (
          <EntryForm key={field.id} field={field} onApply={apply} />
        )
      ) : null}
    </div>
  );
}

interface ValueFormProps {
  field: MetadataField;
  onApply: (added: MetadataCondition[]) => void;
}

function ApplyButton({ isDisabled }: { isDisabled?: boolean }) {
  const { t } = useTranslation();
  return (
    <div>
      <Button type="submit" size="sm" variant="primary" isDisabled={isDisabled}>
        {t('library.filters.apply', 'Apply')}
      </Button>
    </div>
  );
}

/** Text to look for, or the ends of a number or date range. */
function EntryForm({ field, onApply }: ValueFormProps) {
  const { t, i18n } = useTranslation();
  const [drafts, setDrafts] = useState<MetadataDrafts>({});
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [noValue, setNoValue] = useState(false);
  const labels: Record<string, string> =
    field.field_type === 'text'
      ? { text: t('library.filters.contains', 'Contains') }
      : { from: t('library.added.from', 'From'), to: t('library.added.to', 'To') };
  // The same field once per input, named after the input.
  const inputs = Object.keys(labels).map((id) => ({ ...field, id }));

  const read = (form: HTMLFormElement) => {
    const result = readMetadataForm(
      form,
      inputs,
      drafts,
      i18n.language,
      t,
      MAX_METADATA_CONDITION_CHARS,
    );
    if (Object.keys(result.errors).length > 0) return { added: [], errors: result.errors };
    const valueOf = (id: string) => result.values.find((v) => v.field_id === id)?.value ?? null;
    const [text, from, to] = [valueOf('text'), valueOf('from'), valueOf('to')];
    if (from !== null && to !== null && from > to) {
      const message =
        field.field_type === 'date'
          ? t('library.added.order', 'The end date is before the start date')
          : t('library.filters.numberOrder', 'This number is smaller than the first one');
      return { added: [], errors: { to: message } };
    }
    const added: MetadataCondition[] = [];
    if (text !== null) {
      added.push({ field_id: field.id, op: 'contains', value: String(text).trim() });
    }
    if (from !== null) added.push({ field_id: field.id, op: 'gte', value: from });
    if (to !== null) added.push({ field_id: field.id, op: 'lte', value: to });
    return added.length > 0
      ? { added, errors: {} }
      : {
          added,
          errors: { [inputs[0].id]: t('library.filters.valueRequired', 'Enter a value') },
        };
  };

  const handleSubmit = (e: FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    if (noValue) {
      onApply([{ field_id: field.id, op: 'empty' }]);
      return;
    }
    const form = e.currentTarget;
    const result = read(form);
    setErrors(result.errors);
    if (!focusFirstInvalid(form, inputs, result.errors)) onApply(result.added);
  };

  return (
    <form className={styles.valueForm} onSubmit={handleSubmit} noValidate>
      <div className={inputs.length > 1 ? styles.dateRow : undefined}>
        {inputs.map((input) => (
          <MetadataValueInput
            key={input.id}
            field={input}
            name={input.id}
            label={labels[input.id]}
            value={drafts[input.id] ?? ''}
            onChange={(text) => {
              setDrafts((current) => ({ ...current, [input.id]: text }));
              setErrors({});
            }}
            error={noValue ? undefined : errors[input.id]}
            isDisabled={noValue}
          />
        ))}
      </div>
      <Checkbox
        label={t('library.filters.noValue', 'No value')}
        isSelected={noValue}
        onChange={setNoValue}
      />
      <ApplyButton />
    </form>
  );
}

interface Choice {
  label: ReactNode;
  /** Documents with this value; unknown for "is not" and "No value". */
  count?: number;
  op: MetadataOp;
  value?: JsonValue;
}

/** The options of a select field, or the answers of a yes/no field. */
function ChoiceForm({
  field,
  used,
  onApply,
}: ValueFormProps & { used: MetadataFieldFacet['values'] | null }) {
  const { t, i18n } = useTranslation();
  const [comparison, setComparison] = useState<'is' | 'isNot'>('is');
  const [picked, setPicked] = useState<string | null>(null);
  const isBoolean = field.field_type === 'boolean';
  const values: JsonValue[] = isBoolean ? [true, false] : (field.options ?? []);

  const choices: Choice[] =
    comparison === 'isNot'
      ? values.map((value) => ({
          label: t('library.filters.isNotValue', {
            value: String(value),
            defaultValue: 'Is not {{value}}',
          }),
          op: 'ne',
          value,
        }))
      : [
          ...values.map((value): Choice => ({
            label: metadataValueLabel(field, value, i18n.language, t),
            count: used ? (used.find((v) => v.value === String(value))?.count ?? 0) : undefined,
            op: 'eq',
            value,
          })),
          ...(isBoolean
            ? [
                {
                  label: t('library.filters.noOrNotSet', 'No or not set'),
                  op: 'ne',
                  value: true,
                } as const,
              ]
            : []),
          { label: t('library.filters.noValue', 'No value'), op: 'empty' },
        ];
  const keyOf = ({ op, value }: Choice) => `${op}:${String(value)}`;
  const choice = choices.find((c) => keyOf(c) === picked);

  return (
    <form
      className={styles.valueForm}
      onSubmit={(e) => {
        e.preventDefault();
        if (!choice) return;
        const { op, value } = choice;
        onApply([
          value === undefined ? { field_id: field.id, op } : { field_id: field.id, op, value },
        ]);
      }}
    >
      {isBoolean ? null : (
        <Segmented
          label={t('library.filters.comparison', 'Comparison')}
          value={comparison}
          onChange={(next) => {
            setComparison(next);
            setPicked(null);
          }}
          items={[
            { id: 'is', label: t('library.filters.is', 'Is') },
            { id: 'isNot', label: t('library.filters.isNot', 'Is not') },
          ]}
        />
      )}
      <RadioGroup
        className={styles.panelList}
        aria-label={t('library.filters.metadataValue', 'Value')}
        value={picked}
        onChange={setPicked}
      >
        {choices.map((c) => (
          <Radio key={keyOf(c)} value={keyOf(c)} className={styles.radio}>
            {c.label}
            {c.count === undefined ? null : (
              <span className={styles.radioHint}>
                {t('library.filters.documentCount', {
                  count: c.count,
                  defaultValue: '{{count}} documents',
                  defaultValue_one: '1 document',
                })}
              </span>
            )}
          </Radio>
        ))}
      </RadioGroup>
      <ApplyButton isDisabled={!choice} />
    </form>
  );
}
