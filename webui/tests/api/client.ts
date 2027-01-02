import { Code, ConnectError, createClient } from '@connectrpc/connect';
import { createConnectTransport } from '@connectrpc/connect-web';
import { expect, inject } from 'vitest';
import { AccountService } from '../../src/lib/gen/katalab/v1/account_pb.js';
import { CourseService } from '../../src/lib/gen/katalab/v1/course_pb.js';
import { LiveService } from '../../src/lib/gen/katalab/v1/live_pb.js';
import { MailService } from '../../src/lib/gen/katalab/v1/mail_pb.js';
import { NotificationService } from '../../src/lib/gen/katalab/v1/notification_pb.js';
import { PracticeService } from '../../src/lib/gen/katalab/v1/practice_pb.js';
import { ReportService } from '../../src/lib/gen/katalab/v1/report_pb.js';
import { SiteService } from '../../src/lib/gen/katalab/v1/site_pb.js';
import { RunService } from '../../src/lib/gen/katalab/v1/run_pb.js';
import { TutorAdminService, TutorProviderKind, TutorService } from '../../src/lib/gen/katalab/v1/tutor_pb.js';

/** Which service it opens: that of all tests, or one of its own (service.ts). */
class Tab {
	constructor(readonly url = inject('url')) {}
}

/** A browser of its own: the services sharing one cookie jar. */
export class Browser extends Tab {
	private jar = new Map<string, string>();
	/** Where it comes from; limits count per address. */
	address = `10.${[0, 0, 0].map(() => Math.floor(Math.random() * 256)).join('.')}`;
	/** The Set-Cookie header of the last answer that had one. */
	setCookie = '';
	/** Headers a browser would add. */
	headers: Record<string, string> = {};

	get cookie() {
		return [...this.jar].map(([k, v]) => `${k}=${v}`).join('; ');
	}
	set cookie(all: string) {
		this.jar = new Map(all.split('; ').filter(Boolean).map((c) => c.split('=', 2) as [string, string]));
	}

	private keep(res: Response) {
		for (const set of res.headers.getSetCookie()) {
			this.setCookie = set;
			const [name, value] = set.split(';')[0]!.split('=', 2) as [string, string];
			if (/Max-Age=(0|-)/.test(set)) this.jar.delete(name);
			else this.jar.set(name, value);
		}
	}

	/** Opens a page that answers with a redirect, and returns where to. */
	async follow(path: string): Promise<string> {
		const res = await fetch(this.url + path, {
			redirect: 'manual',
			headers: { Cookie: this.cookie, 'X-Forwarded-For': this.address }
		});
		this.keep(res);
		expect(res.status).toBe(303);
		return res.headers.get('location')!;
	}

	private transport = createConnectTransport({
		baseUrl: this.url,
		fetch: async (input, init) => {
			const headers = new Headers(init?.headers);
			headers.set('X-Forwarded-For', this.address);
			if (this.cookie) headers.set('Cookie', this.cookie);
			for (const [k, v] of Object.entries(this.headers)) headers.set(k, v);
			const res = await fetch(input, { ...init, headers });
			this.keep(res);
			return res;
		}
	});
	accounts = createClient(AccountService, this.transport);
	courses = createClient(CourseService, this.transport);
	site = createClient(SiteService, this.transport);
	runs = createClient(RunService, this.transport);
	live = createClient(LiveService, this.transport);
	practice = createClient(PracticeService, this.transport);
	mail = createClient(MailService, this.transport);
	notifications = createClient(NotificationService, this.transport);
	reports = createClient(ReportService, this.transport);
	tutor = createClient(TutorService, this.transport);
	tutorAdmin = createClient(TutorAdminService, this.transport);
}

/** The newest mail to this address. */
export async function newestTo(email: string): Promise<{ Subject: string; Text: string; HTML: string }> {
	const mailbox = inject('mailbox');
	const find = async () => {
		const res = await fetch(`${mailbox}/api/v1/search?query=${encodeURIComponent(`to:"${email}"`)}`);
		return ((await res.json()) as { messages: { ID: string }[] }).messages[0]?.ID;
	};
	const ID = await find();
	if (!ID) throw new Error(`no mail to ${email}`);
	return (await fetch(`${mailbox}/api/v1/message/${ID}`)).json() as Promise<{ Subject: string; Text: string; HTML: string }>;
}
/** Its text. */
export const mailTo = async (email: string) => (await newestTo(email)).Text.replaceAll('\r', '');
/** One that nobody waits for comes a moment later. */
export const comesTo = (email: string, timeout = 15_000) => expect.poll(() => newestTo(email).catch(() => undefined), { timeout, interval: 200 });

