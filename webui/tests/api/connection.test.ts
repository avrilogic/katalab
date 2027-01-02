// The connection with idp by one line (docu/architecture.md, "Connected by one line"):
// an admin makes it, it is remembered, and KataLab goes on when idp is silent or given
// up. What idp then does with accounts is tested in kept.test.ts.
import { Code } from '@connectrpc/connect';
import { afterEach, describe, expect, it } from 'vitest';
import { ConnectionState, LineFrom, Opening } from '../../src/lib/gen/katalab/v1/account_pb.js';
import { newAddress, refused, signedIn } from './client.js';
import { approve, client, newLine } from './idp.js';
import { eventually, Installation, me, soon, state } from './installation.js';
import { command, createAdmin } from './service.js';

let i: Installation;
afterEach(() => i?.close());

const connection = async () => (await i.admin.accounts.getConnection({})).connection!;

describe('the line', () => {
	it('is pasted by an admin, and remembered', async () => {
		i = await Installation.start(() => ({ KATALAB_IDP: '' }));
		const { password } = i.first;
		const learner = await i.here();
		await refused(learner.b.accounts.getConnection({}), Code.PermissionDenied);
		expect(await i.admin.accounts.getConnection({})).toMatchObject({ lineFrom: LineFrom.PAGE, connection: { state: ConnectionState.OFF } });
		expect(await i.browser().site.getSite({})).toMatchObject({ idp: '', idpAddress: '' });
		expect(await i.browser().follow('/auth/idp/start')).toBe('/login?problem=idp_failed');
		await refused(i.admin.accounts.beginMove({ password }), Code.FailedPrecondition);
		const line = newLine(i.idp.issuer);
		await refused(i.admin.accounts.connectWithLine({ line, password: 'wrong' }), Code.InvalidArgument);
		await refused(i.admin.accounts.connectWithLine({ line: 'nonsense', password }), Code.InvalidArgument);
		await refused(learner.b.accounts.connectWithLine({ line, password: learner.password }), Code.PermissionDenied);

		// Without a key it asks, and an administrator there says yes.
		const asks = (await i.admin.accounts.connectWithLine({ line: i.idp.issuer, password })).connection!;
		expect(asks).toMatchObject({ state: ConnectionState.ASKING, code: expect.stringMatching(/^[A-Z]{4}-[A-Z]{4}$/) });
		await approve(asks.link);
		await eventually(connection).toMatchObject({ state: ConnectionState.CONNECTED });
		expect(await i.browser().site.getSite({})).toMatchObject({ idpAddress: i.idp.issuer, idp: new URL(i.idp.issuer).host });
		const { b } = await i.opened();

		await i.stop();
		await i.start();
		await eventually(connection).toMatchObject({ state: ConnectionState.CONNECTED });
		expect(await state(b)).toBe('in');

		// Another secret key must not look like no connection: idp would be asked again, or
		// nobody would know whose accounts it keeps.
		await i.stop();
		const settings = { ...i.settings, KATALAB_SECRET_KEY: 'another secret key, long enough too' };
		expect(() => command(['serve'], settings, i.port)).toThrow('KATALAB_SECRET_KEY');
	});

	it('takes over from a client that was set up by hand', async () => {
		i = await Installation.start((idp) => ({
			KATALAB_IDP: '',
			KATALAB_IDP_ISSUER: idp.issuer,
			KATALAB_IDP_CLIENT_ID: client.id,
			KATALAB_IDP_CLIENT_SECRET: client.secret,
			KATALAB_IDP_LABEL: 'My ID'
		}));
		expect((await i.admin.accounts.getConnection({})).lineFrom).toBe(LineFrom.SETTINGS);
		expect(await i.admin.site.getSite({})).toMatchObject({ idp: 'My ID', idpAddress: '' });
		// How somebody connects an account with such a client: idp.test.ts.
		const { email } = await i.account();
		const ada = i.person();
		await i.db.query('UPDATE accounts SET idp_issuer = $1, idp_sub = $2 WHERE email = $3', i.idp.issuer, ada.sub, email);
		const byHand = i.browser();
		expect(await i.through(byHand, ada, '?next=/dsa')).toBe('/dsa');

		await i.stop();
		Object.assign(i.settings, { KATALAB_IDP: newLine(i.idp.issuer), KATALAB_IDP_ISSUER: '', KATALAB_IDP_CLIENT_ID: '', KATALAB_IDP_CLIENT_SECRET: '' });
		await i.start();
		// Nobody is signed out, and it is the same idp and the same person.
		await eventually(() => state(byHand)).toBe('in');
		const byLine = i.browser();
		expect(await i.through(byLine, ada, '?next=/dsa')).toBe('/dsa');
		expect(await me(byLine)).toMatchObject({ email, keptBy: '' });
		// And now idp has a say in the older session, too.
		i.idp.events.turn(ada.sub, 'closed');
		await soon(() => state(byHand)).toBe('PermissionDenied');
	});

	it('opens no accounts where nobody can register', async () => {
		i = await Installation.start(() => ({ KATALAB_REGISTRATION: 'false', KATALAB_TRUST_PROXY: 'false' }));
		const who = await i.account();
		const [b, ada] = [i.browser(), i.person()];
		expect(await i.through(b, ada, '?signup=1&next=/dsa')).toBe('/welcome');
		expect((await b.accounts.getNewcomer({})).opening).toBe(Opening.CLOSED);
		await refused(b.accounts.joinAsNewcomer({}), Code.FailedPrecondition);
		// Connected is not kept: it is still the account of here.
		expect(await b.accounts.linkNewcomer(who)).toMatchObject({ next: '/dsa', account: { email: who.email, hasIdp: true, keptBy: '' } });
		// Without a proxy before it nobody can claim to come from elsewhere.
		await refused(i.browser().accounts.signIn({ email: newAddress(), password: 'wrong' }), Code.Unauthenticated);
		expect(i.idp.typed.at(-1)?.client_ip).toBe('127.0.0.1');
	});
});

