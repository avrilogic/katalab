// Whoever is gone at idp for good is gone here, too, and nothing of them stays
// (docu/architecture.md, "Gone at idp").
import { Code } from '@connectrpc/connect';
import { afterAll, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import { ReportKind } from '../../src/lib/gen/katalab/v1/report_pb.js';
import { comesTo, mailTo, refused, signedIn, tokenIn, type Browser } from './client.js';
import type { Person } from './idp.js';
import { eventually, Installation, me, soon, state } from './installation.js';
import { answer, startPostgate } from './postgate.js';
import { createAdmin } from './service.js';

const password = 'a long enough password';

let i: Installation, postgate: Awaited<ReturnType<typeof startPostgate>>;

beforeAll(async () => {
	postgate = await startPostgate();
	i = await Installation.start(() => ({ KATALAB_POSTGATE_URL: postgate.url, KATALAB_POSTGATE_KEY: 'pgk_test' }));
});
afterAll(async () => {
	await i?.close();
	postgate?.stop();
});
// Each test begins a day on which nobody has gone yet.
beforeEach(() => i.db.query('DELETE FROM accounts_gone'));

const gone = (sub: string) => i.idp.events.turn(sub, 'gone');
/** The accounts as admins see them, by address. */
async function accounts() {
	const list = (await i.admin.accounts.listAccounts({})).accounts;
	return new Map(list.map((a) => [a.email, a]));
}

describe('an account', () => {
	it('goes, unless it has a way in of its own', async () => {
		const [{ ada }, eve] = [await i.opened(), await i.connected()];
		gone(ada.sub);
		gone(eve.eve.sub);
		await eventually(async () => {
			const all = await accounts();
			return [all.has(ada.email), all.get(eve.email)?.hasIdp];
		}).toEqual([false, false]);
		expect(await state(eve.b)).toBe('in');
		await signedIn(eve, i.url);
	});

	it('waits for an admin if it is the sixth within a day', async () => {
		const many: Person[] = [];
		for (let n = 0; n < 7; n++) many.push((await i.opened()).ada);
		const { b: learner, email: stays } = await i.here();
		for (const { sub } of many) gone(sub);
		const waiting = async () => {
			const all = await accounts();
			const left = many.flatMap(({ email }) => all.get(email) ?? []);
			return left.map((a) => ({ id: a.id, held: a.heldAt !== undefined }));
		};
		await eventually(waiting).toMatchObject([{ held: true }, { held: true }]);
		// Admins hear of it once.
		const { entries } = await i.admin.notifications.listNotifications({});
		expect(entries.filter((e) => e.kind === 'leaving')).toMatchObject([{ title: 'Accounts wait for your yes' }]);

		const ids = (await waiting()).map((a) => a.id);
		await refused(learner.accounts.deleteGoneAccounts({ ids }), Code.PermissionDenied);
		// What does not wait does not go.
		await i.admin.accounts.deleteGoneAccounts({ ids: [...ids, (await accounts()).get(stays)!.id] });
		expect(await waiting()).toEqual([]);
		expect((await accounts()).has(stays)).toBe(true);
		const subs = new Set(many.map((p) => p.sub));
		await eventually(() => i.idp.events.compared.accounts.filter((sub) => subs.has(sub))).toEqual([]);
	});

	it.each(['idp says it again', 'an admin says yes'])('that waits is kept with a password of its own, whether %s', async (then) => {
		const { b, ada } = await i.opened();
		const { id } = await me(b);
		// idp alone opens it, and it waits already.
		await i.db.query(`UPDATE accounts SET kept_by = '', held_at = now() WHERE id = $1`, id);
		const anywhere = i.browser();
		await anywhere.accounts.requestPassword({ email: ada.email });
		await anywhere.accounts.resetPassword({ token: tokenIn(await mailTo(ada.email)), newPassword: password });
		if (then === 'idp says it again') {
			gone(ada.sub);
			await eventually(async () => (await accounts()).get(ada.email)?.heldAt).toBeUndefined();
		}
		await i.admin.accounts.deleteGoneAccounts({ ids: [id] });
		const kept = (await accounts()).get(ada.email);
		expect(kept).toMatchObject({ id, hasIdp: false, hasPassword: true });
		expect(kept?.heldAt).toBeUndefined();
		await signedIn({ email: ada.email, password }, i.url);
	});
});

// A row of hers in each table that knows accounts. One that comes new needs a line here.
const theirs = [
	`INSERT INTO works SELECT id, 'dsa/x', 'code of ' || name, 1, now() FROM accounts WHERE id = $1`,
	`WITH p AS (INSERT INTO tutor_providers VALUES (gen_random_uuid(), 'P', 'openai', '', '', true) RETURNING id)
		INSERT INTO tutor_agreements SELECT a.id, p.id, now() FROM p, accounts a WHERE a.id = $1`,
	`INSERT INTO tutor_blocked VALUES ($1)`,
	`INSERT INTO tutor_messages SELECT gen_random_uuid(), id, 'dsa/x', 'I am ' || name, false, false, false, now() FROM accounts WHERE id = $1`,
	`INSERT INTO practice_actions VALUES ($1, now(), 'dsa/x', 'hint')`,
	`INSERT INTO practice_profiles VALUES ($1, '{}', 20, 'go', true, 1)`,
	`INSERT INTO practice_days SELECT id, now(), '[]', 1, 'A list for ' || name, 1 FROM accounts WHERE id = $1`,
	`INSERT INTO notification_ways VALUES ($1, 'quiet', '{}')`,
	`INSERT INTO notifications SELECT gen_random_uuid(), id, 'answers', 'answer 1', 'Answered', 'Dear ' || name, '/', now(), true, NULL, false FROM accounts WHERE id = $1`,
	// One mail is sent, and one waits.
	`INSERT INTO mails SELECT gen_random_uuid(), NULL, 'answer 1 ' || id, 0, now(), now() + interval '1 day', now(), id FROM accounts WHERE id = $1`,
	`INSERT INTO mails SELECT gen_random_uuid(), jsonb_build_object('to', email, 'subject', 'Dear ' || name, 'text', '-', 'html', '-'),
		'answer 2 ' || id, 0, now() + interval '1 hour', now() + interval '1 day', NULL, id FROM accounts WHERE id = $1`,
	// A link that she has not used, and one from before she had another address.
	`INSERT INTO mail_links SELECT sha256(id::text::bytea), 'register', email, name, '', now() + interval '1 hour' FROM accounts WHERE id = $1`,
	`INSERT INTO mail_links SELECT sha256(google_sub::bytea), 'google_undo', 'old.' || email, '', '', now() + interval '1 hour', google_sub, '', '', id
		FROM accounts WHERE id = $1`,
	// On her way to idp, and another browser, in which she was asked and never answered.
	`INSERT INTO idp_ways SELECT sha256(id::text::bytea), 'move', id, NULL, '/', '{}', NULL, now() + interval '1 hour' FROM accounts WHERE id = $1`,
	`INSERT INTO idp_ways SELECT sha256(email::bytea), 'sign-in', NULL, NULL, '/', '{}',
		jsonb_build_object('issuer', idp_issuer, 'sub', idp_sub, 'email', email, 'name', name), now() + interval '1 hour' FROM accounts WHERE id = $1`
];

/** The tables with a row that says one of these words, and how many they have. */
async function tables(words: string[]) {
	const names = await i.db.query('SELECT table_name AS name FROM information_schema.tables WHERE table_schema = current_schema()');
	const found: Record<string, number> = {};
	for (const { name } of names) {
		const [row] = await i.db.query(`SELECT count(*) AS n FROM "${name}" r WHERE r::text ILIKE ANY ($1::text[])`, `{${words.map((w) => `%${w}%`)}}`);
		if (row!.n !== '0') found[name!] = Number(row!.n);
	}
	return found;
}

describe('nothing is left of somebody', () => {
	const ways: Record<string, (b: Browser, email: string, sub: string) => Promise<unknown> | void> = {
		'who is gone at idp': (_, __, sub) => gone(sub),
		'who deletes the account themselves': (b, email) => b.accounts.deleteAccount({ email })
	};
	it.each(Object.entries(ways))('%s', async (_, leave) => {
		const word = `qvx${crypto.randomUUID().slice(0, 8)}`;
		const { b, ada } = await i.opened({ sub: `sub-${word}`, name: `Zyx ${word}`, email: `zyx-${word}@example.test` });
		const { id } = await me(b);
		const { number } = await b.reports.submitReport({ requestId: crypto.randomUUID(), kind: ReportKind.BUG, title: 'A bug', text: 'Here' });
		await i.db.query('UPDATE accounts SET google_sub = $2 WHERE id = $1', id, `google-${word}`);
		for (const sql of theirs) await i.db.query(sql, id);
		const question = crypto.randomUUID();
		await i.db.query(`INSERT INTO tutor_usage VALUES ($1, $2, 'question', 'm', 7, false, now())`, question, id);
		// Somebody else keeps what is theirs, the mail as well.
		const bob = await i.account();
		await i.db.query(
			`INSERT INTO mails SELECT gen_random_uuid(), jsonb_build_object('to', email, 'subject', 'Dear Bob', 'text', '-', 'html', '-'),
				NULL, 0, now() + interval '1 hour', now() + interval '1 day', NULL, id FROM accounts WHERE email = $1`,
			bob.email
		);

		const hers = [word, id];
		const before = await tables(hers);
		const knows = await i.db.query(`SELECT DISTINCT conrelid::regclass::text AS name FROM pg_constraint WHERE confrelid = 'accounts'::regclass AND contype = 'f'`);
		expect(Object.keys(before), 'each table that knows accounts has a row of hers').toEqual(expect.arrayContaining(knows.map((r) => r.name)));
		expect(knows.length).toBeGreaterThanOrEqual(10);
		expect(before).toMatchObject({ accounts: 1, mail_links: 2, mails: 2, idp_ways: 2 });

		await leave(b, ada.email, ada.sub);
		await eventually(() => tables(hers)).toEqual({});
		// What her questions have cost stays, without her.
		expect(await i.db.query('SELECT cost, account_id FROM tutor_usage WHERE id = $1', question)).toEqual([{ cost: '7', account_id: null }]);

		// Once more, and an answer that was under way meanwhile. KataLab asks for those, and
		// looks for mails that are due, when it starts.
		gone(ada.sub);
		await answer(postgate.url, number, `Dear ${ada.name}`);
		const cursor = async () => Number((await i.db.query('SELECT cursor FROM report_feed'))[0]!.cursor);
		const read = await cursor();
		await i.stop();
		await i.db.query('UPDATE mails SET next_at = now() WHERE done_at IS NULL');
		await i.start();
		await eventually(cursor).toBeGreaterThan(read);
		await comesTo(bob.email).toMatchObject({ Subject: 'Dear Bob' });
		expect(await tables(hers)).toEqual({});
		await expect(mailTo(ada.email)).rejects.toThrow('no mail');
	});
});

// It takes the rights of everybody else, so it is the last one.
describe('the last admin', () => {
	it('stays until there is another one', async () => {
		const { b, ada } = await i.moved(true);
		const { id } = await me(b);
		await i.db.query('UPDATE accounts SET is_admin = false WHERE id <> $1', id);
		const there = async () => (await i.db.query('SELECT id FROM accounts WHERE id = $1', id)).length;
		gone(ada.sub);
		await soon(() => state(b)).toBe('Unauthenticated');
		await new Promise((done) => setTimeout(done, 300));
		expect(await there()).toBe(1);
		createAdmin(i.settings);
		await eventually(there).toBe(0); // KataLab tries again by itself
	});
});
