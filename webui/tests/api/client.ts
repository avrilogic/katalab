import { Code, ConnectError, createClient } from '@connectrpc/connect';
import { createConnectTransport } from '@connectrpc/connect-web';
import { expect, inject } from 'vitest';
import { AccountService } from '../../src/lib/gen/katalab/v1/account_pb.js';
import { CourseService } from '../../src/lib/gen/katalab/v1/course_pb.js';
import { RunService } from '../../src/lib/gen/katalab/v1/run_pb.js';

/** A browser of its own: the services sharing one cookie jar. */
export class Browser {
	cookie = '';
	/** The Set-Cookie header of the last answer that had one. */
	setCookie = '';
	/** Headers a browser would add. */
	headers: Record<string, string> = {};

	private transport = createConnectTransport({
		baseUrl: inject('url'),
		fetch: async (input, init) => {
			const headers = new Headers(init?.headers);
			if (this.cookie) headers.set('Cookie', this.cookie);
			for (const [k, v] of Object.entries(this.headers)) headers.set(k, v);
			const res = await fetch(input, { ...init, headers });
			const set = res.headers.get('set-cookie');
			if (set) {
				this.setCookie = set;
				this.cookie = set.split(';')[0]!;
			}
			return res;
		}
	});
	accounts = createClient(AccountService, this.transport);
	courses = createClient(CourseService, this.transport);
	runs = createClient(RunService, this.transport);
}

export async function signedIn(who = inject('admin')): Promise<Browser> {
	const b = new Browser();
	await b.accounts.signIn(who);
	return b;
}

/** A browser signed in with a new, ordinary account. */
export async function newPerson() {
	const admin = await signedIn();
	const email = `p-${crypto.randomUUID()}@example.test`;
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
	let started = false;
	for await (const { event } of b.runs.checkSolution({ exerciseId, source }, { signal })) {
		if (event.case === 'waiting') positions.push(event.value.position);
		if (event.case === 'started') started = true;
		if (event.case === 'result') return { ...event.value, positions, started };
	}
	throw new Error('the stream ended without a result');
}
