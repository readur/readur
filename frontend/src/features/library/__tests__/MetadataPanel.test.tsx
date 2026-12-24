import { useState } from 'react';
import { act, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import i18n from 'i18next';
import { I18nextProvider } from 'react-i18next';
import { beforeEach, describe, expect, test, vi } from 'vitest';
import type { MetadataCondition, MetadataField } from '../../../types/generated';
import { LABELS_CHANGED_EVENT } from '../../labels';
import { METADATA_CHANGED_EVENT, distinctFieldLabels } from '../../metadata/metadataData';
import { MetadataPanel } from '../MetadataPanel';
import {
  currentUrl,
  lastListParams,
  lastSearchParams,
  lastTimelineParams,
  renderLibrary,
  renderSearch,
  settle,
} from './libraryTestUtils';
import {
  DOCS,
  FIELDS,
  documentService,
  facetsResponse,
  hit,
  label,
  labelService,
  listResponse,
  loadedFields,
  metadataFacet,
  metadataField,
  metadataService,
  searchResponse,
  searchService,
  setupLibraryMocks,
} from './serviceMocks';

vi.mock('../../../services/api', async () => (await import('./serviceMocks')).apiModule());
vi.mock('../../../services/api/labels', async () =>
  (await import('./serviceMocks')).labelsModule(),
);
vi.mock('../../../components/BulkRetryModal', async () =>
  (await import('./serviceMocks')).retryModalModule(),
);

type User = ReturnType<typeof userEvent.setup>;

const { supplier, amount, dated, currency, paid } = FIELDS;
const FACETS = [
  metadataFacet(currency, { EUR: 2, USD: 1 }),
  metadataFacet(paid, { true: 1, false: 4 }),
];

const url = (conditions: MetadataCondition[], path = '/documents?') =>
  `${path}${new URLSearchParams({ meta: JSON.stringify(conditions) }).toString()}`;

async function chooseField(user: User, name: string) {
  await user.click(screen.getByRole('button', { name: /Add a filter/ }));
  await user.click(await screen.findByRole('option', { name }));
}

const apply = (user: User) => user.click(screen.getByRole('button', { name: 'Apply' }));
const radioNames = () =>
  within(screen.getByRole('radiogroup', { name: 'Value' }))
    .getAllByRole('radio')
    .map((radio) => radio.closest('label')?.textContent);

describe('MetadataPanel', () => {
  const onChange = vi.fn();

  function Panel({ initial }: { initial: MetadataCondition[] }) {
    const [conditions, setConditions] = useState(initial);
    const fields = Object.values(FIELDS);
    return (
      <I18nextProvider i18n={i18n}>
        <MetadataPanel
          conditions={conditions}
          fields={loadedFields(fields)}
          names={distinctFieldLabels(fields, [])}
          facets={FACETS}
          onChange={(next) => {
            onChange(next);
            setConditions(next);
          }}
        />
      </I18nextProvider>
    );
  }

  const open = (initial: MetadataCondition[] = []) => {
    render(<Panel initial={initial} />);
    return userEvent.setup();
  };

  beforeEach(() => onChange.mockReset());

  test('select: a field no document uses counts 0, and unknown counts show nothing', async () => {
    const unused = { ...currency, id: '88888888-8888-4888-8888-888888888888', name: 'Region' };
    for (const [facets, names] of [
      [[], ['EUR0 documents', 'USD0 documents', 'GBP0 documents', 'No value']],
      [null, ['EUR', 'USD', 'GBP', 'No value']],
    ] as const) {
      const { unmount } = render(
        <I18nextProvider i18n={i18n}>
          <MetadataPanel
            conditions={[]}
            fields={{ data: [unused], error: null, isLoading: false, reload: vi.fn() }}
            names={new Map([[unused.id, 'Region']])}
            facets={facets ? [...facets] : null}
            onChange={onChange}
          />
        </I18nextProvider>,
      );
      await chooseField(userEvent.setup(), 'Region');
      expect(radioNames()).toEqual(names);
      unmount();
    }
  });

  test('text: looks for the typed words, without the space around them', async () => {
    const user = open();
    await chooseField(user, 'Supplier');
    expect(onChange).not.toHaveBeenCalled();
    await user.type(screen.getByRole('textbox', { name: 'Contains' }), ' ACME {Enter}');
    expect(onChange).toHaveBeenLastCalledWith([
      { field_id: supplier.id, op: 'contains', value: 'ACME' },
    ]);
    expect(screen.getByText('Supplier contains ACME')).toBeInTheDocument();
    expect(screen.queryByRole('textbox')).not.toBeInTheDocument();
  });

  test('text: at most 255 characters, and something to look for', async () => {
    const user = open();
    await chooseField(user, 'Supplier');
    await apply(user);
    expect(screen.getByText('Enter a value')).toBeInTheDocument();
    const input = screen.getByRole('textbox', { name: 'Contains' });
    expect(input).toHaveFocus();
    await user.click(input);
    await user.paste('x'.repeat(256));
    await apply(user);
    expect(screen.getByText('Use at most 255 characters.')).toBeInTheDocument();
    expect(onChange).not.toHaveBeenCalled();
  });

  test('number: reads both ends as invoices print them and shows one removable range', async () => {
    const user = open();
    await chooseField(user, 'Amount');
    await user.type(screen.getByRole('textbox', { name: 'From' }), '1.000,50');
    await user.type(screen.getByRole('textbox', { name: 'To' }), '5000');
    await apply(user);
    expect(onChange).toHaveBeenLastCalledWith([
      { field_id: amount.id, op: 'gte', value: 1000.5 },
      { field_id: amount.id, op: 'lte', value: 5000 },
    ]);
    await user.click(screen.getByRole('button', { name: 'Remove “Amount 1,000.5 to 5,000”' }));
    expect(onChange).toHaveBeenLastCalledWith([]);
    // The pressed button is gone; focus stays in the panel rather than falling out of the popover.
    expect(screen.getByRole('group', { name: 'Metadata' })).toHaveFocus();
  });

  test('number: either end may be empty; unclear or reversed numbers are explained', async () => {
    const user = open();
    await chooseField(user, 'Amount');
    const from = screen.getByRole('textbox', { name: 'From' });
    const to = screen.getByRole('textbox', { name: 'To' });
    await user.type(from, '1,234');
    await apply(user);
    expect(screen.getByText(/can be read two ways/)).toBeInTheDocument();
    await user.clear(from);
    await user.type(from, '10');
    await user.type(to, '5');
    await apply(user);
    expect(screen.getByText('This number is smaller than the first one')).toBeInTheDocument();
    expect(onChange).not.toHaveBeenCalled();
    await user.clear(from);
    await apply(user);
    expect(onChange).toHaveBeenLastCalledWith([{ field_id: amount.id, op: 'lte', value: 5 }]);
  });

  test('date: from and to', async () => {
    const user = open();
    await chooseField(user, 'Dated');
    await user.type(screen.getByLabelText('From'), '2026-07-01');
    await user.type(screen.getByLabelText('To'), '2026-06-30');
    await apply(user);
    expect(screen.getByText('The end date is before the start date')).toBeInTheDocument();
    await user.clear(screen.getByLabelText('To'));
    await user.type(screen.getByLabelText('To'), '2026-09-30');
    await apply(user);
    expect(onChange).toHaveBeenLastCalledWith([
      { field_id: dated.id, op: 'gte', value: '2026-07-01' },
      { field_id: dated.id, op: 'lte', value: '2026-09-30' },
    ]);
  });

  test('date: a half-typed date is explained, not taken for an open end', async () => {
    const user = open();
    await chooseField(user, 'Dated');
    await user.type(screen.getByLabelText('From'), '2026-07-01');
    Object.defineProperty(screen.getByLabelText('To'), 'validity', { value: { badInput: true } });
    await apply(user);
    expect(screen.getByText(/Enter a complete date/)).toBeInTheDocument();
    expect(onChange).not.toHaveBeenCalled();
  });

  test('text, number and date can also ask for documents without a value', async () => {
    const user = open();
    for (const field of [supplier, amount, dated]) {
      await chooseField(user, field.name);
      await user.click(screen.getByRole('checkbox', { name: 'No value' }));
      await apply(user);
      expect(onChange.mock.lastCall?.[0].at(-1)).toEqual({ field_id: field.id, op: 'empty' });
    }
    expect(screen.getByText('Dated has no value')).toBeInTheDocument();
  });

  test('select: options with counts and "No value", or "is not" without counts', async () => {
    const user = open();
    await chooseField(user, 'Currency');
    // GBP is an option no document uses yet.
    expect(radioNames()).toEqual(['EUR2 documents', 'USD1 document', 'GBP0 documents', 'No value']);
    expect(screen.getByRole('button', { name: 'Apply' })).toBeDisabled();
    await user.click(screen.getByRole('radio', { name: 'Is not' }));
    expect(radioNames()).toEqual(['Is not EUR', 'Is not USD', 'Is not GBP']);
    await user.click(screen.getByRole('radio', { name: 'Is not EUR' }));
    await apply(user);
    expect(onChange).toHaveBeenLastCalledWith([{ field_id: currency.id, op: 'ne', value: 'EUR' }]);
    await chooseField(user, 'Currency');
    await user.click(screen.getByRole('radio', { name: /USD/ }));
    await apply(user);
    expect(onChange).toHaveBeenLastCalledWith([{ field_id: currency.id, op: 'eq', value: 'USD' }]);
  });

  test('yes/no: "No or not set" finds invoices nobody has marked yet', async () => {
    const user = open();
    await chooseField(user, 'Paid');
    expect(radioNames()).toEqual(['Yes1 document', 'No4 documents', 'No or not set', 'No value']);
    await user.click(screen.getByRole('radio', { name: 'No or not set' }));
    await apply(user);
    expect(onChange).toHaveBeenLastCalledWith([{ field_id: paid.id, op: 'ne', value: true }]);
  });

  test('explains the limit of ten conditions instead of offering an eleventh', async () => {
    const many = Array.from({ length: 9 }, (_, i): MetadataCondition => ({
      field_id: supplier.id,
      op: 'contains',
      value: `v${i}`,
    }));
    const user = open(many);
    expect(screen.queryByText(/up to 10 conditions/)).not.toBeInTheDocument();
    await chooseField(user, 'Amount');
    await user.type(screen.getByRole('textbox', { name: 'From' }), '1');
    await user.type(screen.getByRole('textbox', { name: 'To' }), '2');
    await apply(user);
    expect(screen.getByRole('alert')).toHaveTextContent('up to 10 conditions');
    expect(onChange).not.toHaveBeenCalled();
    await user.clear(screen.getByRole('textbox', { name: 'To' }));
    await apply(user);
    expect(onChange.mock.lastCall?.[0]).toHaveLength(10);
    expect(screen.getByText(/up to 10 conditions/)).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /Add a filter/ })).not.toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Remove “Supplier contains v0”' }));
    expect(screen.getByRole('button', { name: /Add a filter/ })).toBeInTheDocument();
  });
});

