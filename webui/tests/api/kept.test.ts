// Accounts that idp keeps (docu/architecture.md, "Who keeps an account"): it opens them,
// signs in and out, and takes them over and gives them back. What idp can say wrong is
// tested in idp-kit; the connection itself in connection.test.ts, and what happens when
// somebody is gone there in gone.test.ts.
import { Code, ConnectError } from '@connectrpc/connect';
import { afterAll, beforeAll, describe, expect, inject, it } from 'vitest';
import { Opening } from '../../src/lib/gen/katalab/v1/account_pb.js';
import { WorkState } from '../../src/lib/gen/katalab/v1/course_pb.js';
import { Browser, newAddress, refused, signedIn } from './client.js';
import type { Person } from './idp.js';
import { eventually, Installation, me, soon, state } from './installation.js';

const password = 'a long enough password';
const wrong = 'e-mail or password is wrong';

let i: Installation, label: string;

beforeAll(async () => {
	i = await Installation.start(() => ({
		KATALAB_GOOGLE_ISSUER: inject('google'),
		KATALAB_GOOGLE_CLIENT_ID: 'test-client',
		KATALAB_GOOGLE_CLIENT_SECRET: 'test-secret'
	}));
	label = new URL(i.idp.issuer).host;
});
afterAll(() => i?.close());

const signIn = (email: string, password: string, b = i.browser(), next = '') => b.accounts.signIn({ email, password, next });
/** How often idp was asked about a password with this address. */
const asked = (email: string) => i.idp.typed.filter((t) => t.username === email).length;

describe('idp', () => {
	it('opens an account, and signs in to it again', async () => {
		const { b, ada } = await i.opened({ email: `Ada-${crypto.randomUUID()}@Example.test` });
		const account = await me(b);
		expect(account).toMatchObject({ email: ada.email.toLowerCase(), name: 'There', hasPassword: false, hasIdp: true, keptBy: label });

		const again = i.browser();
		expect(await i.through(again, ada, '?next=/dsa')).toBe('/dsa');
		expect((await me(again)).id).toBe(account.id);
		// What idp calls them counts here, too.
		const email = newAddress();
		i.idp.events.rename(ada.sub, 'Ada B.', email);
		await soon(() => me(b)).toMatchObject({ name: 'Ada B.', email });
	});

	it('asks who only wanted to sign in, for they may have an account here', async () => {
		const { email } = await i.account();
		const b = i.browser();
		expect(await i.through(b, i.person({ email, name: 'Bob' }), '?next=/dsa')).toBe('/welcome');
		await refused(b.accounts.getMe({}), Code.Unauthenticated);
		expect(await b.accounts.getNewcomer({})).toMatchObject({ email, name: 'Bob', opening: Opening.TAKEN });
		await refused(b.accounts.joinAsNewcomer({}), Code.AlreadyExists);
		await refused(b.accounts.linkNewcomer({ email, password: 'wrong' }), Code.Unauthenticated);
		// Another browser has nothing to answer.
		await refused(i.browser().accounts.joinAsNewcomer({}), Code.NotFound);

		const [eve, hers] = [i.person(), i.browser()];
		expect(await i.through(hers, eve)).toBe('/welcome');
		expect(await hers.accounts.joinAsNewcomer({})).toMatchObject({ account: { email: eve.email, keptBy: label }, next: '/' });
		await refused(hers.accounts.getNewcomer({}), Code.NotFound);
		await eventually(() => i.idp.events.compared.accounts).toContain(eve.sub);
	});

	it('opens nothing with an address that it has not confirmed', async () => {
		const b = i.browser();
		expect(await i.through(b, i.person(), '?signup=1', { unconfirmed: true })).toBe('/welcome');
		expect((await b.accounts.getNewcomer({})).opening).toBe(Opening.NO_ADDRESS);
		await refused(b.accounts.joinAsNewcomer({}), Code.FailedPrecondition);
	});

	it('has to announce a sign-in', async () => {
		const b = i.browser();
		expect(await i.through(b, i.person(), '?signup=1', { unannounced: true })).toBe('/register?problem=idp_unconfirmed');
		await refused(b.accounts.getMe({}), Code.Unauthenticated);
	});
});

