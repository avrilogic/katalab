// KataLab with a schema of its own and an idp beside it, for the tests of accounts that
// idp keeps.
import { Code, ConnectError } from '@connectrpc/connect';
import { expect, inject, vi } from 'vitest';
import { Browser, newAddress, signedIn } from './client.js';
import { ownSchema } from './database.js';
import { newLine, startIdp, visit, type Difference, type Idp, type Person } from './idp.js';
import { seal, unseal } from './seal.js';
import { createAdmin, freePort, secretKey, startService, type Service, type Settings } from './service.js';

export type Schema = Awaited<ReturnType<typeof ownSchema>>;

export class Installation {
	/** An admin whose account is kept here. */
	first = { email: '', password: '' };
	admin!: Browser;
	private service?: Service;

	private constructor(
		readonly idp: Idp,
		readonly db: Schema,
		readonly port: number,
		readonly settings: Settings
	) {}

	static async start(more: (idp: Idp) => Settings = () => ({})): Promise<Installation> {
		const [idp, db] = [await startIdp(), await ownSchema()];
		const settings = {
			KATALAB_DATABASE_URL: db.url,
			KATALAB_IDP: newLine(idp.issuer),
			KATALAB_GOOGLE_ISSUER: inject('google'),
			KATALAB_GOOGLE_CLIENT_ID: 'test-client',
			KATALAB_GOOGLE_CLIENT_SECRET: 'test-secret',
			...more(idp)
		};
		const i = new Installation(idp, db, await freePort(), settings);
		try {
			i.first = createAdmin(settings);
			await i.start();
			i.admin = await signedIn(i.first, i.url);
		} catch (err) {
			await i.close();
			throw err;
		}
		return i;
	}

	get url() {
		return `http://127.0.0.1:${this.port}`;
	}

	/** Also again, like a new version: where the old one ran, or idp would take it for a copy. */
	async start() {
		const { events } = this.idp;
		const before = events.comparisons;
		this.service = await startService(this.settings, this.port);
		if (!this.settings.KATALAB_IDP) return;
		await vi.waitFor(
			async () => {
				expect((await this.browser().site.getSite({})).idpAddress).toBe(this.idp.issuer);
				if (!this.idp.down) expect(events.comparisons).toBeGreaterThan(before);
			},
			{ timeout: 10_000 }
		);
	}

	async stop() {
		await this.service?.stop();
		this.service = undefined;
	}

	async close() {
		await this.stop();
		this.idp.stop();
		await this.db.drop();
	}

	/** As if idp had not been heard for so many minutes, and were not heard now. */
	async silence(minutes: number) {
		await this.stop();
		this.idp.down = true;
		const [row] = await this.db.query(`SELECT encode(value, 'hex') AS value FROM idp_state WHERE name = 'watch'`);
		const kept = JSON.parse(unseal(secretKey, 'watch', Buffer.from(row!.value!, 'hex'))) as { fresh_at: number };
		expect(kept.fresh_at).toBeGreaterThan(0);
		kept.fresh_at = Math.floor(Date.now() / 1000) - minutes * 60;
		const value = seal(secretKey, 'watch', JSON.stringify(kept)).toString('hex');
		await this.db.query(`UPDATE idp_state SET value = decode($1, 'hex') WHERE name = 'watch'`, value);
		await this.start();
	}

	browser() {
		return new Browser(this.url);
	}

	/** An account that is kept here. */
	async account(isAdmin = false, email = newAddress()) {
		const { password } = await this.admin.accounts.createAccount({ email, name: 'Here', isAdmin });
		return { email, password };
	}

	/** The same, signed in. */
	async here(isAdmin = false) {
		const who = await this.account(isAdmin);
		return { b: await signedIn(who, this.url), ...who };
	}

	/** Somebody with an account at idp. */
	person(more: Partial<Person> = {}): Person {
		const sub = crypto.randomUUID();
		const one = { sub, email: `there-${sub}@example.test`, name: 'There', password: `password of ${sub}`, ...more };
		this.idp.people.push(one);
		return one;
	}

	/** Goes to idp, signs in there as this person, and returns where KataLab sends the browser. */
	async back(b: Browser, address: string, as: Person, difference?: Difference) {
		return b.follow(await visit(address, as, difference));
	}

	/** The button "with idp". */
	async through(b: Browser, as: Person, query = '', difference?: Difference) {
		return this.back(b, await b.follow('/auth/idp/start' + query), as, difference);
	}

	/** The button "with Google" in a new browser, and where that ends. Google hosts the address, or only knows it. */
	async withGoogle({ hosted = true, ...who }: { sub: string; email: string; hosted?: boolean }) {
		const b = this.browser();
		const q = new URL(await b.follow('/auth/google/start?next=/account')).searchParams;
		const claims = { ...who, email_verified: true, name: 'Gina', ...(hosted && { hd: 'example.test' }) };
		const body = { claims, nonce: q.get('nonce'), challenge: q.get('code_challenge'), redirect: q.get('redirect_uri') };
		const { code } = (await (await fetch(inject('google') + '/issue', { method: 'POST', body: JSON.stringify(body) })).json()) as { code: string };
		return { b, page: await b.follow(`/auth/google/callback?state=${q.get('state')}&code=${code}`) };
	}

	/** Comes from idp for a new account, which idp keeps. */
	async opened(more: Partial<Person> = {}) {
		const [b, ada] = [this.browser(), this.person(more)];
		expect(await this.through(b, ada, '?signup=1&next=/account')).toBe('/account');
		return { b, ada };
	}

	/** Had an account here, and lets idp keep it from now on. */
	async moved(isAdmin = false) {
		const { b, email, password } = await this.here(isAdmin);
		const ada = this.person({ email });
		expect(await this.back(b, (await b.accounts.beginMove({ password })).address, ada)).toBe('/account?done=moved');
		return { b, ada, password };
	}

	/** Has an account here, and comes in with idp, too. */
	async connected(isAdmin = false) {
		const { b, email, password } = await this.here(isAdmin);
		const eve = this.person();
		expect(await this.back(b, (await b.accounts.beginLink({ password })).address, eve)).toBe('/account?done=connected');
		return { b, eve, email, password };
	}
}

export const me = async (b: Browser) => (await b.accounts.getMe({})).account!;

/** Whether somebody is signed in, or why not. */
export const state = (b: Browser) =>
	b.accounts.getMe({}).then(
		() => 'in',
		(err) => Code[ConnectError.from(err).code]
	);

/** What idp says counts here within two seconds. */
export const soon = <T>(what: () => Promise<T> | T) => expect.poll(what, { timeout: 2000, interval: 50 });
/** That something happens at all. */
export const eventually = <T>(what: () => Promise<T> | T) => expect.poll(what, { timeout: 10_000, interval: 100 });
