// What KataLab tells people by itself (docu/notifications.md): everybody hears of what
// is for them, once, also if two programs want to tell it; and every letter says what it
// is for. What somebody can choose, and how that is called, is in notifications.test.ts,
// the budget of the tutor in tutor.test.ts.
import { afterAll, beforeAll, describe, expect, inject, it } from 'vitest';
import { MailWay } from '../../src/lib/gen/katalab/v1/notification_pb.js';
import { ReportKind } from '../../src/lib/gen/katalab/v1/report_pb.js';
import { codeIn, comesTo, newAddress, newestTo, newPerson, type Browser } from './client.js';
import { eventually, Installation } from './installation.js';
import { answer, startPostgate } from './postgate.js';
import { startService } from './service.js';

let i: Installation, postgate: Awaited<ReturnType<typeof startPostgate>>;

beforeAll(async () => {
	postgate = await startPostgate();
	i = await Installation.start(() => ({ KATALAB_POSTGATE_URL: postgate.url, KATALAB_POSTGATE_KEY: 'pgk_test' }));
});
afterAll(async () => {
	await i?.close();
	postgate?.stop();
});

/** What the mails to this address are about, the oldest first. */
async function mailsTo(email: string) {
	const res = await fetch(`${inject('mailbox')}/api/v1/search?query=${encodeURIComponent(`to:"${email}"`)}`);
	return ((await res.json()) as { messages: { Subject: string }[] }).messages.map((m) => m.Subject).reverse();
}
/** No mail waits any more. */
const allSent = () => eventually(async () => (await i.db.query('SELECT id FROM mails WHERE done_at IS NULL')).length).toBe(0);
const titles = async (b: Browser) => (await b.notifications.listNotifications({})).entries.map((e) => e.title);

describe('somebody hears', () => {
	it('of a new account as an admin, at the bell only', async () => {
		const { b } = await i.opened();
		await eventually(() => titles(i.admin)).toEqual(['Somebody made an account']);
		expect(await titles(b)).toEqual([]);
		await allSent();
		expect(await mailsTo(i.first.email)).toEqual([]);
	});

	it('that Google opens their account, and has one letter about it', async () => {
		const { b, email } = await i.here();
		expect((await i.withGoogle({ sub: crypto.randomUUID(), email })).page).toBe('/account');
		expect(await titles(b)).toEqual(['Google opens your account']);
		await allSent();
		expect(await mailsTo(email)).toEqual(['Google is connected with your KataLab account']);
	});

	it('of an answer once, at once or with the mail of the day', async () => {
		const { b, email } = await i.here();
		const { number } = await b.reports.submitReport({ requestId: crypto.randomUUID(), kind: ReportKind.BUG, title: 'A bug', text: 'Here' });
		const title = `Your report #${number} was answered`;
		const cursor = async () => (await i.db.query('SELECT cursor FROM report_feed'))[0]!.cursor!;
		/** KataLab asks for answers when it starts, and then every 20 seconds. */
		const reads = async (from: string) => {
			await i.stop();
			await i.db.query('UPDATE report_feed SET cursor = $1', from);
			await i.start();
			await eventually(cursor).not.toBe(from);
			await allSent();
		};
		const before = await cursor();
		await answer(postgate.url, number, 'Fixed.\n\nThank you <3');
		await reads(before);
		await comesTo(email).toMatchObject({ Subject: title, Text: expect.stringContaining('Thank you <3') });
		await reads(before); // the same answer again, as after a crash
		expect(await titles(b)).toEqual([title]);
		expect(await mailsTo(email)).toEqual([title]);

		await b.notifications.chooseWay({ kind: 'answers', listed: true, mail: MailWay.DAILY });
		await answer(postgate.url, number, 'And once more');
		await reads(await cursor());
		expect(await titles(b)).toEqual([title, title]);
		expect(await mailsTo(email)).toEqual([title]);
		// Its hour strikes, and two programs look at the same time. The second one knows
		// nothing of idp, which would take it for a copy.
		await i.stop();
		await i.db.query(`UPDATE notifications SET at = now() - interval '2 days' WHERE daily`);
		const [second] = await Promise.all([startService({ ...i.settings, KATALAB_IDP: '', KATALAB_SECRET_KEY: '' }), i.start()]);
		try {
			await comesTo(email).toMatchObject({ Subject: title, Text: expect.stringContaining('And once more') });
			await eventually(async () => (await i.db.query('SELECT id FROM notifications WHERE daily')).length).toBe(0);
			await allSent();
		} finally {
			await second.stop();
		}
		expect(await mailsTo(email)).toEqual([title, title]);
	});
});

describe('a letter', () => {
	const google = (email: string, hosted: boolean) => i.withGoogle({ sub: crypto.randomUUID(), email, hosted });
	const forgotten = (email: string) => i.browser().accounts.requestPassword({ email });
	const register = (email: string) => i.browser().accounts.register({ name: 'X', email, password: 'a long enough password' });
	/** What each is about: what leads to it, and the link that it brings, or a code. */
	const letters: Record<string, () => Promise<{ to: string; link?: string }>> = {
		'an address to confirm': async () => {
			const to = newAddress();
			await register(to);
			return { to, link: `${i.url}/confirm#` };
		},
		'an account that is there already': async () => {
			const { email: to } = await i.account();
			await register(to);
			return { to, link: `${i.url}/login` };
		},
		'a new password': async () => {
			const { email: to } = await i.account();
			await forgotten(to);
			return { to, link: `${i.url}/password#` };
		},
		'a password that idp keeps': async () => {
			const { ada } = await i.opened();
			await forgotten(ada.email);
			return { to: ada.email, link: i.idp.issuer };
		},
		'no account': async () => {
			const to = newAddress();
			await forgotten(to);
			return { to, link: i.url };
		},
		'an account at Google': async () => {
			const to = newAddress();
			await google(to, false);
			return { to };
		},
		'an account at a provider that is set up by hand': async () => {
			const { browser: b, email: to } = await newPerson(); // the KataLab of all tests has one
			const q = new URL(await b.follow('/auth/idp/connect')).searchParams;
			const body = { claims: { sub: crypto.randomUUID() }, nonce: q.get('nonce'), challenge: q.get('code_challenge'), redirect: q.get('redirect_uri') };
			const { code } = (await (await fetch(inject('idp') + '/issue', { method: 'POST', body: JSON.stringify(body) })).json()) as { code: string };
			expect(await b.follow(`/auth/idp/callback?state=${q.get('state')}&code=${code}&iss=${encodeURIComponent(inject('idp'))}`)).toBe('/idp');
			return { to };
		},
		'Google, which opens an account now': async () => {
			const { email: to } = await i.account();
			await google(to, true);
			return { to, link: `${i.url}/google/undo#` };
		}
	};
	const seen = new Set<string>();
	it.each(Object.entries(letters))('about %s says what it is for, and brings what it has to', async (_, send) => {
		const { to, link } = await send();
		const { Text, HTML } = await newestTo(to);
		const brings = link ? (Text.match(/https?:\S+/g) ?? []).find((l) => l.startsWith(link)) : codeIn(Text.replaceAll('\r', ''));
		expect(brings, Text).toBeTruthy();
		for (const part of [Text, HTML]) {
			expect(part).toContain(brings);
			expect(part).toContain('Was it not you?');
		}
		const words = Text.replaceAll(brings!, '');
		expect(seen).not.toContain(words);
		seen.add(words);
	});
});