/** Opens the stream that every page has; returns what it has ended with, if it has within this time. */
async function watching(b: Browser) {
	const stream = b.live.watch({})[Symbol.asyncIterator]();
	expect((await stream.next()).value?.event.case).toBe('ready');
	const read = async () => {
		while (!(await stream.next()).done);
		return 'nothing';
	};
	const over = read().catch((err) => Code[ConnectError.from(err).code]);
	return (within = 2000) => Promise.race([over, new Promise((done) => setTimeout(() => done('it goes on'), within))]);
}

describe('a session', () => {
	it('ends with the one at idp', async () => {
		const [{ b, ada }, other] = [await i.opened(), await i.opened()];
		const [hers, theirs] = [await watching(b), await watching(other.b)];
		for (const sid of i.idp.events.of(ada.sub)) i.idp.events.end(sid);
		expect(await hers()).toBe('Unauthenticated');
		await soon(() => state(b)).toBe('Unauthenticated');
		// Nobody else notices anything.
		expect(await state(other.b)).toBe('in');
		expect(await theirs(0)).toBe('it goes on');
		// With an account go its sessions there.
		i.idp.events.turn(other.ada.sub, 'closed');
		expect(await theirs()).toBe('Unauthenticated');
	});

	it('of a password of here follows the account at idp, if it is connected', async () => {
		const { b, eve, email, password } = await i.connected();
		const ended = await watching(b);
		i.idp.events.turn(eve.sub, 'closed');
		expect(await ended()).toBe('PermissionDenied');
		await soon(() => state(b)).toBe('PermissionDenied');
		await refused(signIn(email, password), Code.PermissionDenied);

		i.idp.events.turn(eve.sub, 'open');
		await soon(() => state(b)).toBe('in');
		// It is called as here, and can leave at any time.
		expect(await me(b)).toMatchObject({ email, name: 'Here', keptBy: '', hasIdp: true });
		expect((await b.accounts.disconnectIdp({})).account?.hasIdp).toBe(false);
		i.idp.events.turn(eve.sub, 'gone');
		await eventually(() => i.idp.events.compared.accounts).not.toContain(eve.sub);
		expect(await state(b)).toBe('in');
	});
});

describe('address and password that somebody types here', () => {
	it('go to idp, unless the account is kept here', async () => {
		const { ada } = await i.opened();
		const bob = await i.account();
		const b = i.browser();
		expect((await signIn(` ${ada.email.toUpperCase()} `, ada.password, b)).account).toMatchObject({ email: ada.email, keptBy: label });
		// idp counts tries by the address of the browser, not by that of KataLab.
		expect(i.idp.typed.at(-1)).toMatchObject({ username: ada.email, client_ip: b.address });

		// Everything that is wrong is told in the same words.
		const nobody = newAddress();
		for (const email of [ada.email, nobody, bob.email]) {
			expect(await refused(signIn(email, 'wrong'), Code.Unauthenticated)).toBe(wrong);
		}
		expect([asked(ada.email), asked(nobody), asked(bob.email)]).toEqual([2, 1, 0]);
		await signIn(bob.email, bob.password);
		expect(asked(bob.email)).toBe(0);
	});

	it('lead whoever is protected better to idp, and then to where they wanted to be', async () => {
		const { ada } = await i.opened({ strong: true });
		const b = i.browser();
		const { account, address } = await signIn(ada.email, ada.password, b, '/dsa');
		expect(account).toBeUndefined();
		expect(new URL(address).origin).toBe(i.idp.issuer);
		await refused(b.accounts.getMe({}), Code.Unauthenticated);
		expect(await i.back(b, address, ada)).toBe('/dsa');
		expect((await me(b)).email).toBe(ada.email);
	});

	it('of somebody new lead to the same question as the way there', async () => {
		const [b, ada] = [i.browser(), i.person()];
		expect(await signIn(ada.email, ada.password, b)).toMatchObject({ newcomer: true, address: '' });
		expect((await b.accounts.joinAsNewcomer({})).account?.email).toBe(ada.email);
		expect((await me(b)).keptBy).toBe(label);
	});

	it('are refused like wrong ones if idp does not let KataLab ask', async () => {
		const { ada } = await i.opened();
		i.idp.says = { status: 400, error: 'unauthorized_client' };
		expect(await refused(signIn(ada.email, ada.password), Code.Unauthenticated)).toBe(wrong);
		i.idp.says = { status: 429, error: 'slow_down' };
		await refused(signIn(ada.email, ada.password), Code.ResourceExhausted);
	});
});

