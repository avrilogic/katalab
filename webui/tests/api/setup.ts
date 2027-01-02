// Starts a backend for the contract tests: the same tests for every backend.
//
//   KATALAB_BIN                 command that runs the backend, e.g. ../backend/target/debug/katalab
//   KATALAB_TEST_DATABASE_URL   default: katalab_test of compose.yml
//   KATALAB_TEST_SMTP_HOST      default: the mail server of compose.yml, and
//   KATALAB_TEST_MAILBOX_URL    its page, where the tests read the mails
//   KATALAB_TEST_RUNNER_URL     default: the runner of compose.yml. If none
//                               answers, the tests that need it are skipped;
//                               with KATALAB_TEST_REQUIRE_RUNNER=1 they fail.
import { execFileSync, spawn, type ChildProcess } from 'node:child_process';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import type { TestProject } from 'vitest/node';
import { startModel } from './model.js';
import { startPostgate } from './postgate.js';
import { startProvider } from './provider.js';

declare module 'vitest' {
	export interface ProvidedContext {
		url: string;
		admin: { email: string; password: string };
		hasRunner: boolean;
		google: string;
		idp: string;
		model: string;
		mailbox: string;
		postgate: string;
	}
}

async function freePort(): Promise<number> {
	const server = createServer();
	await new Promise<void>((done) => server.listen(0, '127.0.0.1', done));
	const { port } = server.address() as AddressInfo;
	await new Promise((done) => server.close(done));
	return port;
}

export async function ready(url: string, backend: ChildProcess) {
	for (let i = 0; i < 100; i++) {
		if (backend.exitCode !== null) throw new Error(`the backend stopped with code ${backend.exitCode}`);
		const up = await fetch(url + '/readyz').then(
			(r) => r.ok,
			() => false
		);
		if (up) return;
		await new Promise((done) => setTimeout(done, 100));
	}
	throw new Error('the backend did not become ready within 10 seconds');
}

export default async function setup(project: TestProject) {
	const [bin, ...args] = (process.env.KATALAB_BIN ?? '').split(' ').filter(Boolean);
	if (!bin) throw new Error('set KATALAB_BIN to the command that runs the backend');
	const port = await freePort();
	const runner = process.env.KATALAB_TEST_RUNNER_URL ?? 'http://127.0.0.1:8821';
	const hasRunner = await fetch(runner + '/readyz').then(
		(r) => r.ok,
		() => false
	);
	if (!hasRunner && process.env.KATALAB_TEST_REQUIRE_RUNNER === '1') throw new Error(`no runner at ${runner}`);
	const url = `http://127.0.0.1:${port}`;
	const google = await startProvider();
	const idp = await startProvider();
	const model = await startModel();
	const postgate = await startPostgate();
	const env = {
		...process.env,
		KATALAB_DATABASE_URL:
			process.env.KATALAB_TEST_DATABASE_URL ??
			'postgres://katalab:katalab@127.0.0.1:5436/katalab_test?sslmode=disable',
		KATALAB_ADDR: `127.0.0.1:${port}`,
		KATALAB_COOKIE_SECURE: 'false',
		// Every test comes from an address of its own (client.ts).
		KATALAB_TRUST_PROXY: 'true',
		KATALAB_PUBLIC_URL: url,
		KATALAB_GUESTS: 'true',
		KATALAB_REGISTRATION: 'true',
		KATALAB_SMTP_HOST: process.env.KATALAB_TEST_SMTP_HOST ?? '127.0.0.1:1025',
		KATALAB_SMTP_PLAIN: 'true',
		KATALAB_MAIL_FROM: 'KataLab <katalab@example.test>',
		KATALAB_GOOGLE_ISSUER: google.url,
		KATALAB_GOOGLE_CLIENT_ID: 'test-client',
		KATALAB_GOOGLE_CLIENT_SECRET: 'test-secret',
		KATALAB_IDP_ISSUER: idp.url,
		KATALAB_IDP_CLIENT_ID: 'test-client',
		KATALAB_IDP_CLIENT_SECRET: 'test-secret',
		KATALAB_IDP_LABEL: 'Test ID',
		KATALAB_SECRET_KEY: 'only-for-tests-only-for-tests-0000',
		KATALAB_TUTOR_URLS: `${model.url}/v1, https://api.anthropic.com`,
		KATALAB_POSTGATE_URL: postgate.url,
		KATALAB_POSTGATE_KEY: 'pgk_test',
		KATALAB_RUNNERS: runner,
		KATALAB_RUNNER_TOKEN: process.env.KATALAB_TEST_RUNNER_TOKEN ?? 'development-only-runner-token-0000'
	};
	// A new admin for every run; the tests create everything else through the
	// API, so runs do not disturb each other in one database.
	const email = `admin-${crypto.randomUUID()}@example.test`;
	const said = execFileSync(bin, [...args, 'create-admin', '--email', email, '--name', 'Test admin'], {
		env,
		encoding: 'utf8'
	});
	const password = said.match(/password \(shown once\): (\S+)/)?.[1];
	if (!password) throw new Error(`no password in: ${said}`);

	const backend = spawn(bin, [...args, 'serve'], { env, stdio: ['ignore', 'inherit', 'inherit'] });
	try {
		await ready(url, backend);
	} catch (err) {
		backend.kill();
		throw err;
	}
	project.provide('url', url);
	project.provide('admin', { email, password });
	project.provide('hasRunner', hasRunner);
	project.provide('google', google.url);
	project.provide('idp', idp.url);
	project.provide('model', model.url);
	project.provide('postgate', postgate.url);
	project.provide('mailbox', process.env.KATALAB_TEST_MAILBOX_URL ?? 'http://127.0.0.1:8025');
	return () => {
		backend.kill();
		google.stop();
		idp.stop();
		model.stop();
		postgate.stop();
	};
}
