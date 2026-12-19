import { Code } from '@connectrpc/connect';
import { describe, expect, inject, it } from 'vitest';
import { Browser, mailTo, newAddress, newPerson, refused, signedIn, tokenIn } from './client.js';

const url = inject('url');
const password = 'a long enough password';

describe('registering by e-mail', () => {
	it('makes the account when the link is used, once', async () => {
		const [b, email] = [new Browser(), newAddress()];
		await b.accounts.register({ name: ' Pat ', email: email.toUpperCase(), password });
		await refused(b.accounts.signIn({ email, password }), Code.Unauthenticated);
		const mail = await mailTo(email);
		expect(mail).toContain(`${url}/confirm#`);
		expect(mail).not.toContain('Pat');

		const elsewhere = new Browser(); // the mail is read on the phone
		const { account } = await elsewhere.accounts.confirmRegistration({ token: tokenIn(mail) });
		expect(account).toMatchObject({ email, name: 'Pat', isAdmin: false, hasPassword: true, hasGoogle: false });
		expect((await elsewhere.accounts.getMe({})).account?.email).toBe(email);
		await signedIn({ email, password });
		await refused(b.accounts.confirmRegistration({ token: tokenIn(mail) }), Code.NotFound);
		await refused(b.accounts.resetPassword({ token: tokenIn(mail), newPassword: password }), Code.NotFound);
	});

	it('does not tell who has an account', async () => {
		const { email } = await newPerson();
		const b = new Browser();
		await b.accounts.register({ name: 'X', email, password });
		expect(await mailTo(email)).toContain('already an account');
		const nobody = newAddress();
		await b.accounts.requestPassword({ email: nobody });
		expect(await mailTo(nobody)).toContain('no\naccount with this address');
	});

	it('checks what was entered before any mail goes out', async () => {
		const b = new Browser();
		const bad = (change: object) =>
			refused(b.accounts.register({ name: 'X', email: newAddress(), password, ...change }), Code.InvalidArgument);
		await bad({ name: ' ' });
		await bad({ email: 'nobody' });
		await bad({ email: 'a@example.test\r\nBcc: b@example.test' });
		expect(await bad({ password: 'short' })).toContain('12');
	});

	it('sends nobody a flood of mails', async () => {
		const email = newAddress();
		for (let i = 0; i < 3; i++) await new Browser().accounts.requestPassword({ email });
		await refused(new Browser().accounts.requestPassword({ email }), Code.ResourceExhausted);
		const b = new Browser();
		for (let i = 0; i < 10; i++) await b.accounts.requestPassword({ email: newAddress() });
		await refused(b.accounts.requestPassword({ email: newAddress() }), Code.ResourceExhausted);
	});
});

describe('a forgotten password', () => {
	it('is replaced, and every other session ends', async () => {
		const { browser, email, password: old } = await newPerson();
		const b = new Browser();
		await b.accounts.requestPassword({ email });
		const token = tokenIn(await mailTo(email));
		await refused(b.accounts.resetPassword({ token, newPassword: 'short' }), Code.InvalidArgument);
		await b.accounts.resetPassword({ token, newPassword: password });
		await b.accounts.getMe({});
		await refused(browser.accounts.getMe({}), Code.Unauthenticated);
		await refused(new Browser().accounts.signIn({ email, password: old }), Code.Unauthenticated);
		await signedIn({ email, password });
		await refused(b.accounts.resetPassword({ token, newPassword: password }), Code.NotFound);
	});
});

/** Signs in at the provider of setup.ts and returns where it ends. */
async function withGoogle(b: Browser, claims: object, next = '/rustlings', change: Record<string, string> = {}) {
	const to = new URL(await b.follow('/auth/google/start?next=' + encodeURIComponent(next)));
	const q = to.searchParams;
	expect(to.origin).toBe(inject('google'));
	expect(q.get('scope')).toBe('openid email profile');
	const body = { claims, nonce: q.get('nonce'), challenge: q.get('code_challenge'), redirect: q.get('redirect_uri'), ...change };
	const { code } = (await (await fetch(inject('google') + '/issue', { method: 'POST', body: JSON.stringify(body) })).json()) as { code: string };
	return b.follow(`/auth/google/callback?state=${change.state ?? q.get('state')}&code=${code}`);
}
const gina = () => ({ sub: crypto.randomUUID(), email: newAddress(), email_verified: true, name: 'Gina' });

