// Plays postgate: takes reports like ReportService does and hands out answers.
//   GET  /test/reports   what has arrived
//   POST /test/answer    {number, text}: an answer for the feed
//   POST /test/down      {down}: whether it is out of order
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';

export interface Reported {
	requestId: string;
	kind: string;
	title: string;
	text: string;
	number: number;
	appVersion: string;
	page?: string;
	browser?: string;
	screenshot?: string;
	reporter?: { ref?: string; name?: string };
	context?: { name: string; value: string }[];
}

export async function startPostgate() {
	const reports: Reported[] = [];
	// Later than any cursor an earlier run has left in the database.
	let seq = Date.now();
	const updates: object[] = [];
	let down = false;

	const server = createServer(async (req, res) => {
		const chunks: Buffer[] = [];
		for await (const c of req) chunks.push(c as Buffer);
		const body = chunks.length ? JSON.parse(Buffer.concat(chunks).toString()) : {};
		const say = (status: number, data: unknown) => {
			res.writeHead(status, { 'Content-Type': 'application/json' });
			res.end(JSON.stringify(data));
		};
		if (req.url === '/test/reports') return say(200, reports);
		if (req.url === '/test/down') return say(200, { down: (down = body.down) });
		if (req.url === '/test/answer') {
			const r = reports.find((r) => r.number === body.number)!;
			updates.push({
				seq: String(++seq),
				kind: 'UPDATE_KIND_REPLY',
				number: r.number,
				reporterRef: r.reporter?.ref,
				text: body.text,
				createdAt: new Date().toISOString()
			});
			return say(200, {});
		}
		if (req.headers.authorization !== 'Bearer pgk_test') return say(401, { code: 'unauthenticated' });
		if (down) return say(503, { code: 'unavailable', message: 'down' });
		if (req.url === '/postgate.v1.ReportService/PullUpdates') {
			return say(200, { updates: updates.filter((u) => Number((u as { seq: string }).seq) > Number(body.after)) });
		}
		if (req.url === '/postgate.v1.ReportService/SubmitReport') {
			let r = reports.find((r) => r.requestId === body.requestId);
			if (!r) reports.push((r = { ...body, number: reports.length + 1 } as Reported));
			return say(200, { ticketId: `t${r.number}`, number: r.number });
		}
		say(404, { code: 'unimplemented' });
	});
	await new Promise<void>((done) => server.listen(0, '127.0.0.1', done));
	return { url: `http://127.0.0.1:${(server.address() as AddressInfo).port}`, stop: () => server.close() };
}

const tell = (url: string, path: string, body: object) => fetch(url + path, { method: 'POST', body: JSON.stringify(body) });
export const reported = async (url: string) => (await (await fetch(url + '/test/reports')).json()) as Reported[];
export const answer = (url: string, number: number, text: string) => tell(url, '/test/answer', { number, text });
export const outOfOrder = (url: string, down: boolean) => tell(url, '/test/down', { down });