describe('the password of an account that idp keeps', () => {
	it('is changed there, from here', async () => {
		const { b, ada } = await i.opened();
		const other = i.browser();
		await signIn(ada.email, ada.password, other);
		const change = (currentPassword: string, newPassword: string) => b.accounts.changePassword({ currentPassword, newPassword });
		await refused(change('wrong', password), Code.InvalidArgument);
		await refused(change(ada.password, 'short'), Code.InvalidArgument);
		ada.strong = true;
		expect((await change(ada.password, password)).address).toBe(`${i.idp.issuer}/account`);
		ada.strong = false;

		expect((await change(ada.password, password)).address).toBe('');
		await soon(() => state(other)).toBe('Unauthenticated');
		expect(await state(b)).toBe('in');
		await signIn(ada.email, password, other);
	});
});

// A design task needs no runner: whoever thinks it is done ticks it.
const task = 'system-design/link-shortener';
const solve = (b: Browser) => b.courses.tickDesign({ exerciseId: task });
const solved = async (b: Browser) => (await b.courses.getExercise({ id: task })).work?.state === WorkState.SOLVED;

describe('an account of here', () => {
	const begin = async (b: Browser, password: string) => (await b.accounts.beginMove({ password })).address;

	it('moves to idp, with its password and its work', async () => {
		const { b, email, password } = await i.here(true);
		const second = await signedIn({ email, password }, i.url);
		const { id } = await me(b);
		await solve(b);
		const ada = i.person();

		await refused(b.accounts.beginMove({ password: 'wrong' }), Code.InvalidArgument);
		// A sign-in there is not a yes, and a no is none either.
		expect(await i.back(b, await begin(b, password), ada, { unasked: true })).toBe('/account?problem=idp_refused');
		expect(await i.back(b, await begin(b, password), ada, { error: 'access_denied' })).toBe('/account?problem=idp_cancelled');
		// Nor one in another browser, though it is signed in.
		const thief = await i.here();
		expect(await i.back(thief.b, await begin(b, password), ada)).toBe('/login?problem=idp_interrupted');
		for (const browser of [b, thief.b]) expect(await me(browser)).toMatchObject({ keptBy: '', hasPassword: true, hasIdp: false });

		expect(await i.back(b, await begin(b, password), ada)).toBe('/account?done=moved');
		expect(await me(b)).toMatchObject({ id, email: ada.email, hasPassword: false, keptBy: label, isAdmin: true });
		expect(i.idp.wanted).toMatchObject({
			idp_purpose: 'move',
			move_email: email,
			move_name: 'Here',
			move_hash: expect.stringMatching(/^\$argon2id\$v=19\$m=19456,t=2,p=1\$/)
		});
		expect(await solved(b)).toBe(true);
		expect(await state(second)).toBe('Unauthenticated');
		await refused(signIn(email, password), Code.Unauthenticated);
		await refused(b.accounts.beginMove({ password }), Code.FailedPrecondition);
		await refused(b.accounts.disconnectIdp({}), Code.FailedPrecondition);
		// idp hears who looks after KataLab, and how many accounts it does not keep.
		await eventually(() => i.idp.events.compared.administrators).toEqual([ada.sub]);
		const [here] = await i.db.query(`SELECT count(*) AS n FROM accounts WHERE kept_by = ''`);
		await eventually(() => i.idp.events.compared.kept_here).toBe(Number(here!.n));

		// A session that is old enough says too little to delete all this.
		await i.db.query(`UPDATE sessions SET created_at = now() - interval '16 minutes' WHERE account_id = $1`, id);
		await refused(b.accounts.deleteAccount({ email: ada.email }), Code.FailedPrecondition);
	});

	it('does not move to somebody who has another one', async () => {
		const { ada } = await i.opened();
		const { b, password } = await i.here();
		expect(await i.back(b, await begin(b, password), ada)).toBe('/account?problem=idp_taken');
		expect((await me(b)).keptBy).toBe('');
	});

	it('comes back with a new password', async () => {
		const { b, ada } = await i.moved();
		const other = i.browser();
		await signIn(ada.email, ada.password, other);
		const begin = async () => (await b.accounts.beginTakeBack({})).address;
		await refused(b.accounts.takeBack({ newPassword: password }), Code.NotFound);
		expect(await i.back(b, await begin(), i.person())).toBe('/account?problem=idp_somebody_else');
		expect(await i.back(b, await begin(), ada)).toBe('/account/take-back');
		expect(i.idp.wanted.idp_purpose).toBe('separate');
		expect((await b.accounts.getTakeBack({})).email).toBe(ada.email);
		// Until the password is there idp keeps it.
		await refused(b.accounts.takeBack({ newPassword: 'short' }), Code.InvalidArgument);
		expect((await me(b)).keptBy).toBe(label);

		await b.accounts.takeBack({ newPassword: password });
		expect(await me(b)).toMatchObject({ email: ada.email, keptBy: '', hasIdp: false, hasPassword: true });
		expect(await state(other)).toBe('Unauthenticated');
		await eventually(() => i.idp.events.compared.accounts).not.toContain(ada.sub);
		expect(await state(b)).toBe('in'); // it hangs on nothing there any more
		const before = asked(ada.email);
		await signIn(ada.email, password);
		expect(asked(ada.email)).toBe(before);
	});
});

