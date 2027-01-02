// The program as a whole: the app and the API on one address, and what it says about
// itself to whoever watches it.
import { connect, createServer, type AddressInfo, type Socket } from 'node:net';
import { describe, expect, inject, it } from 'vitest';
import { ownSchema } from './database.js';
import { startService } from './service.js';

async function ask(url: string, method = 'GET') {
	const res = await fetch(url, { method, ...(method === 'POST' && { body: '{}', headers: { 'Content-Type': 'application/json' } }) });
	return { status: res.status, body: await res.text() };
}

describe('the program', () => {
	it('lives without its database, but is not ready', async () => {
		const db = await ownSchema();
		const url = new URL(db.url);
		const open = new Set<Socket>();
		const between = createServer((from) => {
			const to = connect(Number(url.port || 5432), url.hostname);
			for (const [one, other] of [[from, to], [to, from]] as const) {
				open.add(one);
				one.on('error', () => other.destroy()).pipe(other);
			}
		});
		await new Promise<void>((done) => between.listen(0, '127.0.0.1', done));
		const through = new URL(url);
		through.hostname = '127.0.0.1';
		through.port = `${(between.address() as AddressInfo).port}`;
		const service = await startService({ KATALAB_DATABASE_URL: through.href });
		try {
			expect(await ask(service.url + '/readyz')).toMatchObject({ status: 200 });
			between.close();
			for (const one of open) one.destroy();
			expect(await ask(service.url + '/readyz')).toEqual({ status: 503, body: expect.stringContaining('database unavailable') });
			expect(await ask(service.url + '/healthz')).toEqual({ status: 200, body: 'ok' });
			expect(await ask(service.url + '/katalab.v1.AccountService/GetMe', 'POST')).toEqual({ status: 401, body: expect.stringContaining('please sign in') });
		} finally {
			await service.stop();
			await db.drop();
		}
	});

	it('hands out the app on every other path', async ({ skip }) => {
		const url = inject('url');
		const app = await ask(url + '/');
		skip(app.status === 404, 'this program has no web app built in');
		expect(app).toEqual({ status: 200, body: expect.stringContaining('<html') });
		expect(await ask(url + '/rustlings/if1')).toEqual(app);
		expect(await ask(url + '/', 'POST')).toEqual({ status: 405, body: expect.stringContaining('method not allowed') });
	});
});
