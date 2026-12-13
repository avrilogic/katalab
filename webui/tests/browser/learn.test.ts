import { mkdirSync, readFileSync } from 'node:fs';
import { chromium, type Browser, type BrowserContext, type Page } from 'playwright-core';
import { afterAll, afterEach, beforeAll, describe, expect, inject, it } from 'vitest';
import { mailTo, newAddress, newPerson } from '../api/client.js';

// KATALAB_BROWSER: an installed browser, "msedge" (default) or "chrome".
// KATALAB_SHOTS: a folder for screenshots.
const url = inject('url');
const file = (path: string) => readFileSync(new URL(`../../../backend/exercises/${path}`, import.meta.url), 'utf8');
const solution = file('rustlings/01_variables/variables1.solution.rs');

let browser: Browser;
beforeAll(async () => {
	browser = await chromium.launch({ channel: process.env.KATALAB_BROWSER ?? 'msedge' });
});
afterAll(() => browser?.close());

let open: BrowserContext[] = [];
const problems: string[] = [];
afterEach(async ({ task }) => {
	if (task.result?.state === 'fail') {
		for (const [i, p] of open.flatMap((c) => c.pages()).entries()) await shot(p, `failed-${task.name}-${i}`);
	}
	await Promise.all(open.map((c) => c.close()));
	open = [];
	expect(problems.splice(0)).toEqual([]);
});

type Person = Awaited<ReturnType<typeof newPerson>>;

/** A fresh browser. */
async function visitor(path?: string) {
	const context = await browser.newContext({
		viewport: { width: 1440, height: 900 },
		baseURL: url,
		extraHTTPHeaders: { 'X-Forwarded-For': `10.9.${Math.floor(Math.random() * 256)}.${Math.floor(Math.random() * 256)}` }
	});
	open.push(context);
	const page = await context.newPage();
	page.on('pageerror', (e) => problems.push(String(e)));
	if (path) await page.goto(path);
	return page;
}

/** A device of this person, signed in. */
async function device(who: Person, path = '/') {
	const page = await visitor();
	await page.goto('/login?next=' + encodeURIComponent(path));
	await page.getByLabel('E-mail').fill(who.email);
	await page.getByLabel('Password').fill(who.password);
	await page.getByRole('button', { name: 'Sign in' }).click();
	await page.waitForURL((u) => u.pathname === path);
	return page;
}

const saving = (page: Page) => page.getByTestId('saving');
const result = (page: Page) => page.getByTestId('result');
const heading = (page: Page) => page.getByRole('heading', { level: 1 });
/** What the editor shows; Monaco writes spaces as no-break ones. */
const code = async (page: Page) =>
	(await page.getByTestId('editor').locator('.view-lines').innerText()).replaceAll('\u00a0', ' ');

async function ready(page: Page, name: string) {
	await expect.poll(() => heading(page).textContent()).toBe(name);
	await page.getByTestId('editor').locator('.view-line').first().waitFor();
	await expect.poll(() => page.evaluate(() => !!document.activeElement?.closest('.monaco-editor'))).toBe(true);
}

/** Replaces the code by pasting; typed brackets and lines the editor completes. */
async function type(page: Page, text: string) {
	await page.keyboard.press('Control+A');
	await page.evaluate((text) => {
		const clipboardData = new DataTransfer();
		clipboardData.setData('text/plain', text);
		document.activeElement!.dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }));
	}, text);
}

const saved = (page: Page) => expect.poll(() => saving(page).textContent(), { timeout: 10_000 }).toBe('Saved');

async function shot(page: Page, name: string) {
	const dir = process.env.KATALAB_SHOTS;
	if (!dir) return;
	mkdirSync(dir, { recursive: true });
	await page.screenshot({ path: `${dir}/${name}.png` });
}

