import { Code } from '@connectrpc/connect';
import { expect, describe, inject, it } from 'vitest';
import { ReportKind } from '../../src/lib/gen/katalab/v1/report_pb.js';
import { Browser, comesTo, newPerson, refused } from './client.js';
import { answer, outOfOrder, reported } from './postgate.js';

const postgate = inject('postgate');
const report = (more: object = {}) => ({
	requestId: crypto.randomUUID(),
	kind: ReportKind.BUG,
	title: 'The editor eats my brackets',
	text: 'I typed (\nand it was gone.',
	...more
});
const find = async (requestId: string) => (await reported(postgate)).filter((r) => r.requestId === requestId);

describe('a report', () => {
	it('of a guest arrives with what they agreed to, and leaves no trace', async () => {
		const g = new Browser();
		expect((await g.site.getSite({})).reports).toBe(true);
		const r = report({
			contact: 'me@example.test',
			details: { page: '/clings/x?a=1', exerciseId: 'clings/x', lastResult: 'Tests failed', browser: 'Firefox' },
			screenshot: new Uint8Array([0xff, 0xd8, 0xff, 1])
		});
		const { number } = await g.reports.submitReport(r);
		expect(await find(r.requestId)).toMatchObject([
			{
				number,
				kind: 'KIND_BUG',
				title: r.title,
				text: r.text,
				page: '/clings/x?a=1',
				browser: 'Firefox',
				reporter: { name: 'me@example.test' },
				screenshot: '/9j/AQ==',
				context: [
					{ name: 'exercise', value: 'clings/x' },
					{ name: 'last result', value: 'Tests failed' }
				]
			}
		]);
		expect(g.cookie).toBe('');
	});

	it('without details says nothing about page and browser', async () => {
		const r = report();
		await new Browser().reports.submitReport(r);
		const [got] = await find(r.requestId);
		for (const k of ['page', 'browser', 'reporter', 'context', 'screenshot']) expect(got).not.toHaveProperty(k);
	});

	it('of a member names the account only, and the answer comes to the bell and by mail', async () => {
		const p = await newPerson();
		const r = report({ kind: ReportKind.IDEA, contact: 'ignored' });
		const { number } = await p.browser.reports.submitReport(r);
		const me = (await p.browser.accounts.getMe({})).account!;
		const [got] = await find(r.requestId);
		expect(got!.reporter).toEqual({ ref: me.id });
		expect(JSON.stringify(got)).not.toContain(p.email);

		await answer(postgate, number, 'Good idea, it is there now.');
		// KataLab asks for answers every 20 seconds.
		await comesTo(p.email, 30_000).toMatchObject({ Subject: `Your report #${number} was answered`, Text: expect.stringContaining('Good idea, it is there now.') });
		const { entries } = await p.browser.notifications.listNotifications({});
		expect(entries).toMatchObject([{ kind: 'answers', text: 'Good idea, it is there now.', read: false }]);
	}, 40_000);

	it('arrives once, however often it is sent', async () => {
		const g = new Browser();
		const r = report();
		const first = await g.reports.submitReport(r);
		expect((await g.reports.submitReport(r)).number).toBe(first.number);
		expect(await find(r.requestId)).toHaveLength(1);
	});

	it('is refused if it breaks a rule', async () => {
		const g = new Browser();
		expect(await refused(g.reports.submitReport(report({ title: ' ' })), Code.InvalidArgument)).toContain('title');
		expect(await refused(g.reports.submitReport(report({ kind: 0 })), Code.InvalidArgument)).toContain('bug');
		await refused(g.reports.submitReport(report({ requestId: 'x' })), Code.InvalidArgument);
		await refused(g.reports.submitReport(report({ screenshot: new TextEncoder().encode('<svg/>') })), Code.InvalidArgument);
		// The largest screenshot fits into a call, together with a long text.
		const screenshot = new Uint8Array(600 * 1024);
		screenshot.set([0xff, 0xd8, 0xff]);
		await g.reports.submitReport(report({ screenshot, text: 'ä'.repeat(10_000) }));
	});

	it('is limited for a guest, by address', async () => {
		const g = new Browser();
		for (let i = 0; i < 3; i++) await g.reports.submitReport(report());
		expect(await refused(g.reports.submitReport(report()), Code.ResourceExhausted)).toContain('3 reports an hour');
		await new Browser().reports.submitReport(report());
	});

	it('says so if the inbox does not answer', async () => {
		await outOfOrder(postgate, true);
		try {
			expect(await refused(new Browser().reports.submitReport(report()), Code.Unavailable)).toContain('try again');
		} finally {
			await outOfOrder(postgate, false);
		}
	});
});
