// Runs a backend of its own for tests that need one: with settings that the one of
// setup.ts does not have, or to start it anew. Its schema comes from database.ts.
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { ready } from './setup.js';

const [bin, ...args] = (process.env.KATALAB_BIN ?? '').split(' ').filter(Boolean);

/** An empty one is as if it were not set. */
export type Settings = Record<string, string>;

export const secretKey = 'only-for-tests-only-for-tests-0000';

function settings(port: number, more: Settings): NodeJS.ProcessEnv {
	const all = {
		...process.env,
		KATALAB_ADDR: `127.0.0.1:${port}`,
		KATALAB_COOKIE_SECURE: 'false',
		KATALAB_TRUST_PROXY: 'true',
		KATALAB_PUBLIC_URL: `http://127.0.0.1:${port}`,
		KATALAB_GUESTS: 'true',
		KATALAB_REGISTRATION: 'true',
		KATALAB_SMTP_HOST: process.env.KATALAB_TEST_SMTP_HOST ?? 'localhost:1025',
		KATALAB_SMTP_PLAIN: 'true',
		KATALAB_MAIL_FROM: 'KataLab <katalab@example.test>',
		KATALAB_SECRET_KEY: secretKey,
		...more
	};
	return Object.fromEntries(Object.entries(all).filter(([, value]) => value !== ''));
}

export async function freePort(): Promise<number> {
	const server = createServer();
	await new Promise<void>((done) => server.listen(0, '127.0.0.1', done));
	const { port } = server.address() as AddressInfo;
	await new Promise((done) => server.close(done));
	return port;
}

/** Runs a command to its end, and returns what it says. */
export const command = (words: string[], more: Settings, port = 0): string =>
	execFileSync(bin!, [...args, ...words], { env: settings(port, more), encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], timeout: 10_000 });

/** Makes an admin with a command, as on the first day. */
export function createAdmin(more: Settings, ...words: string[]) {
	const email = `admin-${crypto.randomUUID()}@example.test`;
	const said = command(['create-admin', '--email', email, '--name', 'Test admin', ...words], more);
	const password = said.match(/password \(shown once\): (\S+)/)?.[1];
	if (!password) throw new Error(`no password in: ${said}`);
	return { email, password };
}

export interface Service {
	url: string;
	stop: () => Promise<void>;
}

/** Starts the service, and waits until it is ready. */
export async function startService(more: Settings, port?: number): Promise<Service> {
	port ??= await freePort();
	const url = `http://127.0.0.1:${port}`;
	const backend = spawn(bin!, [...args, 'serve'], { env: settings(port, more), stdio: ['ignore', 'inherit', 'inherit'] });
	process.once('exit', () => backend.kill()); // also if the tests break off
	const over = once(backend, 'exit');
	const stop = async () => {
		backend.kill();
		await over;
	};
	try {
		await ready(url, backend);
	} catch (err) {
		await stop();
		throw err;
	}
	return { url, stop };
}