describe('a guest', () => {
	it.runIf(inject('hasRunner'))('starts at once, and an account takes the work along', async () => {
		const page = await visitor('/');
		const start = Date.now();
		await page.getByRole('link', { name: 'Start' }).first().click();
		await ready(page, 'intro1');
		await page.keyboard.press('Control+Enter');
		await result(page).getByText('Solved', { exact: true }).waitFor();
		expect(Date.now() - start).toBeLessThan(30_000);
		await page.getByTestId('guest').getByText('in this browser only').waitFor();
		await shot(page, '8-guest');

		await page.keyboard.press('Alt+N');
		await ready(page, 'intro2');
		await type(page, '// typed as a guest');
		await expect.poll(() => saving(page).textContent()).toBe('Kept in this browser');
		await page.reload();
		await ready(page, 'intro2');
		expect(await code(page)).toBe('// typed as a guest');
		await page.goto('/');
		await page.getByText('1 of 95 solved').waitFor();
		await page.getByRole('link', { name: 'Continue with intro2' }).waitFor();

		const email = newAddress();
		await page.getByRole('link', { name: 'Create account' }).click();
		await page.getByLabel('Name').fill('Pat');
		await page.getByLabel('E-mail').fill(email);
		await page.getByLabel(/Password/).fill('a long enough password');
		await shot(page, '9-register');
		await page.getByRole('button', { name: 'Create account' }).click();
		await page.getByText('Look into your mailbox').waitFor();
		await page.goto((await mailTo(email)).match(/http\S+/)![0]);
		await page.getByRole('button', { name: 'Account' }).waitFor();
		await page.getByText('1 of 95 solved').waitFor();

		// On another device it is there as well.
		const other = await device({ email, password: 'a long enough password' } as Person, '/rustlings/intro2');
		await ready(other, 'intro2');
		expect(await code(other)).toBe('// typed as a guest');
	});

	it('is asked before code in the account is replaced', async () => {
		const who = await newPerson();
		await who.browser.courses.saveWork({ exerciseId: 'rustlings/if1', source: '// in the account', version: 0n });
		const page = await visitor('/rustlings/if1');
		await ready(page, 'if1');
		await type(page, '// as a guest');
		await expect.poll(() => saving(page).textContent()).toBe('Kept in this browser');
		await page.getByRole('link', { name: 'Sign in' }).click();
		await page.getByLabel('E-mail').fill(who.email);
		await page.getByLabel('Password').fill(who.password);
		await page.getByRole('button', { name: 'Sign in' }).click();
		await ready(page, 'if1');
		await page.getByText('two versions of your code').waitFor();
		expect(await code(page)).toBe('// as a guest');
		await page.getByRole('button', { name: 'The other one' }).click();
		await expect.poll(() => code(page)).toBe('// in the account');
		await saved(page);
	});

	it('signs in with Google and comes back to the exercise', async () => {
		const page = await visitor('/rustlings/if2');
		await ready(page, 'if2');
		await page.getByRole('link', { name: 'Sign in' }).click();
		await page.getByRole('link', { name: 'Continue with Google' }).click();
		await page.waitForURL('**/rustlings/if2');
		await page.getByRole('button', { name: 'Account' }).waitFor();

		await page.goto('/account');
		await page.getByText('connected with Google').waitFor();
		const email = (await page.getByText('connected with Google').textContent())!.trim().split(',')[0]!;
		await page.getByRole('button', { name: /Delete my account/ }).click();
		await page.getByLabel(email).fill(email);
		await page.getByRole('button', { name: 'Delete everything' }).click();
		await page.getByRole('link', { name: 'Create account' }).waitFor();
	});

	it('gets over a new version that comes while the page loads', async () => {
		const page = await visitor();
		// The first page belongs to the old version, whose scripts are gone.
		let pages = 0;
		page.on('request', (r) => void (r.isNavigationRequest() && pages++));
		await page.route('**/_app/immutable/**', (r) => (pages < 2 ? r.fulfill({ status: 404, body: '' }) : r.continue()));
		await page.goto('/').catch(() => {}); // interrupted by the reload
		await page.getByRole('link', { name: 'Start' }).first().waitFor({ timeout: 8000 });
		problems.length = 0; // the missing scripts themselves
	});

	it('finds the pages for members closed', async () => {
		const page = await visitor('/accounts');
		await page.waitForURL('**/login?next=%2Faccounts');
	});
});

