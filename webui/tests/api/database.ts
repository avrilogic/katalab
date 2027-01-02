// A schema with nothing in it: a service there is alone, and a test can look at its
// rows and change what would take days. Just enough of a PostgreSQL client for that;
// everything goes there and comes back as text.
import { createHash, createHmac, pbkdf2Sync, randomBytes } from 'node:crypto';
import { connect, type Socket } from 'node:net';

const database = process.env.KATALAB_TEST_DATABASE_URL ?? 'postgres://katalab:katalab@127.0.0.1:5436/katalab_test?sslmode=disable';

export type Row = Record<string, string | null>;

const int16 = (n: number) => Buffer.from([n >> 8, n & 255]);
const int32 = (n: number) => {
	const b = Buffer.alloc(4);
	b.writeInt32BE(n);
	return b;
};
const text = (s: string) => Buffer.from(s + '\0');
const message = (type: string, ...parts: Buffer[]) => {
	const body = Buffer.concat(parts);
	return Buffer.concat([Buffer.from(type), int32(body.length + 4), body]);
};

async function* messages(socket: Socket): AsyncGenerator<{ type: string; body: Buffer }, undefined> {
	let rest = Buffer.alloc(0);
	for await (const chunk of socket) {
		rest = Buffer.concat([rest, chunk as Buffer]);
		while (rest.length > 4 && rest.length > rest.readInt32BE(1)) {
			const end = 1 + rest.readInt32BE(1);
			yield { type: String.fromCharCode(rest[0]!), body: rest.subarray(5, end) };
			rest = rest.subarray(end);
		}
	}
}

/** The fields of an error, by their letters; M is what it says. */
const problem = (body: Buffer) => new Error(`PostgreSQL: ${body.toString().split('\0').find((f) => f.startsWith('M'))?.slice(1)}`);

/** SCRAM-SHA-256 (RFC 7677). */
function scram(password: string) {
	const nonce = randomBytes(18).toString('base64');
	const hmac = (key: Buffer, s: string) => createHmac('sha256', key).update(s).digest();
	return {
		first: `n,,n=,r=${nonce}`,
		answer(challenge: string) {
			const { r, s, i } = Object.fromEntries(challenge.split(',').map((f) => [f[0], f.slice(2)])) as Record<string, string>;
			const key = hmac(pbkdf2Sync(password, Buffer.from(s!, 'base64'), Number(i), 32, 'sha256'), 'Client Key');
			const last = `c=biws,r=${r}`;
			const proof = hmac(createHash('sha256').update(key).digest(), `n=,r=${nonce},${challenge},${last}`);
			return `${last},p=${Buffer.from(key.map((b, at) => b ^ proof[at]!)).toString('base64')}`;
		}
	};
}

async function open(url: URL) {
	const socket = connect(Number(url.port || 5432), url.hostname);
	const incoming = messages(socket);
	const next = async () => {
		const { value } = await incoming.next();
		if (!value) throw new Error('PostgreSQL hung up');
		return value;
	};
	const settings = ['user', decodeURIComponent(url.username), 'database', url.pathname.slice(1)];
	const start = Buffer.concat([int32(3 << 16), ...settings.map(text), Buffer.from([0])]);
	socket.write(Buffer.concat([int32(start.length + 4), start]));
	const login = scram(decodeURIComponent(url.password));
	for (let m = await next(); m.type !== 'Z'; m = await next()) {
		if (m.type === 'E') throw problem(m.body);
		if (m.type !== 'R') continue;
		const [asks, data] = [m.body.readInt32BE(0), m.body.subarray(4).toString()];
		if (asks === 10) socket.write(message('p', text('SCRAM-SHA-256'), int32(login.first.length), Buffer.from(login.first)));
		else if (asks === 11) socket.write(message('p', Buffer.from(login.answer(data))));
		else if (asks !== 0 && asks !== 12) throw new Error(`PostgreSQL wants a password in way ${asks}, which the tests do not know`);
	}

	async function run(sql: string, values: (string | null)[]) {
		const given = values.map((v) => (v === null ? int32(-1) : Buffer.concat([int32(Buffer.byteLength(v)), Buffer.from(v)])));
		socket.write(
			Buffer.concat([
				message('P', text(''), text(sql), int16(0)),
				message('B', text(''), text(''), int16(0), int16(given.length), ...given, int16(0)),
				message('D', Buffer.from('P'), text('')),
				message('E', text(''), int32(0)),
				message('S')
			])
		);
		let [names, failed]: [string[], Error | undefined] = [[], undefined];
		const rows: Row[] = [];
		for (let m = await next(); m.type !== 'Z'; m = await next()) {
			if (m.type === 'E') failed = problem(m.body);
			let at = 2;
			const many = m.type === 'T' || m.type === 'D' ? m.body.readInt16BE(0) : 0;
			if (m.type === 'T') {
				names = Array.from({ length: many }, () => {
					const end = m.body.indexOf(0, at);
					const name = m.body.subarray(at, end).toString();
					at = end + 19; // and what type it has
					return name;
				});
			}
			if (m.type === 'D') {
				const fields = Array.from({ length: many }, () => {
					const length = m.body.readInt32BE(at);
					at += 4;
					if (length < 0) return null;
					return m.body.subarray(at, (at += length)).toString();
				});
				rows.push(Object.fromEntries(fields.map((f, i) => [names[i], f])));
			}
		}
		if (failed) throw failed;
		return rows;
	}
	// One after the other: the answers do not say to what.
	let last: Promise<unknown> = Promise.resolve();
	return {
		query(sql: string, ...values: (string | null)[]): Promise<Row[]> {
			const mine = last.then(() => run(sql, values));
			last = mine.catch(() => {});
			return mine;
		},
		close: () => void socket.end(message('X'))
	};
}

export async function ownSchema() {
	const name = `t_${crypto.randomUUID().replaceAll('-', '')}`;
	const url = new URL(database);
	const { query, close } = await open(url);
	await query(`CREATE SCHEMA ${name}`);
	await query(`SET search_path TO ${name}`);
	url.searchParams.set('options', `-csearch_path=${name}`);
	return {
		url: url.href,
		query,
		async drop() {
			await query('SET client_min_messages TO warning');
			await query(`DROP SCHEMA ${name} CASCADE`);
			close();
		}
	};
}