describe('signing in with Google', () => {
	it('makes an account the first time and finds it again', async () => {
		const [b, who] = [new Browser(), gina()];
		expect(await withGoogle(b, who)).toBe('/rustlings');
		const { account } = await b.accounts.getMe({});
		expect(account).toMatchObject({ email: who.email, name: 'Gina', hasPassword: false, hasGoogle: true });

		const again = new Browser();
		await withGoogle(again, { ...who, email: newAddress(), name: 'New name' });
		expect((await again.accounts.getMe({})).account?.id).toBe(account!.id);

		// No password yet: neither an empty nor any other one works.
		await refused(new Browser().accounts.signIn({ email: who.email, password: '' }), Code.Unauthenticated);
		await b.accounts.requestPassword({ email: who.email });
		await b.accounts.resetPassword({ token: tokenIn(await mailTo(who.email)), newPassword: password });
		expect((await (await signedIn({ email: who.email, password })).accounts.getMe({})).account).toMatchObject({ id: account!.id, hasGoogle: true });
	});

	it('joins the account with the same confirmed address', async () => {
		const p = await newPerson();
		const before = (await p.browser.accounts.getMe({})).account!;
		const who = { ...gina(), email: p.email.toUpperCase() };
		const stranger = new Browser();
		expect(await withGoogle(stranger, { ...who, email_verified: false })).toBe('/login?problem=google_unconfirmed');
		await refused(stranger.accounts.getMe({}), Code.Unauthenticated);

		const b = new Browser();
		await withGoogle(b, who);
		expect((await b.accounts.getMe({})).account).toMatchObject({ id: before.id, hasPassword: true, hasGoogle: true });
		expect(await withGoogle(new Browser(), { ...gina(), email: p.email })).toBe('/login?problem=google_other');
	});

	it('refuses what does not belong to this try', async () => {
		const wrong = { state: 'google_interrupted', nonce: 'google_failed', challenge: 'google_offline' };
		for (const [what, problem] of Object.entries(wrong)) {
			const b = new Browser();
			expect(await withGoogle(b, gina(), '/', { [what]: 'made-up' })).toBe('/login?problem=' + problem);
			await refused(b.accounts.getMe({}), Code.Unauthenticated);
		}
		const b = new Browser();
		expect(await withGoogle(b, { ...gina(), aud: 'another-client' })).toBe('/login?problem=google_failed');
		expect(await withGoogle(b, { ...gina(), exp: 1 })).toBe('/login?problem=google_failed');
		// Somebody else's link: this browser has not begun anything.
		expect(await new Browser().follow('/auth/google/callback?state=x&code=y')).toBe('/login?problem=google_interrupted');
		expect(await new Browser().follow('/auth/google/callback?error=access_denied')).toBe('/login');
	});

	it('leads back to pages of this site only', async () => {
		for (const next of ['https://evil.test/', '//evil.test', '/\\evil.test', 'evil', '']) {
			expect(await withGoogle(new Browser(), gina(), next)).toBe('/');
		}
	});
});

describe('deleting the account', () => {
	it('leaves nothing', async () => {
		const p = await newPerson();
		const save = (b: Browser) => b.courses.saveWork({ exerciseId: 'rustlings/if1', source: 'mine', version: 0n });
		await save(p.browser);
		await refused(p.browser.accounts.deleteAccount({ email: 'x@example.test', password: p.password }), Code.InvalidArgument);
		await refused(p.browser.accounts.deleteAccount({ email: p.email, password: 'wrong' }), Code.InvalidArgument);
		const other = await signedIn({ email: p.email, password: p.password });
		await p.browser.accounts.deleteAccount({ email: p.email, password: p.password });
		await refused(other.accounts.getMe({}), Code.Unauthenticated);
		await refused(new Browser().accounts.signIn({ email: p.email, password: p.password }), Code.Unauthenticated);

		// The address is free again, and starts from nothing.
		const b = new Browser();
		await b.accounts.register({ name: 'Again', email: p.email, password });
		await b.accounts.confirmRegistration({ token: tokenIn(await mailTo(p.email)) });
		expect((await b.courses.getExercise({ id: 'rustlings/if1' })).work?.version).toBe(0n);
	});

	it('works without a password for who has none', async () => {
		const [b, who] = [new Browser(), gina()];
		await withGoogle(b, who);
		await b.accounts.deleteAccount({ email: who.email });
		await refused(b.accounts.getMe({}), Code.Unauthenticated);
	});
});
