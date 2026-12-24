import { describe, expect, inject, it } from 'vitest';
import { mailTo, newAddress, newPerson } from '../api/client.js';
import { browser, code, device, file, open, problems, heading, ready, result, saved, saving, shot, type, visitor, type Person } from './app.js';

const url = inject('url');
const solution = file('rustlings/01_variables/variables1.solution.rs');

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

	it('types in a code when Google does not speak for the address, and can undo a connection', async () => {
		const comes = (email: string, more: object = {}) => {
			const claims = { sub: crypto.randomUUID(), email, email_verified: true, name: 'Fred', ...more };
			return fetch(inject('google') + '/next', { method: 'POST', body: JSON.stringify(claims) });
		};
		const who = await newPerson();
		await comes(who.email);
		const page = await visitor('/rustlings/if2');
		await ready(page, 'if2');
		await page.getByRole('link', { name: 'Sign in' }).click();
		await page.getByRole('link', { name: 'Continue with Google' }).click();
		await expect.poll(() => heading(page).textContent()).toBe('Look into your mailbox');
		await shot(page, '9-google-code');
		await page.getByLabel('Code').fill('AAAAA-AAAAA');
		await page.getByRole('button', { name: 'Sign in' }).click();
		await expect.poll(() => page.getByRole('alert').textContent()).toBe('this code is wrong or too old');
		await page.getByLabel('Code').fill((await mailTo(who.email)).match(/^\w{5}-\w{5}$/m)![0]);
		await page.getByRole('button', { name: 'Sign in' }).click();
		await page.waitForURL('**/rustlings/if2');
		await page.getByRole('button', { name: 'Account' }).waitFor();

		const second = await newPerson();
		await comes(second.email, { hd: 'example.test' });
		const other = await visitor('/login');
		await other.getByRole('link', { name: 'Continue with Google' }).click();
		await other.getByRole('button', { name: 'Account' }).waitFor();
		await other.goto((await mailTo(second.email)).match(/http\S+/)![0]);
		await expect.poll(() => heading(other).textContent()).toBe('Disconnect Google?');
		expect(new URL(other.url()).hash).toBe('');
		await shot(other, '9-google-undo');
		await other.getByRole('button', { name: 'Disconnect Google' }).click();
		await expect.poll(() => heading(other).textContent()).toBe('Google is disconnected');
		await other.getByRole('link', { name: 'Sign in' }).click();
		await other.getByLabel('Password').waitFor();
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
		const page = await visitor('/admin/accounts');
		await page.waitForURL('**/login?next=%2Fadmin%2Faccounts');
	});

	it('reads what went wrong at Google, and no text of a link', async () => {
		const page = await visitor('/login?problem=google_unconfirmed');
		await expect.poll(() => page.getByRole('alert').textContent()).toBe('Google has not confirmed your e-mail address.');
		await page.goto('/login?problem=' + encodeURIComponent('Call 0123 to unlock your account'));
		await expect.poll(() => page.getByRole('alert').textContent()).toBe('Signing in with Google did not work; please try again.');
		await shot(page, '9-google-problem');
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

	it('shows on one device what was typed on another', async () => {
		const who = await newPerson();
		const [a, b] = [await device(who, '/rustlings/if1'), await device(who, '/rustlings/if1')];
		await ready(a, 'if1');
		await ready(b, 'if1');
		await type(a, '// from a');
		await saved(a);
		await expect.poll(() => code(b), { timeout: 10_000 }).toBe('// from a');
		await type(b, '// and on in b');
		await saved(b);
		await expect.poll(() => code(a), { timeout: 10_000 }).toBe('// and on in b');

		// An exercise that was open before follows too.
		await b.goto('/rustlings/if2');
		await ready(b, 'if2');
		await type(a, '// while b was elsewhere');
		await saved(a);
		await b.goBack();
		await ready(b, 'if1');
		await expect.poll(() => code(b), { timeout: 10_000 }).toBe('// while b was elsewhere');

		// The progress too.
		const c = await device(who, '/rustlings');
		await c.locator('a[href="/rustlings/if1"] [aria-label="started"]').waitFor();
		await a.goto('/rustlings/if3');
		await ready(a, 'if3');
		await type(a, '// begun on a');
		await saved(a);
		await c.locator('a[href="/rustlings/if3"] [aria-label="started"]').waitFor({ timeout: 10_000 });
	});

	it('asks when two devices changed the same exercise', async () => {
		const who = await newPerson();
		const [a, b] = [await device(who, '/rustlings/if1'), await device(who, '/rustlings/if1')];
		await ready(a, 'if1');
		await ready(b, 'if1');
		await b.context().setOffline(true);
		await type(b, '// from b');
		await type(a, '// from a');
		await saved(a);
		await b.context().setOffline(false);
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
			// ready() gives the heading one second; the whole visit is measured below.
			await heading(first).waitFor();
			await ready(first, 'variables1');
			return Date.now() - start;
		};
		const visits = [await visit(), await visit()];
		console.log(`switching ${times.join(', ')} ms; first visit ${visits[0]} ms, second ${visits[1]} ms`);
		expect(Math.max(...times)).toBeLessThan(500);
		expect(visits[0]).toBeLessThan(4000);
	});
});
