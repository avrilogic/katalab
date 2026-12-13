import { createServer, type IncomingMessage } from 'node:http';
import type { AddressInfo } from 'node:net';
import { Code } from '@connectrpc/connect';
import { afterAll, beforeAll, beforeEach, describe, expect, it } from 'vitest';
import { NoticeState, type Notice } from '../../src/lib/gen/katalab/v1/notice_pb.js';
import { newPerson, refused, type Browser } from './client.js';

/** The receiver of the webhooks. */
const received: { key: string | string[] | undefined; body: unknown }[] = [];
let answer: () => Promise<number>;
const hook = createServer(async (req: IncomingMessage, res) => {
	let text = '';
	for await (const chunk of req) text += chunk;
	received.push({ key: req.headers['idempotency-key'], body: JSON.parse(text) });
	res.writeHead(await answer()).end();
});
let webhookUrl: string;

beforeAll(async () => {
	await new Promise<void>((done) => hook.listen(0, '127.0.0.1', done));
	webhookUrl = `http://127.0.0.1:${(hook.address() as AddressInfo).port}/hook`;
});
afterAll(() => void hook.close());

let me: Browser;
beforeEach(async () => {
	received.length = 0;
	answer = async () => 204;
	me = (await newPerson()).browser;
});

const ref = (n: Notice) => ({ id: n.id, version: n.version });
const draft = async (title = 'Title') =>
	(await me.notices.createNotice({ title: ` ${title} `, text: 'Text', webhookUrl })).notice!;
const approved = async () => (await me.notices.approveNotice(ref(await draft()))).notice!;

