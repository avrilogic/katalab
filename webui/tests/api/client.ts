import { Code, ConnectError, createClient } from '@connectrpc/connect';
import { createConnectTransport } from '@connectrpc/connect-web';
import { expect, inject } from 'vitest';
import { AccountService } from '../../src/lib/gen/katalab/v1/account_pb.js';
import { CourseService } from '../../src/lib/gen/katalab/v1/course_pb.js';
import { SiteService } from '../../src/lib/gen/katalab/v1/site_pb.js';
import { RunService } from '../../src/lib/gen/katalab/v1/run_pb.js';

/** A browser of its own: the services sharing one cookie jar. */
export class Browser {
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
		const res = await fetch(inject('url') + path, {
			redirect: 'manual',
			headers: { Cookie: this.cookie, 'X-Forwarded-For': this.address }
		});
		this.keep(res);
		expect(res.status).toBe(303);
		return res.headers.get('location')!;
	}

	private transport = createConnectTransport({
		baseUrl: inject('url'),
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
}

/** The text of the newest mail to this address. */
export async function mailTo(email: string): Promise<string> {
	const mailbox = inject('mailbox');
	const find = async () => {
		const res = await fetch(`${mailbox}/api/v1/search?query=${encodeURIComponent(`to:"${email}"`)}`);
		return ((await res.json()) as { messages: { ID: string }[] }).messages[0]?.ID;
	};
	const ID = await find();
	if (!ID) throw new Error(`no mail to ${email}`);
	const { Text } = (await (await fetch(`${mailbox}/api/v1/message/${ID}`)).json()) as { Text: string };
	return Text.replaceAll('\r', '');
}

export const newAddress = () => `p-${crypto.randomUUID()}@example.test`;
/** The token of the link in a mail. */
export const tokenIn = (mail: string) => mail.match(/#(\S+)/)?.[1] ?? '';

export async function signedIn(who = inject('admin')): Promise<Browser> {
	const b = new Browser();
	await b.accounts.signIn(who);
	return b;
}

/** A browser signed in with a new, ordinary account. */
export async function newPerson() {
	const admin = await signedIn();
	const email = newAddress();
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
