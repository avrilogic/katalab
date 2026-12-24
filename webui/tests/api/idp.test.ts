import { Code } from '@connectrpc/connect';
import { describe, expect, inject, it } from 'vitest';
import { Browser, codeIn, mailTo, newAddress, newPerson, refused, signedIn } from './client.js';

/** Goes to the provider of setup.ts as this person and returns where it ends. */
async function withIdp(b: Browser, sub: string, begin = '/auth/idp/start?next=%2Frustlings', change: Record<string, string> = {}, claims: object = {}) {
	const to = new URL(await b.follow(begin));
	const q = to.searchParams;
	expect(to.origin).toBe(inject('idp'));
	expect(q.get('scope')).toBe('openid');
	const body = { claims: { sub, ...claims }, nonce: q.get('nonce'), challenge: q.get('code_challenge'), redirect: q.get('redirect_uri'), ...change };
	const { code } = (await (await fetch(inject('idp') + '/issue', { method: 'POST', body: JSON.stringify(body) })).json()) as { code: string };
	const iss = encodeURIComponent(change.iss ?? inject('idp'));
	return b.follow(`/auth/idp/callback?state=${change.state ?? q.get('state')}&code=${code}&iss=${iss}`);
}
const connect = '/auth/idp/connect';
const begins = (b: Browser, sub: string) => withIdp(b, sub, connect);
const problem = (code: string) => '/login?problem=idp_' + code;
const trouble = (code: string) => '/account?problem=idp_' + code;

/** Somebody whose account is connected with this person at the provider. */
async function connected(sub: string = crypto.randomUUID()) {
	const p = await newPerson();
	expect(await begins(p.browser, sub)).toBe('/idp');
	await p.browser.accounts.confirmIdp({ code: codeIn(await mailTo(p.email)) });
	return { ...p, sub };
}

describe('connecting the own identity provider', () => {
	it('needs the code from the mail, in the browser that began', async () => {
		const [p, sub] = [await newPerson(), crypto.randomUUID()];
		const before = (await p.browser.accounts.getMe({})).account!;
		expect(before.hasIdp).toBe(false);
		// At the provider the person signs in anew.
		expect(new URL(await p.browser.follow(connect)).searchParams.get('prompt')).toBe('login');
		expect(await begins(p.browser, sub)).toBe('/idp');
		expect(p.browser.setCookie).toMatch(/^katalab_idp_code=.*HttpOnly; SameSite=Lax/);
		expect(await withIdp(new Browser(), sub)).toBe(problem('unknown'));

		const mail = await mailTo(p.email);
		expect(mail).toContain('Test ID from now on');
		const code = codeIn(mail);
		await refused(p.browser.accounts.confirmIdp({ code: 'AAAAA-AAAAA' }), Code.InvalidArgument);
		const elsewhere = await signedIn({ email: p.email, password: p.password });
		await refused(elsewhere.accounts.confirmIdp({ code }), Code.NotFound);
		expect((await p.browser.accounts.getMe({})).account?.hasIdp).toBe(false);

		const { account } = await p.browser.accounts.confirmIdp({ code: ` ${code.toLowerCase().replace('-', ' ')} ` });
		expect(account).toMatchObject({ id: before.id, hasPassword: true, hasIdp: true });
		expect(p.browser.cookie).not.toContain('katalab_idp');
		await refused(p.browser.accounts.confirmIdp({ code }), Code.NotFound);

		const b = new Browser();
		expect(await withIdp(b, sub)).toBe('/rustlings');
		expect((await b.accounts.getMe({})).account?.id).toBe(before.id);
		await signedIn({ email: p.email, password: p.password });
	});

	it('is for who is signed in, from beginning to end', async () => {
		expect(await new Browser().follow(connect)).toBe(trouble('failed'));
		await refused(new Browser().accounts.confirmIdp({ code: 'AAAAA-AAAAA' }), Code.Unauthenticated);
		await refused(new Browser().accounts.disconnectIdp({}), Code.Unauthenticated);

		// Somebody else signs in while the browser is at the provider: nothing happens to them.
		const [p, other] = [await newPerson(), await newPerson()];
		const q = new URL(await p.browser.follow(connect)).searchParams;
		await p.browser.accounts.signIn(other);
		expect(await p.browser.follow(`/auth/idp/callback?state=${q.get('state')}&code=x&iss=${inject('idp')}`)).toBe(trouble('interrupted'));
		// Or while it waits for the code.
		const third = await newPerson();
		await begins(third.browser, crypto.randomUUID());
		await third.browser.accounts.signIn(other);
		await refused(third.browser.accounts.confirmIdp({ code: codeIn(await mailTo(third.email)) }), Code.InvalidArgument);
		expect((await third.browser.accounts.getMe({})).account?.hasIdp).toBe(false);
	});

	it('takes nobody away from somebody else', async () => {
		const p = await connected();
		const other = await newPerson();
		expect(await begins(other.browser, p.sub)).toBe(trouble('taken'));
		await expect(mailTo(other.email)).rejects.toThrow('no mail');
		expect(await begins(p.browser, crypto.randomUUID())).toBe(trouble('connected'));

		// Two begin with the same one: the first code counts.
		const sub = crypto.randomUUID();
		const [a, b] = [await newPerson(), await newPerson()];
		for (const v of [a, b]) expect(await begins(v.browser, sub)).toBe('/idp');
		await a.browser.accounts.confirmIdp({ code: codeIn(await mailTo(a.email)) });
		await refused(b.browser.accounts.confirmIdp({ code: codeIn(await mailTo(b.email)) }), Code.PermissionDenied);
	});

	it('sends nobody a flood of codes', async () => {
		const p = await newPerson();
		for (let i = 0; i < 3; i++) expect(await begins(p.browser, crypto.randomUUID())).toBe('/idp');
		expect(await begins(p.browser, crypto.randomUUID())).toBe(trouble('many_mails'));
	});
});