describe('learning', () => {
	it.runIf(inject('hasRunner'))('starts on the first page and leads from exercise to exercise', async () => {
		const page = await device(await newPerson());
		await page.getByText('0 of 95 solved').waitFor();
		await shot(page, '1-start');
		await page.getByRole('link', { name: 'Start' }).first().click();
		await ready(page, 'intro1');
		await page.keyboard.press('Control+Enter');
		await result(page).getByText('Solved', { exact: true }).waitFor();
		expect(await result(page).textContent()).toContain('Welcome to');

		// An error names its line, marks it, and a click leads there.
		await page.goto('/rustlings/variables1');
		await ready(page, 'variables1');
		await page.keyboard.press('Control+Enter');
		await result(page).getByText('Does not compile').waitFor();
		await page.getByTestId('editor').locator('.kata-line-error').first().waitFor();
		await page.getByTestId('editor').locator('.squiggly-error').first().waitFor();
		await result(page)
			.getByRole('button', { name: /^exercise\.rs:\d+/ })
			.first()
			.click();
		await shot(page, '2-error');
		expect(await page.getByText('Compare with the solution').count()).toBe(0);

		await type(page, solution);
		await page.keyboard.press('Control+Enter');
		await result(page).getByText('Solved', { exact: true }).waitFor();
		await saved(page);
		await shot(page, '3-solved');

		await page.getByRole('button', { name: 'Compare with the solution' }).click();
		await page.getByTestId('compare').locator('.view-line').first().waitFor();
		await shot(page, '4-compare');
		await page.keyboard.press('Escape');

		await page.keyboard.press('Alt+N');
		await ready(page, 'variables2');
		await page.goto('/');
		await page.getByText('2 of 95 solved').waitFor();
		await page.getByRole('link', { name: /Continue with/ }).waitFor();
		await page.getByRole('link', { name: 'All exercises' }).first().click();
		await page.getByText('licence: MIT').waitFor();
		await shot(page, '5-course');
	});

	it('loses nothing', async () => {
		const who = await newPerson();
		const page = await device(who, '/rustlings/if1');
		await ready(page, 'if1');
		await type(page, '// first');
		await saved(page);
		await page.reload();
		await ready(page, 'if1');
		expect(await code(page)).toBe('// first');

		// Closed in the middle of typing: the browser still has it.
		await type(page, '// second');
		const context = page.context();
		await page.close();
		const again = await context.newPage();
		await again.goto('/rustlings/if1');
		await ready(again, 'if1');
		expect(await code(again)).toBe('// second');
		await saved(again);

		// Without a connection.
		await context.setOffline(true);
		await type(again, '// third');
		await expect.poll(() => saving(again).textContent(), { timeout: 10_000 }).toContain('no connection');
		await context.setOffline(false);
		await saved(again);
		const elsewhere = await device(who, '/rustlings/if1');
		await ready(elsewhere, 'if1');
		expect(await code(elsewhere)).toBe('// third');
	});

	it('asks when two devices changed the same exercise', async () => {
		const who = await newPerson();
		const [a, b] = [await device(who, '/rustlings/if1'), await device(who, '/rustlings/if1')];
		await ready(a, 'if1');
		await ready(b, 'if1');
		await type(a, '// from a');
		await saved(a);
		await type(b, '// from b');
		await b.getByText('two versions of your code').waitFor();
		await shot(b, '6-conflict');
		await b.getByRole('button', { name: 'The other one' }).click();
		await saved(b);
		await expect.poll(() => code(b)).toBe('// from a');
	});

	it('works with the keyboard alone', async () => {
		const page = await device(await newPerson(), '/rustlings/variables1');
		await ready(page, 'variables1');
		await type(page, '// mine');
		for (let i = 2; i <= 6; i++) {
			await page.keyboard.press('Alt+J');
			await ready(page, `variables${i}`);
		}
		for (let i = 5; i >= 1; i--) {
			await page.keyboard.press('Alt+K');
			await ready(page, `variables${i}`);
		}
		// As it was left, with undo.
		expect(await code(page)).toBe('// mine');
		await page.keyboard.press('Control+Z');
		await expect.poll(() => code(page)).toContain('fn main()');

		const find = async (text: string) => {
			await page.keyboard.press('Alt+P');
			const input = page.getByPlaceholder('Name of an exercise');
			// A hand needs longer from one key to the next than this takes.
			const start = Date.now();
			await expect.poll(() => input.evaluate((e) => e === document.activeElement), { interval: 5 }).toBe(true);
			expect(Date.now() - start).toBeLessThan(300);
			await page.keyboard.type(text);
		};
		await find('memory_leak');
		await page.getByRole('option', { name: /memory_leak/ }).waitFor();
		await shot(page, '7-search');
		await page.keyboard.press('Enter');
		await ready(page, 'memory_leak');

		await find('if1');
		await page.keyboard.press('Enter');
		await ready(page, 'if1');
		expect(await page.getByTestId('hint').count()).toBe(0);
		await page.keyboard.press('Alt+I');
		await page.getByTestId('hint').waitFor();
		await page.keyboard.press('Alt+B');
		await expect.poll(() => page.getByRole('navigation', { name: 'Exercises' }).count()).toBe(0);
		await page.keyboard.press('Alt+H');
		await page.getByText('This list').waitFor();
		await page.keyboard.press('Alt+H');

		await page.getByText('This list').waitFor({ state: 'detached' });
		await page.getByTestId('editor').click();
		await type(page, '// wrong way');
		await page.keyboard.press('Alt+R');
		await page.getByRole('button', { name: 'Start over', exact: true }).last().click();
		await expect.poll(() => code(page)).toContain('fn bigger');
	});

	it('shows what a program writes as text', async () => {
		if (!inject('hasRunner')) return;
		const page = await device(await newPerson(), '/clings/00_intro/start');
		await ready(page, 'start');
		await type(page, '#include <stdio.h>\nint main(void) { puts("<img src=x onerror=alert(1)><b>bold</b>"); return 0; }');
		await page.keyboard.press('Control+Enter');
		await result(page).getByText('Solved', { exact: true }).waitFor();
		expect(await result(page).textContent()).toContain('<img src=x onerror=alert(1)>');
		expect(await result(page).locator('img').count()).toBe(0);
	});

	it('is fast enough', async () => {
		const page = await device(await newPerson(), '/rustlings/variables1');
		await ready(page, 'variables1');
		await page.waitForTimeout(500);
		const times: number[] = [];
		for (let i = 2; i <= 6; i++) {
			const start = Date.now();
			await page.keyboard.press('Alt+J');
			await page.getByRole('heading', { level: 1, name: `variables${i}`, exact: true }).waitFor();
			times.push(Date.now() - start);
			await page.waitForTimeout(200);
		}
		// A first visit over 10 Mbit/s.
		const fresh = await browser.newContext({ baseURL: url, storageState: await page.context().storageState() });
		open.push(fresh);
		const first = await fresh.newPage();
		const cdp = await fresh.newCDPSession(first);
		await cdp.send('Network.emulateNetworkConditions', { offline: false, latency: 40, downloadThroughput: 1.25e6, uploadThroughput: 1.25e6 });
		const visit = async () => {
			const start = Date.now();
			await first.goto('/rustlings/variables1');
			await ready(first, 'variables1');
			return Date.now() - start;
		};
		const visits = [await visit(), await visit()];
		console.log(`switching ${times.join(', ')} ms; first visit ${visits[0]} ms, second ${visits[1]} ms`);
		expect(Math.max(...times)).toBeLessThan(500);
		expect(visits[0]).toBeLessThan(4000);
	});
});
