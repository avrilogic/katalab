// Accounts that idp keeps (spec 015), on their pages. How it all works behind them is
// tested in ../api/kept.test.ts. The KataLab here is one of its own,
// which nobody has connected yet, beside the test idp of idp-kit:
//
//   KATALAB_TESTIDP_BIN   the command of backend/crates/server/examples/testidp.rs
//                          (backend/target/debug/examples/testidp); without it these are skipped
import { execFileSync, spawn, type ChildProcess } from 'node:child_process';
import { once } from 'node:events';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import type { Page } from 'playwright-core';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { mailTo } from '../api/client.js';
import { ready } from '../api/setup.js';
import { device, faults, heading, modes, shot, visitor } from './app.js';

const testidp = process.env.KATALAB_TESTIDP_BIN;
const [bin, ...args] = (process.env.KATALAB_BIN ?? '').split(' ').filter(Boolean);
const phone = { width: 390, height: 844 };

let idp: { url: string; control: string; database: string };
let env: NodeJS.ProcessEnv;
let url: string;
let admin: { email: string; password: string };
const processes: ChildProcess[] = [];

/** What the test idp does from now on; claims say who comes next. */
const next = (switches: object) => fetch(idp.control + '/switches', { method: 'POST', body: JSON.stringify(switches) });
const comes = (sub: string, email: string, name: string) => next({ claims: { sub, email, name } });
const typed = 'correct horse battery staple';

function account(name: string, ...more: string[]) {
	const email = `${name.toLowerCase()}-${crypto.randomUUID().slice(0, 8)}@example.org`;
	const said = execFileSync(bin!, [...args, 'create-admin', '--email', email, '--name', name, ...more], { env, encoding: 'utf8' });
	return { email, password: said.match(/password \(shown once\): (\S+)/)![1]!, name };
}

/** The page as it is, light and dark, wide and on a phone, without a fault that axe finds. */
async function pictures(page: Page, name: string) {
	const wide = page.viewportSize()!;
	await page.locator('[data-sonner-toast]').waitFor({ state: 'detached' });
	const dialog = (await page.getByRole('dialog').count()) > 0;
	for (const colorScheme of modes) {
		await page.emulateMedia({ colorScheme, reducedMotion: 'reduce' });
		expect(await faults(page)).toEqual([]);
		for (const [size, viewport] of Object.entries({ wide, phone })) {
			await page.setViewportSize(viewport);
			await page.waitForTimeout(200); // the layout for this width is there
			expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBe(0);
			await shot(page, `15-${name}-${size}-${colorScheme}`, !dialog);
		}
		await page.setViewportSize(wide);
	}
}

