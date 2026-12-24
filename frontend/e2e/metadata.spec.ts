import type { Locator, Page } from '@playwright/test';
import { test, expect } from './fixtures/auth';
import { TIMEOUTS } from './utils/test-data';
import { TestHelpers } from './utils/test-helpers';

/**
 * Custom metadata in the document drawer. These are the parts only a real browser shows: how it
 * treats decimal commas, what it reports for a half-typed date, and who gets the arrow keys.
 */
test.describe('Document metadata', () => {
  let helpers: TestHelpers;
  let docId: string;
  let name: string;

  test.beforeEach(async ({ dynamicUserPage: page }) => {
    helpers = new TestHelpers(page);
    name = `${helpers.uniqueName('invoice')}.txt`;
    docId = await helpers.uploadBufferViaAPI(name, Buffer.from(`Invoice ${name}`), 'text/plain');
    await createField(page, { name: 'Amount', field_type: 'number' });
    await createField(page, { name: 'Due', field_type: 'date' });
    await createField(page, { name: 'Currency', field_type: 'select', options: ['EUR', 'USD'] });
  });

  const headers = async () => ({ Authorization: `Bearer ${await helpers.getAuthToken()}` });

  const createField = async (page: Page, data: Record<string, unknown>) => {
    const response = await page.request.post('/api/metadata/fields', {
      headers: await headers(),
      data,
    });
    expect(response.ok(), await response.text()).toBe(true);
  };

  /** The stored values by field name. */
  const storedValues = async (page: Page): Promise<Record<string, unknown>> => {
    const response = await page.request.get(`/api/metadata/documents/${docId}`, {
      headers: await headers(),
    });
    const { fields, values } = await response.json();
    return Object.fromEntries(
      values.map((entry: { field_id: string; value: unknown }) => [
        fields.find((field: { id: string }) => field.id === entry.field_id).name,
        entry.value,
      ]),
    );
  };

  const openMetadata = async (page: Page): Promise<Locator> => {
    await page.goto(`/documents?document=${docId}`);
    return metadataTab(page);
  };

  const metadataTab = async (page: Page): Promise<Locator> => {
    const drawer = page.getByRole('dialog', { name });
    await drawer.getByRole('tab', { name: 'Metadata' }).click({ timeout: TIMEOUTS.medium });
    const section = drawer.getByRole('region', { name: 'Custom metadata' });
    await expect(section).toBeVisible({ timeout: TIMEOUTS.medium });
    return section;
  };

  /** Presses Save and returns how many saves reached the network. */
  const pressSave = async (page: Page, section: Locator, settled: Locator): Promise<number> => {
    let saves = 0;
    page.on('request', (request) => {
      if (request.method() === 'PATCH' && request.url().includes('/api/metadata/')) saves += 1;
    });
    await section.getByRole('button', { name: 'Save' }).click();
    await expect(settled).toBeVisible();
    return saves;
  };

  test('saves an amount typed with a decimal comma', async ({ dynamicUserPage: page }) => {
    const section = await openMetadata(page);
    await section.getByRole('textbox', { name: 'Amount' }).pressSequentially('1234,56');
    const saved = helpers.toasts().getByRole('alertdialog', { name: /Metadata saved/ });
    expect(await pressSave(page, section, saved)).toBe(1);
    expect(await storedValues(page)).toEqual({ Amount: 1234.56 });
    await expect(section.getByRole('textbox', { name: 'Amount' })).toHaveValue('1234.56');
  });

  test('refuses a number that is not finished', async ({ dynamicUserPage: page }) => {
    const section = await openMetadata(page);
    await section.getByRole('textbox', { name: 'Amount' }).pressSequentially('12e');
    expect(await pressSave(page, section, section.getByText(/Enter a number/))).toBe(0);
    expect(await storedValues(page)).toEqual({});
  });

  test('refuses a half-cleared date and keeps the stored one', async ({
    dynamicUserPage: page,
  }) => {
    const section = await openMetadata(page);
    const due = section.getByLabel('Due');
    await due.fill('2026-12-23');
    const saved = helpers.toasts().getByRole('alertdialog', { name: /Metadata saved/ });
    expect(await pressSave(page, section, saved)).toBe(1);

    // Clears only the first segment (the month in en-US).
    await due.focus();
    await page.keyboard.press('Backspace');
    expect(await pressSave(page, section, section.getByText(/Enter a complete date/))).toBe(0);
    expect(await storedValues(page)).toEqual({ Due: '2026-12-23' });
  });

  test('refuses a date nobody finished typing', async ({ dynamicUserPage: page }) => {
    const section = await openMetadata(page);
    await section.getByLabel('Due').focus();
    await page.keyboard.type('12');
    expect(await pressSave(page, section, section.getByText(/Enter a complete date/))).toBe(0);
    expect(await storedValues(page)).toEqual({});
  });

  test('ArrowDown opens a select and does not leave the document', async ({
    dynamicUserPage: page,
  }) => {
    await helpers.uploadBufferViaAPI(`other-${name}`, Buffer.from(`Other ${name}`), 'text/plain');
    const section = await openMetadata(page);
    await section.getByRole('button', { name: /Currency/ }).focus();
    await page.keyboard.press('ArrowDown');
    await expect(page.getByRole('option', { name: 'EUR' })).toBeVisible();
    await expect(page).toHaveURL(new RegExp(`document=${docId}`));
  });

  test('asks before Back drops unsaved edits', async ({ dynamicUserPage: page }) => {
    await page.goto('/documents');
    // Opened by a click: after a page load, Back would leave the app instead.
    await helpers.openDocumentCard(name);
    const section = await metadataTab(page);
    const amount = section.getByRole('textbox', { name: 'Amount' });
    await amount.pressSequentially('12');
    await page.goBack();
    const question = page.getByRole('alertdialog', { name: 'Discard unsaved changes?' });
    await question.getByRole('button', { name: 'Keep editing' }).click();
    await expect(page).toHaveURL(new RegExp(`document=${docId}`));
    await expect(amount).toHaveValue('12');
    await page.goBack();
    await question.getByRole('button', { name: 'Discard' }).click();
    await expect(page).toHaveURL(/\/documents$/);
    await expect(section).toBeHidden();
  });

  test('asks before Escape drops a half-typed date', async ({ dynamicUserPage: page }) => {
    const section = await openMetadata(page);
    await section.getByLabel('Due').focus();
    await page.keyboard.type('12');
    await page.keyboard.press('Escape');
    await expect(page.getByRole('alertdialog', { name: 'Discard unsaved changes?' })).toBeVisible();
  });

  test('asks before Escape drops unsaved edits', async ({ dynamicUserPage: page }) => {
    const section = await openMetadata(page);
    const amount = section.getByRole('textbox', { name: 'Amount' });
    await amount.pressSequentially('12');
    await page.keyboard.press('Escape');
    const question = page.getByRole('alertdialog', { name: 'Discard unsaved changes?' });
    await question.getByRole('button', { name: 'Keep editing' }).click();
    await expect(amount).toHaveValue('12');
    // Focus returns a frame after the question closes; Escape pressed before that is lost.
    await expect(amount).toBeFocused();
    await page.keyboard.press('Escape');
    await question.getByRole('button', { name: 'Discard' }).click();
    await expect(page).toHaveURL(/\/documents$/);
  });
});
