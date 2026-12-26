import { Code } from '@connectrpc/connect';
import { describe, expect, inject, it } from 'vitest';
import { Browser, newPerson, refused, signedIn } from './client.js';

const url = inject('url');
const admin = inject('admin');

describe('signing in', () => {
	it('sets a cookie scripts cannot read and knows the account', async () => {
		const b = new Browser();
		const { account } = await b.accounts.signIn({ email: ` ${admin.email.toUpperCase()} `, password: admin.password });
		expect(account).toMatchObject({ email: admin.email, name: 'Test admin', isAdmin: true });
		expect(b.setCookie).toMatch(/^katalab_session=\S+;/);
		expect(b.setCookie).toMatch(/HttpOnly/);
		expect(b.setCookie).toMatch(/SameSite=Lax/);
		expect(b.setCookie).toMatch(/Path=\//);
		expect((await b.accounts.getMe({})).account).toEqual(account);
	});

	it('does not say whether e-mail or password was wrong', async () => {
		const b = new Browser();
		const wrong = await refused(b.accounts.signIn({ ...admin, password: 'x' }), Code.Unauthenticated);
		const nobody = await refused(b.accounts.signIn({ email: 'nobody@example.test', password: 'x' }), Code.Unauthenticated);
		expect(nobody).toBe(wrong);
		expect(b.cookie).toBe('');
	});

	it('stops guessing after ten failures', async () => {
		const { email, password } = await newPerson();
		const b = new Browser();
		for (let i = 0; i < 10; i++) await refused(b.accounts.signIn({ email, password: 'x' }), Code.Unauthenticated);
		await refused(b.accounts.signIn({ email, password }), Code.ResourceExhausted);
	});

	it('ends with signing out', async () => {
		const b = await signedIn();
		const stolen = b.cookie;
		await b.accounts.signOut({});
		expect(b.setCookie).toMatch(/Max-Age=0|Max-Age=-1|Expires=Thu, 01 Jan 1970/i);
		b.cookie = stolen;
		await refused(b.accounts.getMe({}), Code.Unauthenticated);
	});
});

describe('without a session', () => {
	it('nothing that belongs to an account works', async () => {
		const b = new Browser();
		const calls = [
			() => b.accounts.getMe({}),
			() => b.accounts.beginLink({}),
			() => b.accounts.beginMove({}),
			() => b.accounts.beginTakeBack({}),
			() => b.accounts.takeBack({}),
			() => b.accounts.getConnection({}),
			() => b.accounts.connectWithLine({}),
			() => b.accounts.listAccounts({}),
			() => b.accounts.createAccount({}),
			() => b.accounts.changePassword({}),
			() => b.accounts.deleteAccount({}),
			() => b.courses.saveWork({}),
			() => b.courses.adoptGuest({})
		];
		for (const call of calls) await refused(call(), Code.Unauthenticated);
		// Whoever idp does not let go on can still leave.
		await b.accounts.signOut({});
		b.cookie = 'katalab_session=made-up';
		await refused(b.accounts.getMe({}), Code.Unauthenticated);
	});
});

describe('accounts', () => {
	it('are made by admins only', async () => {
		const { browser, email } = await newPerson();
		await refused(browser.accounts.listAccounts({}), Code.PermissionDenied);
		await refused(browser.accounts.createAccount({ email: 'x@example.test', name: 'X' }), Code.PermissionDenied);

		const a = await signedIn();
		const list = (await a.accounts.listAccounts({})).accounts.map((x) => x.email);
		expect(list).toContain(email);
		expect(list).toEqual([...list].sort());
		await refused(a.accounts.createAccount({ email: email.toUpperCase(), name: 'Twin' }), Code.AlreadyExists);
		await refused(a.accounts.createAccount({ email: 'no-address', name: 'X' }), Code.InvalidArgument);
		await refused(a.accounts.createAccount({ email: 'y@example.test', name: ' ' }), Code.InvalidArgument);
	});

	it('change their password, which ends the other sessions', async () => {
		const { browser, email, password } = await newPerson();
		const other = await signedIn({ email, password });
		const next = 'a new long password';
		await refused(browser.accounts.changePassword({ currentPassword: 'x', newPassword: next }), Code.InvalidArgument);
		const tooShort = { currentPassword: password, newPassword: 'short' };
		expect(await refused(browser.accounts.changePassword(tooShort), Code.InvalidArgument)).toContain('12');

		await browser.accounts.changePassword({ currentPassword: password, newPassword: next });
		await browser.accounts.getMe({});
		await refused(other.accounts.getMe({}), Code.Unauthenticated);
		await refused(new Browser().accounts.signIn({ email, password }), Code.Unauthenticated);
		await signedIn({ email, password: next });
	});
});

describe('http', () => {
	it('answers the probes', async () => {
		for (const path of ['/healthz', '/readyz']) {
			const res = await fetch(url + path);
			expect([res.status, await res.text()]).toEqual([200, 'ok']);
		}
	});

	it('refuses a page of another site', async () => {
		const b = await signedIn();
		b.headers = { 'Sec-Fetch-Site': 'cross-site', Origin: 'https://evil.test' };
		await expect(b.accounts.getMe({})).rejects.toThrow();
		const res = await fetch(url + '/katalab.v1.AccountService/GetMe', {
			method: 'POST',
			headers: { 'Content-Type': 'application/json', Cookie: b.cookie, Origin: 'https://evil.test' },
			body: '{}'
		});
		expect(res.status).toBe(403);
		b.headers = { 'Sec-Fetch-Site': 'same-origin', Origin: url };
		await b.accounts.getMe({});
	});

	it('sets the protective headers', async () => {
		const { headers } = await fetch(url + '/healthz');
		expect(headers.get('x-content-type-options')).toBe('nosniff');
		expect(headers.get('x-frame-options')).toBe('DENY');
		expect(headers.get('referrer-policy')).toBe('same-origin');
	});

	it('refuses a request that is too large', async () => {
		const b = await signedIn();
		await refused(b.courses.saveWork({ source: 'x'.repeat(2 << 20) }), Code.ResourceExhausted);
	});
});