describe('KataLab', () => {
	it('goes on while idp is silent, for a time and with less', async () => {
		i = await Installation.start();
		const [{ b: admin, ada }, here] = [await i.moved(true), await i.here(true)];

		await i.silence(20);
		const { account, silent } = await admin.accounts.getMe({});
		expect(account?.isAdmin).toBe(true);
		expect(silent).not.toBe('');
		await admin.courses.listCourses({});
		await refused(admin.accounts.listAccounts({}), Code.Unavailable);
		await refused(admin.practice.getPracticeSettings({}), Code.Unavailable);
		await refused(admin.tutorAdmin.getTutorAdmin({}), Code.Unavailable);
		await admin.accounts.getConnection({}); // that is when somebody looks
		await refused(admin.accounts.beginTakeBack({}), Code.Unavailable);
		await here.b.accounts.listAccounts({});
		expect((await here.b.accounts.getMe({})).silent).toBe('');
		// Wrong is wrong, and nobody hears who keeps what.
		const words = new Set<string>();
		for (const email of [ada.email, here.email, newAddress()]) {
			words.add(await refused(i.browser().accounts.signIn({ email, password: 'wrong' }), Code.Unauthenticated));
		}
		expect(words.size).toBe(1);
		await signedIn(here, i.url);
		expect(await i.browser().follow('/auth/idp/start')).toBe('/login?problem=idp_offline');

		await i.silence(25 * 60);
		expect(await state(admin)).toBe('Unavailable');
		await here.b.accounts.listAccounts({});

		i.idp.down = false;
		await eventually(() => state(admin)).toBe('in');
		await admin.accounts.listAccounts({});
	});

	it('can be used without idp, and take its accounts back', async () => {
		i = await Installation.start();
		const [{ b, ada }, twin, dora] = [await i.moved(), await i.opened(), await i.connected(true)];
		const { email: taken } = await i.account();
		const byIdp = i.browser(); // dora.b has her password, this one comes from idp
		await i.through(byIdp, dora.eve);
		expect((await me(byIdp)).email).toBe(dora.email);
		i.idp.events.rename(twin.ada.sub, 'Twin', taken);
		await soon(async () => (await me(twin.b)).email).toBe(taken);
		i.idp.down = true;

		const rescue = createAdmin(i.settings, '--for', '24h');
		const [lasts] = await i.db.query('SELECT extract(epoch FROM ends_at - created_at)::int AS seconds FROM accounts WHERE email = $1', rescue.email);
		expect(Number(lasts!.seconds)).toBe(24 * 60 * 60);
		const admin = await signedIn(rescue, i.url);
		expect((await me(admin)).endsAt).toBeDefined();
		await admin.accounts.listAccounts({});
		await refused(admin.accounts.beginMove({ password: rescue.password }), Code.FailedPrecondition);
		await refused(admin.accounts.beginLink({ password: rescue.password }), Code.FailedPrecondition);

		const said = command(['take-accounts-back'], i.settings).split(/\r?\n/);
		const password = said.find((l) => l.startsWith(`${ada.email}: `))?.split(': ')[1];
		expect(said).toContain(`${taken}: left alone, for another account here has this address`);
		expect(said.filter((l) => l.includes('@'))).toHaveLength(2);
		expect(said.some((l) => l.startsWith('1 accounts are kept here again'))).toBe(true);
		await i.stop();
		i.settings.KATALAB_IDP = '';
		await i.start();
		expect((await b.site.getSite({})).idp).toBe('');
		// Whoever was only connected has their password, and idp has no say any more.
		await dora.b.accounts.listAccounts({});
		expect(await state(byIdp)).toBe('Unauthenticated');
		expect(await state(b)).toBe('Unauthenticated');
		await b.accounts.signIn({ email: ada.email, password });
		expect(await me(b)).toMatchObject({ keptBy: '', hasPassword: true });

		await i.db.query('UPDATE accounts SET ends_at = now() WHERE ends_at IS NOT NULL');
		expect(await state(admin)).toBe('Unauthenticated');
		await refused(i.browser().accounts.signIn(rescue), Code.Unauthenticated);
	});
});
