/** The model of the lesson "Consistent hashing": keys on a ring of servers, compared with hash mod n. */

export const keyCount = 100;
export const fewest = 2;
export const most = 8;

/** How many points each server has on the ring. */
export const points = [
	{ id: '1', name: '1 point', count: 1 },
	{ id: '8', name: '8 points', count: 8 },
	{ id: '32', name: '32 points', count: 32 }
] as const;

/** A fixed 32-bit hash of a text (FNV-1a, then mixed), the same on every run. */
export function hash(text: string): number {
	let h = 0x811c9dc5;
	for (let i = 0; i < text.length; i++) {
		h ^= text.charCodeAt(i);
		h = Math.imul(h, 0x01000193);
	}
	h ^= h >>> 16;
	h = Math.imul(h, 0x85ebca6b);
	h ^= h >>> 13;
	h = Math.imul(h, 0xc2b2ae35);
	h ^= h >>> 16;
	return h >>> 0;
}

/** Where a hash lands on the ring, from 0 up to 1 (clockwise from the top). */
export const at = (h: number) => h / 2 ** 32;

/** The servers S1 to Sn. */
export function serverNames(n: number): string[] {
	return Array.from({ length: n }, (_, i) => `S${i + 1}`);
}

export const keyNames = Array.from({ length: keyCount }, (_, i) => `k${i + 1}`);

export interface Point {
	server: string;
	at: number;
}

/** The points of all servers on the ring, in clockwise order. */
export function ring(servers: readonly string[], perServer: number): Point[] {
	const list: Point[] = [];
	for (const server of servers) for (let i = 0; i < perServer; i++) list.push({ server, at: at(hash(`${server}#${i}`)) });
	return list.sort((a, b) => a.at - b.at);
}

/** The server of a place on the ring: the next point clockwise, or the first one past the top. */
export function owner(list: readonly Point[], place: number): string {
	return (list.find((p) => p.at >= place) ?? list[0]!).server;
}

/** With plain modulo, a key goes to server number hash mod n. */
export function moduloOwner(servers: readonly string[], key: string): string {
	return servers[hash(key) % servers.length]!;
}

/** The share of the ring each server owns: the arcs that end at its points. */
export function arcShares(list: readonly Point[]): Map<string, number> {
	const shares = new Map<string, number>();
	list.forEach((p, i) => {
		const previous = i === 0 ? list.at(-1)!.at - 1 : list[i - 1]!.at;
		shares.set(p.server, (shares.get(p.server) ?? 0) + (p.at - previous));
	});
	return shares;
}

export interface Key {
	key: string;
	at: number;
	/** Its server on the ring, before and after the change. */
	from: string;
	to: string;
	/** Its server with hash mod n, before and after. */
	fromModulo: string;
	toModulo: string;
}

export interface ServerRow {
	server: string;
	before: number;
	after: number;
	movedIn: number;
	movedOut: number;
	/** Share of the ring after the change, 0 if the server is gone. */
	share: number;
}

export interface Change {
	before: string[];
	after: string[];
	ring: Point[];
	keys: Key[];
	movedRing: number;
	movedModulo: number;
	rows: ServerRow[];
	/** The most keys on one server, divided by the fair share keys / n. */
	imbalance: number;
}

/** What happens to the keys when the servers change from `before` to `after`. */
export function change(before: readonly string[], after: readonly string[], perServer: number): Change {
	const old = ring(before, perServer);
	const now = ring(after, perServer);
	const keys = keyNames.map((key) => {
		const place = at(hash(key));
		return {
			key,
			at: place,
			from: owner(old, place),
			to: owner(now, place),
			fromModulo: moduloOwner(before, key),
			toModulo: moduloOwner(after, key)
		};
	});
	const shares = arcShares(now);
	const all = [...new Set([...before, ...after])];
	const rows = all.map((server) => ({
		server,
		before: keys.filter((k) => k.from === server).length,
		after: keys.filter((k) => k.to === server).length,
		movedIn: keys.filter((k) => k.to === server && k.from !== server).length,
		movedOut: keys.filter((k) => k.from === server && k.to !== server).length,
		share: shares.get(server) ?? 0
	}));
	const largest = Math.max(...rows.map((r) => r.after));
	return {
		before: [...before],
		after: [...after],
		ring: now,
		keys,
		movedRing: keys.filter((k) => k.from !== k.to).length,
		movedModulo: keys.filter((k) => k.fromModulo !== k.toModulo).length,
		rows,
		imbalance: largest / (keyCount / after.length)
	};
}

/** The servers before and after one step: a server added as the last one, or the last one removed. */
export function step(count: number, last: 'add' | 'remove'): { before: string[]; after: string[] } {
	const n = Math.max(fewest, Math.min(most, count));
	return {
		before: serverNames(last === 'add' ? n - 1 : n + 1),
		after: serverNames(n)
	};
}
