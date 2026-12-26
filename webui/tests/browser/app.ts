// What the browser tests share: people, pages, the editor.
import axe from 'axe-core';
import { mkdirSync, readFileSync } from 'node:fs';
import { chromium, type Browser, type BrowserContext, type BrowserContextOptions, type Locator, type Page } from 'playwright-core';
import { afterAll, afterEach, beforeAll, expect, inject } from 'vitest';
import { newPerson } from '../api/client.js';

// KATALAB_BROWSER: an installed browser, "msedge" (default) or "chrome".
// KATALAB_SHOTS: a folder for screenshots.
const url = inject('url');
export const file = (path: string) => readFileSync(new URL(`../../../backend/exercises/${path}`, import.meta.url), 'utf8');

export let browser: Browser;
beforeAll(async () => {
	browser = await chromium.launch({ channel: process.env.KATALAB_BROWSER ?? 'msedge' });
});
afterAll(() => browser?.close());

export let open: BrowserContext[] = [];
export const problems: string[] = [];
afterEach(async ({ task }) => {
	if (task.result?.state === 'fail') {
		for (const [i, p] of open.flatMap((c) => c.pages()).entries()) await shot(p, `failed-${task.name}-${i}`);
	}
	await Promise.all(open.map((c) => c.close()));
	open = [];
	expect(problems.splice(0)).toEqual([]);
});

export type Person = Awaited<ReturnType<typeof newPerson>>;

/** A fresh browser. */
export async function visitor(path?: string, options: BrowserContextOptions = {}) {
	const context = await browser.newContext({
		viewport: { width: 1440, height: 900 },
		baseURL: url,
		extraHTTPHeaders: { 'X-Forwarded-For': `10.9.${Math.floor(Math.random() * 256)}.${Math.floor(Math.random() * 256)}` },
		...options
	});
	open.push(context);
	const page = await context.newPage();
	page.on('pageerror', (e) => problems.push(String(e)));
	if (path) await page.goto(path);
	return page;
}

/** A device of this person, signed in. */
export async function device(who: { email: string; password: string; browser?: unknown }, path = '/', options: BrowserContextOptions = {}) {
	const page = await visitor(undefined, options);
	await page.goto('/login?next=' + encodeURIComponent(path));
	await page.getByLabel('E-mail').fill(who.email);
	await page.getByLabel('Password').fill(who.password);
	await page.getByRole('button', { name: 'Sign in' }).click();
	await page.waitForURL((u) => u.pathname === path);
	return page;
}

/** Picks an entry of a list (`Choose.svelte`). */
export async function choose(field: Locator, name: string) {
	await field.click();
	await field.page().getByRole('option', { name, exact: true }).click();
}

export const saving = (page: Page) => page.getByTestId('saving');
export const result = (page: Page) => page.getByTestId('result');
export const heading = (page: Page) => page.getByRole('heading', { level: 1 });
/** What the editor shows; Monaco writes spaces as no-break ones. */
export const code = async (page: Page) =>
	(await page.getByTestId('editor').locator('.view-lines').innerText()).replaceAll('\u00a0', ' ');

export async function ready(page: Page, name: string) {
	await expect.poll(() => heading(page).textContent()).toBe(name);
	await page.getByTestId('editor').locator('.view-line').first().waitFor();
	await expect.poll(() => page.evaluate(() => !!document.activeElement?.closest('.monaco-editor'))).toBe(true);
}

/** Replaces the code by pasting; typed brackets and lines the editor completes. */
export async function type(page: Page, text: string) {
	await page.keyboard.press('Control+A');
	await page.evaluate((text) => {
		const clipboardData = new DataTransfer();
		clipboardData.setData('text/plain', text);
		document.activeElement!.dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }));
	}, text);
}

export const saved = (page: Page) => expect.poll(() => saving(page).textContent(), { timeout: 10_000 }).toBe('Saved');

export async function shot(page: Page, name: string, fullPage = false) {
	const dir = process.env.KATALAB_SHOTS;
	if (!dir) return;
	mkdirSync(dir, { recursive: true });
	await page.screenshot({ path: `${dir}/${name}.png`, fullPage });
}

export const modes = ['light', 'dark'] as const;

/** What the automatic check for contrast, names and keyboard use finds. */
export async function faults(page: Page) {
	await page.evaluate(axe.source);
	return page.evaluate(async () => {
		const { axe } = window as unknown as { axe: typeof import('axe-core') };
		// What is inside of Monaco is Monaco's.
		const { violations } = await axe.run(
			{ exclude: [['.monaco-editor']] },
			{ runOnly: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'] }
		);
		return violations.flatMap((v) => v.nodes.map((n) => `${v.id}: ${n.target.join(' ')}: ${n.failureSummary}`));
	});
}