describe.runIf(testidp)('an account that idp keeps', () => {
	beforeAll(async () => {
		const helper = spawn(testidp!, { stdio: ['pipe', 'pipe', 'inherit'] });
		processes.push(helper);
		idp = JSON.parse(String((await once(helper.stdout!, 'data'))[0]));
		const server = createServer();
		await new Promise<void>((done) => server.listen(0, '127.0.0.1', done));
		const { port } = server.address() as AddressInfo;
		await new Promise((done) => server.close(done));
		url = `http://127.0.0.1:${port}`;
		env = {
			...process.env,
			KATALAB_DATABASE_URL: idp.database,
			KATALAB_ADDR: `127.0.0.1:${port}`,
			KATALAB_PUBLIC_URL: url,
			KATALAB_COOKIE_SECURE: 'false',
			KATALAB_TRUST_PROXY: 'true',
			KATALAB_GUESTS: 'true',
			KATALAB_REGISTRATION: 'true',
			// Registration needs some way that is there from the start.
			KATALAB_SMTP_HOST: process.env.KATALAB_TEST_SMTP_HOST ?? 'localhost:1025',
			KATALAB_SMTP_PLAIN: 'true',
			KATALAB_MAIL_FROM: 'KataLab <katalab@example.test>',
			KATALAB_SECRET_KEY: 'only-for-tests-only-for-tests-0000',
			KATALAB_IDP_LABEL: 'Test ID'
		};
		admin = account('Ada');
		processes.push(spawn(bin!, [...args, 'serve'], { env, stdio: ['ignore', 'ignore', 'inherit'] }));
		await ready(url, processes[1]!);
	}, 30_000);
	afterAll(async () => {
		processes[1]?.kill();
		processes[0]?.stdin?.end();
		await Promise.all(processes.map((p) => p.exitCode ?? p.signalCode ?? once(p, 'exit')));
	});

	it('begins with a line that an admin pastes', async () => {
		const none = await visitor('/login', { baseURL: url });
		await none.getByRole('button', { name: 'Sign in' }).waitFor();
		expect(await none.getByRole('link', { name: /Continue with/ }).count()).toBe(0);

		const page = await device(admin, '/admin/idp', { baseURL: url });
		await expect.poll(() => page.getByRole('main').textContent()).toContain('Not connected');
		await pictures(page, 'connection-off');
		await page.getByLabel('Line from idp').fill('no line');
		await page.getByLabel('Your password').fill(admin.password);
		await page.getByRole('button', { name: 'Connect', exact: true }).click();
		await expect.poll(() => page.getByRole('alert').textContent()).toContain('the line');

		// Without a key KataLab asks, and shows its code.
		await next({ may_ask: true });
		await page.getByLabel('Line from idp').fill(idp.url);
		await page.getByRole('button', { name: 'Connect', exact: true }).click();
		await page.getByText('WDJB-MJHT').waitFor();
		await pictures(page, 'connection-asks');
		await fetch(idp.control + '/approve', { method: 'POST' });
		await expect.poll(() => page.getByRole('main').textContent(), { timeout: 20_000 }).toContain('Connected as');
		await pictures(page, 'connection-on');
	});

	it('is opened by whoever comes from there for one', async () => {
		await comes('new', 'new@example.org', 'Nina New');
		const page = await visitor('/register', { baseURL: url });
		await page.getByRole('link', { name: 'Continue with Test ID' }).waitFor();
		await pictures(page, 'register');
		await page.getByRole('link', { name: 'Continue with Test ID' }).click();
		await page.getByRole('button', { name: 'Account' }).waitFor();
		expect(new URL(page.url()).pathname).toBe('/');
		await page.goto('/account');
		await page.getByText('Test ID keeps your name').waitFor();

		// Whoever only wanted to sign in is asked.
		await comes('eve', admin.email, 'Eve');
		const other = await visitor('/login', { baseURL: url });
		await other.getByRole('link', { name: 'Continue with Test ID' }).waitFor();
		await pictures(other, 'login');
		await other.getByRole('link', { name: 'Continue with Test ID' }).click();
		await other.waitForURL('**/welcome');
		await other.getByText('There is an account for').waitFor();
		await comes('bob', 'bob@example.org', 'Bob');
		const third = await visitor('/login?next=%2Frustlings', { baseURL: url });
		await third.getByLabel('E-mail').fill('bob@example.org');
		await third.getByLabel('Password').fill(typed);
		await third.getByRole('button', { name: 'Sign in' }).click();
		await third.waitForURL('**/welcome');
		await third.getByRole('button', { name: 'I am new' }).waitFor();
		await pictures(third, 'welcome');
		await third.getByRole('button', { name: 'I am new' }).click();
		await third.waitForURL('**/rustlings');
	});

	it('moves there with one click after the own password, and back', async () => {
		const me = account('Mia');
		const page = await device(me, '/account', { baseURL: url });
		await page.getByRole('button', { name: 'Let Test ID keep it' }).click();
		await page.getByLabel('Password for KataLab').fill('wrong');
		await page.getByRole('button', { name: 'Continue at Test ID' }).click();
		await expect.poll(() => page.getByRole('dialog').getByRole('alert').textContent()).toContain('wrong');
		await page.getByLabel('Password for KataLab').fill(me.password);
		await pictures(page, 'move');
		await comes('mia', me.email, 'Mia');
		await page.getByRole('button', { name: 'Continue at Test ID' }).click();
		await expect.poll(() => page.getByRole('status').first().textContent()).toContain('Done: Test ID keeps your account now');
		await pictures(page, 'account-kept');

		// The page does not say who keeps it; the mail does.
		const lost = await visitor('/password', { baseURL: url });
		await lost.getByLabel('E-mail').fill(me.email);
		await lost.getByRole('button', { name: 'Send the link' }).click();
		await expect.poll(() => mailTo(me.email).catch(() => ''), { timeout: 10_000 }).toContain('Test ID');

		// Its password, from the same form.
		await page.getByLabel('Current password').fill(typed);
		await page.getByLabel('New password').fill('another password');
		await page.getByRole('button', { name: 'Change password' }).click();
		await page.getByText('Password changed').waitFor();
		await next({ claims: { sub: 'mia', email: me.email, name: 'Mia' }, redirect_to_web: true });
		await page.getByLabel('Current password').fill(typed);
		await page.getByLabel('New password').fill('another password');
		await page.getByRole('button', { name: 'Change password' }).click();
		expect(await page.getByRole('link', { name: 'Go there' }).getAttribute('href')).toBe(idp.url + '/account');

		const other = await visitor('/login?next=%2Fconcepts', { baseURL: url });
		await other.getByLabel('E-mail').fill(me.email);
		await other.getByLabel('Password').fill('another password');
		await other.getByRole('button', { name: 'Sign in' }).click();
		await other.getByRole('link', { name: 'Continue at Test ID' }).waitFor();
		await pictures(other, 'login-there');
		await other.getByRole('link', { name: 'Continue at Test ID' }).click();
		await other.waitForURL('**/concepts');

		await comes('mia', me.email, 'Mia');
		await page.getByRole('button', { name: 'Keep it here again' }).click();
		await expect.poll(() => heading(page).textContent()).toBe('Keep your account here again');
		await page.getByText(me.email).waitFor();
		await pictures(page, 'take-back');
		await page.getByLabel('Password').fill('correct horse battery');
		await page.getByRole('button', { name: 'Keep it here' }).click();
		await page.getByRole('button', { name: 'Let Test ID keep it' }).waitFor();
	});

	it('says why it ends, while the page is open', async () => {
		const me = account('Lea');
		const page = await device(me, '/account', { baseURL: url });
		await page.getByRole('button', { name: 'Connect Test ID' }).click();
		await page.getByLabel('Password for KataLab').fill(me.password);
		await comes('lea', me.email, 'Lea');
		await page.getByRole('button', { name: 'Continue at Test ID' }).click();
		await page.getByText('Connected: you can sign in with Test ID now').waitFor();
		await pictures(page, 'account-connected');
		await page.waitForTimeout(500); // the stream of the page is open by then
		await fetch(idp.control + '/close?sub=lea', { method: 'POST' });
		await page.getByText('has closed your account').waitFor({ timeout: 5000 });
		await pictures(page, 'closed');
		await page.getByRole('button', { name: 'Sign out' }).click();
		await page.getByRole('link', { name: 'Sign in' }).first().waitFor();
	});

	it('is seen among the others, and so is one that ends', async () => {
		account('Rescue', '--for', '24h');
		const page = await device(admin, '/admin/accounts', { baseURL: url });
		await page.getByText('Kept by Test ID').first().waitFor();
		await page.getByText(/^Ends /).waitFor();
		await pictures(page, 'accounts');
	});

	it('has a word for the silence of idp', async () => {
		const page = await visitor(undefined, { baseURL: url });
		// 15 minutes are too long for a test; the server's side of it has one of its own.
		await page.route('**/katalab.v1.AccountService/GetMe', async (route) => {
			const answer = await route.fetch({ headers: { ...route.request().headers(), 'content-type': 'application/json' }, postData: '{}' });
			await route.fulfill({ status: answer.status(), contentType: 'application/json', body: JSON.stringify({ ...(await answer.json()), silent: 'Test ID' }) });
		});
		await page.goto('/login?next=%2F');
		await page.getByLabel('E-mail').fill(admin.email);
		await page.getByLabel('Password').fill(admin.password);
		await page.getByRole('button', { name: 'Sign in' }).click();
		await page.getByText('has not answered for a while').waitFor();
		await pictures(page, 'silent');
	});
});