export const newAddress = () => `p-${crypto.randomUUID()}@example.test`;
/** The code in a mail. */
export const codeIn = (mail: string) => mail.match(/^ *([A-Z2-7]{5}-[A-Z2-7]{5})$/m)?.[1] ?? '';
/** The token of the link in a mail. */
export const tokenIn = (mail: string) => mail.match(/#(\S+)/)?.[1] ?? '';

export async function signedIn(who = inject('admin'), url?: string): Promise<Browser> {
	const b = new Browser(url);
	await b.accounts.signIn(who);
	return b;
}

/** A browser signed in with a new, ordinary account. */
export async function newPerson(email = newAddress()) {
	const admin = await signedIn();
	const { password } = await admin.accounts.createAccount({ email, name: 'Person' });
	return { browser: await signedIn({ email, password }), email, password };
}

/** Expects a call to fail with this code and returns the message. */
export async function refused(call: Promise<unknown>, code: Code): Promise<string> {
	const err = await call.then(
		() => undefined,
		(e) => ConnectError.from(e)
	);
	expect(err && Code[err.code], err?.message ?? 'the call went through').toBe(Code[code]);
	return err!.rawMessage;
}

/** Runs a source text and returns the result, with every place in the line. */
export async function check(b: Browser, exerciseId: string, source: string, signal?: AbortSignal) {
	const positions: number[] = [];
	const estimates: number[] = [];
	let started = false;
	for await (const { event } of b.runs.checkSolution({ exerciseId, source }, { signal })) {
		if (event.case === 'waiting') {
			positions.push(event.value.position);
			estimates.push(Number(event.value.estimate?.seconds ?? -1n));
		}
		if (event.case === 'started') started = true;
		if (event.case === 'result') return { ...event.value, positions, estimates, started };
	}
	throw new Error('the stream ended without a result');
}

/** Sets up the tutor with the model that the tests play (model.ts), and returns the admin with the model's id. */
export async function withTutor(models = ['test-model']) {
	const admin = await signedIn();
	const provider = { name: 'Test AI', kind: TutorProviderKind.OPENAI, url: inject('model') + '/v1', enabled: true };
	const { id } = await admin.tutorAdmin.saveTutorProvider({ provider, key: 'sk-test' });
	const ids: string[] = [];
	for (const name of models) {
		const model = { providerId: id, name, inputPrice: 2_000_000n, cachedPrice: 100_000n, outputPrice: 10_000_000n, effort: '', enabled: true };
		ids.push((await admin.tutorAdmin.saveTutorModel({ model })).id);
	}
	const { functions } = await admin.tutorAdmin.getTutorAdmin({});
	for (const f of functions) {
		// Those of other tests go, those of KataLab get the new model.
		if (!f.builtIn) await admin.tutorAdmin.deleteTutorFunction({ id: f.id });
		else {
			const fresh = { ...f, instructions: f.original, modelId: ids[0]!, secondModelId: ids[1] ?? '', enabled: true, adminsOnly: false };
			await admin.tutorAdmin.saveTutorFunction({ function: fresh });
		}
	}
	// What earlier runs have left behind.
	const now = await admin.tutorAdmin.getTutorAdmin({});
	for (const m of now.models) if (!ids.includes(m.id)) await admin.tutorAdmin.deleteTutorModel({ id: m.id });
	for (const p of now.providers) if (p.id !== id) await admin.tutorAdmin.deleteTutorProvider({ id: p.id });
	const settings = { enabled: true, perMinute: 100, perDay: 100, perAddressDay: 100, reviewWeight: 3, dayBudget: 1000_000_000n, monthBudget: 9000_000_000n };
	await admin.tutorAdmin.saveTutorSettings({ settings });
	return { admin, settings, provider: { ...provider, id }, models: ids };
}

/** Agrees to everybody the tutor would send questions to. */
export async function agree(b: Browser, exerciseId: string) {
	const { askFor } = await b.tutor.getTutor({ exerciseId });
	await b.tutor.agreeToTutor({ providerIds: askFor.map((p) => p.providerId) });
}

/** Asks and returns what came. */
export async function ask(b: Browser, question: string, more: object = {}) {
	const words: string[] = [];
	const req = { exerciseId: 'rustlings/if1', functionId: 'question', question, source: 'fn main() {\n}\n', ...more };
	for await (const { event } of b.tutor.askTutor(req)) {
		if (event.case === 'text') words.push(event.value);
		if (event.case === 'answer') return { words, answer: event.value };
	}
	throw new Error('the stream ended without an answer');
}