describe('Metadata filter on the page', () => {
  beforeEach(() => {
    setupLibraryMocks();
    metadataService.listFields.mockResolvedValue({ data: Object.values(FIELDS) });
    documentService.getFacets.mockResolvedValue(facetsResponse(FACETS));
  });

  const chip = (name: RegExp) => screen.findByRole('button', { name });
  const loaded = () => screen.findByRole('rowheader', { name: /invoice-march/ });

  test('nothing reaches the URL until a value is applied; then the rows are filtered', async () => {
    const user = userEvent.setup();
    renderLibrary();
    await loaded();
    await user.click(await chip(/^Metadata$/));
    await chooseField(user, 'Paid');
    expect(currentUrl()).toBe('/documents');
    await user.click(screen.getByRole('radio', { name: 'No or not set' }));
    expect(currentUrl()).toBe('/documents');
    await apply(user);
    const conditions: MetadataCondition[] = [{ field_id: paid.id, op: 'ne', value: true }];
    await waitFor(() => expect(currentUrl()).toBe(url(conditions)));
    await waitFor(() => expect(lastListParams().metadata).toEqual(conditions));
    await settle();
  });

  test('the chip shows the first condition and how many more, and clears them together', async () => {
    const user = userEvent.setup();
    renderLibrary(
      url([
        { field_id: amount.id, op: 'gte', value: 1000 },
        { field_id: amount.id, op: 'lte', value: 5000 },
        { field_id: supplier.id, op: 'contains', value: 'ACME' },
      ]),
    );
    await user.click(await chip(/^Metadata Amount 1,000 to 5,000 \+1$/));
    const dialog = await screen.findByRole('dialog', { name: 'Metadata' });
    expect(within(dialog).getAllByRole('listitem')).toHaveLength(2);
    await user.click(within(dialog).getByRole('button', { name: /^Remove “Amount/ }));
    await waitFor(() =>
      expect(currentUrl()).toBe(url([{ field_id: supplier.id, op: 'contains', value: 'ACME' }])),
    );
    await user.keyboard('{Escape}');
    await user.click(await chip(/^Clear Metadata filter$/));
    await waitFor(() => expect(currentUrl()).toBe('/documents'));
    await settle();
  });

  test('fields with the same name are told apart by their label', async () => {
    const user = userEvent.setup();
    labelService.list.mockResolvedValue({ data: [label('l-inv', 'Invoice')] });
    const twin: MetadataField = {
      ...metadataField('77777777-7777-4777-8777-777777777777', 'Amount', 'number'),
      label_id: 'l-inv',
    };
    metadataService.listFields.mockResolvedValue({ data: [amount, twin] });
    renderLibrary();
    await loaded();
    await user.click(await chip(/^Metadata$/));
    await chooseField(user, 'Amount (Invoice)');
    expect(screen.getByRole('textbox', { name: 'From' })).toBeInTheDocument();
    await settle();
  });

  test('a bookmark whose field was deleted still opens', async () => {
    renderLibrary(
      `${url([{ field_id: '99999999-9999-4999-8999-999999999999', op: 'eq', value: 'EUR' }])}`,
    );
    await loaded();
    expect(await chip(/^Metadata Unknown field: EUR$/)).toBeInTheDocument();
    await settle();
  });

  test('a damaged bookmark shows an unreadable filter that can be removed', async () => {
    const user = userEvent.setup();
    renderLibrary('/documents?meta=%5B%7Bbroken');
    await user.click(await chip(/^Metadata Unreadable filter$/));
    await user.click(await screen.findByRole('button', { name: 'Remove “Unreadable filter”' }));
    await waitFor(() => expect(currentUrl()).toBe('/documents'));
    await waitFor(() => expect(lastListParams().metadata).toBeUndefined());
    await settle();
  });

  test('says when the fields load, failed or do not exist, and tries again', async () => {
    const user = userEvent.setup();
    let fail!: () => void;
    metadataService.listFields.mockImplementationOnce(
      () => new Promise((_, reject) => (fail = () => reject(new Error('network')))),
    );
    renderLibrary();
    await loaded();
    await user.click(await chip(/^Metadata$/));
    expect(await screen.findByRole('status', { name: 'Loading metadata fields' })).toBeVisible();
    expect(screen.queryByText(/No metadata fields yet/)).not.toBeInTheDocument();
    await act(async () => fail());
    expect(screen.getByRole('alert')).toHaveTextContent('could not be loaded');
    metadataService.listFields.mockResolvedValue({ data: [] });
    await user.click(screen.getByRole('button', { name: 'Try again' }));
    expect(await screen.findByText(/No metadata fields yet/)).toBeInTheDocument();
    expect(screen.getByRole('group', { name: 'Metadata' })).toHaveFocus();
    await settle();
  });

  test('a search and its timeline use the same conditions, and both follow a save', async () => {
    const conditions: MetadataCondition[] = [{ field_id: currency.id, op: 'eq', value: 'EUR' }];
    searchService.enhancedSearch.mockResolvedValue(searchResponse([hit(DOCS[0], 'Total', [])], 1));
    renderSearch(url(conditions, '/search?q=total&'));
    await waitFor(() => expect(lastTimelineParams()?.metadata).toEqual(conditions));
    expect(lastSearchParams().metadata).toEqual(conditions);
    const searches = searchService.enhancedSearch.mock.calls.length;
    const timelines = searchService.getTimeline.mock.calls.length;
    act(() => void window.dispatchEvent(new CustomEvent(METADATA_CHANGED_EVENT)));
    await waitFor(() => expect(searchService.enhancedSearch).toHaveBeenCalledTimes(searches + 1));
    expect(searchService.getTimeline).toHaveBeenCalledTimes(timelines + 1);
    // Labels decide which documents a label's field applies to.
    act(() => void window.dispatchEvent(new CustomEvent(LABELS_CHANGED_EVENT)));
    await waitFor(() => expect(searchService.enhancedSearch).toHaveBeenCalledTimes(searches + 2));
    expect(searchService.getTimeline).toHaveBeenCalledTimes(timelines + 2);
    await settle();
  });

  test('saved metadata refreshes the choices on screen, and the rows only if it filters them', async () => {
    const user = userEvent.setup();
    renderLibrary();
    await loaded();
    await user.click(await chip(/^Metadata$/));
    await chooseField(user, 'Paid');
    expect(screen.getByRole('radio', { name: /Yes.*1 document/ })).toBeInTheDocument();
    const calls = documentService.listFiltered.mock.calls.length;
    documentService.getFacets.mockResolvedValue(
      facetsResponse([metadataFacet(paid, { true: 31, false: 4 })]),
    );
    act(() => void window.dispatchEvent(new CustomEvent(METADATA_CHANGED_EVENT)));
    expect(await screen.findByRole('radio', { name: /Yes.*31 documents/ })).toBeInTheDocument();
    expect(documentService.listFiltered).toHaveBeenCalledTimes(calls);
    await user.click(screen.getByRole('radio', { name: 'No or not set' }));
    await apply(user);
    await waitFor(() => expect(documentService.listFiltered).toHaveBeenCalledTimes(calls + 1));
    await settle();
    act(() => void window.dispatchEvent(new CustomEvent(METADATA_CHANGED_EVENT)));
    await waitFor(() => expect(documentService.listFiltered).toHaveBeenCalledTimes(calls + 2));
    await settle();
  });

  test('↓ still goes to the next document after a save took the open one out of the rows', async () => {
    const user = userEvent.setup();
    renderLibrary(url([{ field_id: paid.id, op: 'ne', value: true }]));
    await user.click(await screen.findByRole('rowheader', { name: /lease\.pdf/ }));
    await screen.findByRole('dialog', { name: 'lease.pdf' });
    documentService.listFiltered.mockResolvedValue(listResponse([DOCS[0], DOCS[2]], 2));
    act(() => void window.dispatchEvent(new CustomEvent(METADATA_CHANGED_EVENT)));
    await waitFor(() =>
      expect(
        screen.queryByRole('rowheader', { name: /lease\.pdf/, hidden: true }),
      ).not.toBeInTheDocument(),
    );
    await user.keyboard('{ArrowDown}');
    expect(await screen.findByRole('dialog', { name: 'photo.png' })).toBeInTheDocument();
    await user.keyboard('{ArrowUp}');
    expect(await screen.findByRole('dialog', { name: 'invoice-march.pdf' })).toBeInTheDocument();
    await settle();
  });
});