describe('signing in with the own identity provider', () => {
	it('is offered by its name', async () => {
		expect((await new Browser().site.getSite({})).idp).toBe('Test ID');
	});

	it('never finds or makes an account by an address', async () => {
		const p = await newPerson();
		const b = new Browser();
		const same = { email: p.email, email_verified: true, name: 'Person', preferred_username: 'Person' };
		expect(await withIdp(b, crypto.randomUUID(), undefined, {}, same)).toBe(problem('unknown'));
		await refused(b.accounts.getMe({}), Code.Unauthenticated);
		const fresh = newAddress();
		expect(await withIdp(b, crypto.randomUUID(), undefined, {}, { ...same, email: fresh })).toBe(problem('unknown'));
		await b.accounts.requestPassword({ email: fresh });
		expect(await mailTo(fresh)).toContain('no\naccount with this address');
		expect((await p.browser.accounts.getMe({})).account?.hasIdp).toBe(false);
	});

	it('refuses what does not belong to this try', async () => {
		const { sub } = await connected();
		const wrong = { state: 'interrupted', nonce: 'failed', challenge: 'failed', iss: 'failed' };
		for (const [what, code] of Object.entries(wrong)) {
			const b = new Browser();
			expect(await withIdp(b, sub, undefined, { [what]: 'made-up' }), what).toBe(problem(code));
			await refused(b.accounts.getMe({}), Code.Unauthenticated);
		}
		expect(await withIdp(new Browser(), sub, undefined, {}, { aud: 'another-client' })).toBe(problem('failed'));
		expect(await withIdp(new Browser(), sub, undefined, {}, { exp: 1 })).toBe(problem('failed'));
		// Somebody else's link: this browser has not begun anything.
		expect(await new Browser().follow('/auth/idp/callback?state=x&code=y')).toBe(problem('interrupted'));
		expect(await new Browser().follow('/auth/idp/callback?error=access_denied')).toBe(problem('interrupted'));
	});

	it('takes an answer once, even if the browser keeps its cookie', async () => {
		const b = new Browser();
		const q = new URL(await b.follow('/auth/idp/start')).searchParams;
		const cookie = b.cookie;
		const back = `/auth/idp/callback?state=${q.get('state')}&error=access_denied&iss=${encodeURIComponent(inject('idp'))}`;
		expect(await b.follow(back)).toBe(problem('refused'));
		expect(b.cookie).toBe('');
		b.cookie = cookie;
		expect(await b.follow(back)).toBe(problem('interrupted'));
	});

	it('leads back to pages of this site only', async () => {
		const { sub } = await connected();
		for (const next of ['https://evil.test/', '//evil.test', '/\\evil.test', 'evil', '']) {
			expect(await withIdp(new Browser(), sub, '/auth/idp/start?next=' + encodeURIComponent(next))).toBe('/');
		}
	});
});

describe('disconnecting the own identity provider', () => {
	it('ends what came in by it', async () => {
		const p = await connected();
		const b = new Browser();
		await withIdp(b, p.sub);
		expect((await p.browser.accounts.disconnectIdp({})).account?.hasIdp).toBe(false);
		await refused(b.accounts.getMe({}), Code.Unauthenticated);
		expect((await p.browser.accounts.getMe({})).account?.hasIdp).toBe(false);
		expect(await withIdp(b, p.sub)).toBe(problem('unknown'));
		// And it can be connected again, here or elsewhere.
		await connected(p.sub);
	});

	it('goes with the account', async () => {
		const p = await connected();
		await p.browser.accounts.deleteAccount({ email: p.email, password: p.password });
		expect(await withIdp(new Browser(), p.sub)).toBe(problem('unknown'));
		await connected(p.sub);
	});
});
