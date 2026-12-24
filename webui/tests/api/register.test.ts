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
/** Somebody of a Google Workspace: Google speaks for the address. */
const gina = () => ({ sub: crypto.randomUUID(), email: newAddress(), email_verified: true, hd: 'example.test', name: 'Gina' });
/** A Google account made with an address that Google does not host: `hd` is missing. */
const fred = (email = newAddress()) => ({ sub: crypto.randomUUID(), email, email_verified: true, name: 'Fred' });
/** The code in a mail. */
const codeIn = (mail: string) => mail.match(/^[A-Z2-7]{5}-[A-Z2-7]{5}$/m)?.[0] ?? '';
const codePage = '/google?next=%2Frustlings';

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

	it.each([
		['of a Workspace', newAddress(), { hd: 'example.test' }],
		['of Gmail', `p-${crypto.randomUUID()}@gmail.com`, {}]
	])('joins the account with the same address %s, and tells it', async (_, email, more) => {
		const p = await newPerson(email);
		const before = (await p.browser.accounts.getMe({})).account!;
		const who = { ...fred(email.toUpperCase()), ...more };
		const stranger = new Browser();
		expect(await withGoogle(stranger, { ...who, email_verified: false })).toBe('/login?problem=google_unconfirmed');
		await refused(stranger.accounts.getMe({}), Code.Unauthenticated);

		const b = new Browser();
		expect(await withGoogle(b, who)).toBe('/rustlings');
		expect((await b.accounts.getMe({})).account).toMatchObject({ id: before.id, hasPassword: true, hasGoogle: true });
		expect(await withGoogle(new Browser(), { ...gina(), email })).toBe('/login?problem=google_other');

		const mail = await mailTo(email);
		expect(mail).toContain(`${url}/google/undo#`);
		await refused(new Browser().accounts.confirmRegistration({ token: tokenIn(mail) }), Code.NotFound);
		const anywhere = new Browser(); // whoever undoes it need not be signed in
		await anywhere.accounts.disconnectGoogle({ token: tokenIn(mail) });
		await refused(b.accounts.getMe({}), Code.Unauthenticated);
		await refused(p.browser.accounts.getMe({}), Code.Unauthenticated);
		const { account } = await (await signedIn({ email, password: p.password })).accounts.getMe({});
		expect(account).toMatchObject({ id: before.id, hasGoogle: false });
		await refused(anywhere.accounts.disconnectGoogle({ token: tokenIn(mail) }), Code.NotFound);
	});

	it('tells an account even if somebody has used up its mails', async () => {
		const p = await newPerson();
		for (let i = 0; i < 3; i++) await new Browser().accounts.requestPassword({ email: p.email });
		await withGoogle(new Browser(), { ...gina(), email: p.email });
		expect(await mailTo(p.email)).toContain('/google/undo#');
	});

	it('asks for a code before it joins an account Google does not speak for', async () => {
		const p = await newPerson();
		const before = (await p.browser.accounts.getMe({})).account!;
		const who = fred(p.email);
		const b = new Browser();
		expect(await withGoogle(b, who)).toBe(codePage);
		expect(b.setCookie).toMatch(/^katalab_google_code=.*HttpOnly; SameSite=Lax/);
		await refused(b.accounts.getMe({}), Code.Unauthenticated);
		expect((await p.browser.accounts.getMe({})).account?.hasGoogle).toBe(false);

		const code = codeIn(await mailTo(p.email));
		await refused(b.accounts.confirmGoogle({ code: 'AAAAA-AAAAA' }), Code.InvalidArgument);
		// The code alone is worth nothing: neither in a fresh browser nor in one that waits for another code.
		await refused(new Browser().accounts.confirmGoogle({ code }), Code.NotFound);
		const other = new Browser();
		await withGoogle(other, fred());
		await refused(other.accounts.confirmGoogle({ code }), Code.InvalidArgument);
		expect((await p.browser.accounts.getMe({})).account?.hasGoogle).toBe(false);

		const { account } = await b.accounts.confirmGoogle({ code: ` ${code.toLowerCase().replace('-', ' ')} ` });
		expect(account).toMatchObject({ id: before.id, hasPassword: true, hasGoogle: true });
		expect((await b.accounts.getMe({})).account?.id).toBe(before.id);
		await signedIn({ email: p.email, password: p.password });
		expect(b.cookie).not.toContain('katalab_google_code');

		// Connected is connected, whatever the address is by now.
		const again = new Browser();
		expect(await withGoogle(again, { ...who, email: newAddress() })).toBe('/rustlings');
		expect((await again.accounts.getMe({})).account?.id).toBe(before.id);
	});

	it('makes no account for such an address before the code', async () => {
		const [b, who] = [new Browser(), fred()];
		expect(await withGoogle(b, who)).toBe(codePage);
		const first = codeIn(await mailTo(who.email));
		const patient = new Browser();
		await withGoogle(patient, who);
		const second = codeIn(await mailTo(who.email));

		// Still free: nobody has an account here.
		await new Browser().accounts.requestPassword({ email: who.email });
		expect(await mailTo(who.email)).toContain('no\naccount with this address');

		const { account } = await b.accounts.confirmGoogle({ code: first });
		expect(account).toMatchObject({ email: who.email, name: 'Fred', hasPassword: false, hasGoogle: true });
		await refused(b.accounts.confirmGoogle({ code: first }), Code.NotFound);
		// The other try ends in the same account.
		expect((await patient.accounts.confirmGoogle({ code: second })).account?.id).toBe(account!.id);
	});

	it('shows a stranger the same, account or not', async () => {
		const taken = await newPerson();
		await withGoogle(new Browser(), { ...gina(), email: taken.email });
		const seen = async (email: string) => {
			const b = new Browser();
			const page = await withGoogle(b, fred(email));
			const mail = await mailTo(email);
			const cookie = b.setCookie.replace(/=[^;]*/, '');
			return { b, code: codeIn(mail), shown: { page, cookie, mail: mail.replace(codeIn(mail), 'CODE') } };
		};
		const nobody = await seen(newAddress());
		expect(nobody.shown.page).toBe(codePage);
		expect(nobody.shown.mail).toContain('CODE');
		expect((await seen((await newPerson()).email)).shown).toEqual(nobody.shown);
		const other = await seen(taken.email);
		expect(other.shown).toEqual(nobody.shown);
		// Only with the code is it told that another Google account is there.
		expect(await refused(other.b.accounts.confirmGoogle({ code: other.code }), Code.PermissionDenied)).toContain('another Google account');
		await refused(other.b.accounts.getMe({}), Code.Unauthenticated);
	});

	it('sends nobody a flood of codes', async () => {
		const email = newAddress();
		for (let i = 0; i < 3; i++) expect(await withGoogle(new Browser(), fred(email))).toBe(codePage);
		expect(await withGoogle(new Browser(), fred(email))).toBe('/login?problem=google_many_mails');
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
			expect(await withGoogle(new Browser(), fred(), next)).toBe('/google?next=%2F');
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