describe('a notice', () => {
	it('is written, edited, approved and delivered', async () => {
		let n = await draft();
		expect(n).toMatchObject({ title: 'Title', text: 'Text', webhookUrl, state: NoticeState.DRAFT, version: 1n, attempts: 0 });
		expect(n.createdAt).toEqual(n.updatedAt);
		expect((await me.notices.getNotice({ id: n.id })).notice).toEqual(n);
		await refused(me.notices.sendNotice(ref(n)), Code.FailedPrecondition);

		n = (await me.notices.editNotice({ ...ref(n), title: 'New', text: '', webhookUrl })).notice!;
		expect(n).toMatchObject({ title: 'New', text: '', version: 2n });
		n = (await me.notices.approveNotice(ref(n))).notice!;
		expect(n.state).toBe(NoticeState.APPROVED);
		await refused(me.notices.editNotice({ ...ref(n), title: 'Late', webhookUrl }), Code.FailedPrecondition);

		n = (await me.notices.sendNotice(ref(n))).notice!;
		expect(n).toMatchObject({ state: NoticeState.DELIVERED, attempts: 1, lastError: '', stalled: false });
		expect(n.deliveredAt).toBeDefined();
		expect(received).toEqual([{ key: n.id, body: { id: n.id, title: 'New', text: '' } }]);

		// Never again once delivered.
		await refused(me.notices.sendNotice(ref(n)), Code.FailedPrecondition);
		expect(received).toHaveLength(1);
	});

	it('that failed can be sent again', async () => {
		answer = async () => 500;
		let n = (await me.notices.sendNotice(ref(await approved()))).notice!;
		expect(n).toMatchObject({ state: NoticeState.FAILED, attempts: 1, lastError: 'the webhook answered 500' });
		expect(n.deliveredAt).toBeUndefined();
		answer = async () => 200;
		n = (await me.notices.sendNotice(ref(n))).notice!;
		expect(n).toMatchObject({ state: NoticeState.DELIVERED, attempts: 2, lastError: '' });
		// The receiver can tell that it is the same one.
		expect(received.map((r) => r.key)).toEqual([n.id, n.id]);
	});

	it('is posted once, however often the button is pressed', async () => {
		const n = await approved();
		let release = () => {};
		const held = new Promise<void>((done) => (release = done));
		answer = async () => {
			await held;
			return 200;
		};
		const presses = [1, 2, 3, 4].map(() =>
			me.notices.sendNotice(ref(n)).then(
				() => 'sent',
				() => 'refused'
			)
		);
		// The others are turned away while the first one is still waiting.
		await expect.poll(() => received.length, { timeout: 10_000 }).toBe(1);
		const waiting = (await me.notices.getNotice({ id: n.id })).notice!;
		expect(waiting).toMatchObject({ state: NoticeState.SENDING, stalled: false });
		await refused(me.notices.deleteNotice(ref(waiting)), Code.FailedPrecondition);
		release();
		expect((await Promise.all(presses)).sort()).toEqual(['refused', 'refused', 'refused', 'sent']);
		expect(received).toHaveLength(1);
	});

	it('changes only from the version the caller read', async () => {
		const n = await draft();
		await me.notices.approveNotice(ref(n));
		await refused(me.notices.approveNotice(ref(n)), Code.Aborted);
		await refused(me.notices.deleteNotice(ref(n)), Code.Aborted);
	});

	it('is gone after deleting', async () => {
		const n = await draft();
		await me.notices.deleteNotice(ref(n));
		await refused(me.notices.getNotice({ id: n.id }), Code.NotFound);
	});

	it('is invisible to everybody else', async () => {
		const n = await draft();
		const other = (await newPerson()).browser;
		await refused(other.notices.getNotice({ id: n.id }), Code.NotFound);
		await refused(other.notices.editNotice({ ...ref(n), title: 'X', webhookUrl }), Code.NotFound);
		await refused(other.notices.approveNotice(ref(n)), Code.NotFound);
		await refused(other.notices.sendNotice(ref(n)), Code.NotFound);
		await refused(other.notices.deleteNotice(ref(n)), Code.NotFound);
		expect((await other.notices.listNotices({})).notices).toEqual([]);
		await refused(me.notices.getNotice({ id: 'no-id' }), Code.NotFound);
	});

	it('refuses bad content and names the limit', async () => {
		const bad = (change: object) => me.notices.createNotice({ title: 'T', webhookUrl, ...change });
		expect(await refused(bad({ title: ' ' }), Code.InvalidArgument)).toContain('120');
		expect(await refused(bad({ title: 'ä'.repeat(121) }), Code.InvalidArgument)).toContain('120');
		expect(await refused(bad({ text: 'x'.repeat(4001) }), Code.InvalidArgument)).toContain('4000');
		expect(await refused(bad({ webhookUrl: 'ftp://127.0.0.1' }), Code.InvalidArgument)).toContain('http');
		expect(await refused(bad({ webhookUrl: 'http://127.0.0.1@evil.test/' }), Code.InvalidArgument)).toContain('http');
		expect(await refused(bad({ webhookUrl: 'http://evil.test/' }), Code.InvalidArgument)).toContain('evil.test');
		await bad({ title: 'ä'.repeat(120) });
	});
});

describe('the list', () => {
	it('is paged, newest first, and filtered by state', async () => {
		for (const t of ['1', '2', '3']) await draft(t);
		await approved();
		const first = await me.notices.listNotices({ state: NoticeState.DRAFT, pageSize: 2 });
		expect(first.notices.map((n) => n.title)).toEqual(['3', '2']);
		const second = await me.notices.listNotices({ state: NoticeState.DRAFT, pageSize: 2, pageToken: first.nextPageToken });
		expect(second.notices.map((n) => n.title)).toEqual(['1']);
		expect(second.nextPageToken).toBe('');
		expect((await me.notices.listNotices({})).notices).toHaveLength(4);
		expect((await me.notices.listNotices({ pageSize: 4 })).nextPageToken).toBe('');
		await refused(me.notices.listNotices({ pageSize: 101 }), Code.InvalidArgument);
		await refused(me.notices.listNotices({ pageToken: 'x' }), Code.InvalidArgument);
	});
});