describe('the work of a guest', () => {
	const ways: Record<string, (b: Browser) => Promise<unknown>> = {
		'a new account': async (b) => expect(await i.through(b, i.person(), '?signup=1')).toBe('/'),
		'one that they were asked about': async (b) => {
			await i.through(b, i.person());
			await b.accounts.joinAsNewcomer({});
		},
		'one whose password they type here': async (b) => {
			const { ada } = await i.opened();
			await signIn(ada.email, ada.password, b);
		},
		'one of here that they connect': async (b) => {
			const who = await i.account();
			await i.through(b, i.person());
			await b.accounts.linkNewcomer(who);
		}
	};
	it.each(Object.entries(ways))('goes along into %s', async (_, enter) => {
		const b = i.browser();
		await solve(b);
		await enter(b);
		expect(await solved(b)).toBe(false);
		await b.courses.adoptGuest({});
		expect(await solved(b)).toBe(true);
	});
});

describe('Google beside idp', () => {
	async function withGoogle(claims: { sub: string; email: string }) {
		const b = i.browser();
		const q = new URL(await b.follow('/auth/google/start?next=/account')).searchParams;
		const who = { ...claims, email_verified: true, hd: 'example.test', name: 'Gina' };
		const body = { claims: who, nonce: q.get('nonce'), challenge: q.get('code_challenge'), redirect: q.get('redirect_uri') };
		const { code } = (await (await fetch(inject('google') + '/issue', { method: 'POST', body: JSON.stringify(body) })).json()) as { code: string };
		return { b, page: await b.follow(`/auth/google/callback?state=${q.get('state')}&code=${code}`) };
	}
	const gina = (ada?: Person) => ({ sub: crypto.randomUUID(), email: ada?.email ?? newAddress() });

	it('stays a way into an account that moves, and idp has a say in it', async () => {
		const who = gina();
		const { b, page } = await withGoogle(who);
		expect(page).toBe('/account');
		const { id } = await me(b);
		// There is no password to move, so a sign-in of now has to do.
		const ada = i.person({ email: who.email });
		expect(await i.back(b, (await b.accounts.beginMove({})).address, ada)).toBe('/account?done=moved');
		const again = await withGoogle(who);
		expect(again.page).toBe('/account');
		expect(await me(again.b)).toMatchObject({ id, keptBy: label, hasGoogle: true });

		i.idp.events.turn(ada.sub, 'closed');
		await soon(() => state(again.b)).toBe('PermissionDenied');
		expect((await withGoogle(who)).page).toBe('/login?problem=google_idp_says_no');
	});

	it('does not give away by its address what idp keeps', async () => {
		const { ada } = await i.opened();
		expect((await withGoogle(gina(ada))).page).toBe('/login?problem=google_kept');
	});
});
