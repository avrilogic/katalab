/** The model of the lesson "Load balancers": four servers of different speed behind one balancer. */

export const load = 500; // requests a second

/** Each server: how many requests a second it takes at most, and how long one takes when it is idle. */
export const servers = [
	{ id: 'A', capacity: 400, baseMs: 20 },
	{ id: 'B', capacity: 300, baseMs: 25 },
	{ id: 'C', capacity: 200, baseMs: 40 },
	{ id: 'D', capacity: 100, baseMs: 80 }
] as const;
export type ServerId = (typeof servers)[number]['id'];

/** The clients, with their requests a second and the hash of their id. Hashing sends a client to server number hash mod n. */
export const clients = [
	{ id: 'client 1', load: 100, hash: 13 },
	{ id: 'client 2', load: 90, hash: 6 },
	{ id: 'client 3', load: 80, hash: 27 },
	{ id: 'client 4', load: 70, hash: 8 },
	{ id: 'client 5', load: 60, hash: 33 },
	{ id: 'client 6', load: 50, hash: 18 },
	{ id: 'client 7', load: 30, hash: 11 },
	{ id: 'client 8', load: 20, hash: 4 }
] as const;

export const algorithms = [
	{ id: 'round-robin', name: 'Round robin' },
	{ id: 'least', name: 'Least connections' },
	{ id: 'hash', name: 'Hash of the client' }
] as const;
export type Algorithm = (typeof algorithms)[number]['id'];

export const downs = [
	{ id: 'none', name: 'All up' },
	{ id: 'A', name: 'A is down' },
	{ id: 'C', name: 'C is down' }
] as const;
export const checks = [
	{ id: 'on', name: 'On' },
	{ id: 'off', name: 'Off' }
] as const;

export interface ServerState {
	id: ServerId;
	capacity: number;
	up: boolean;
	/** Requests a second the balancer sends to it. */
	load: number;
	/** load / capacity; 1 or more means its queue grows without end. */
	utilisation: number;
	overloaded: boolean;
	/** Requests waiting or in work on average (u / (1 − u)); Infinity when overloaded. */
	queue: number;
	/** Average time of a response in ms (base / (1 − u)); Infinity when overloaded. */
	responseMs: number;
}

export interface Outcome {
	servers: ServerState[];
	/** Requests a second sent to a server that is down: they fail. */
	failed: number;
	failedShare: number;
	/** The slowest average response of a server that answers; Infinity if one is overloaded. */
	slowestMs: number;
}

/** How the balancer splits the load over the servers it sends to. */
function split(algorithm: Algorithm, pool: readonly (typeof servers)[number][]): Map<ServerId, number> {
	const out = new Map<ServerId, number>(pool.map((s) => [s.id, 0]));
	if (algorithm === 'round-robin') {
		for (const s of pool) out.set(s.id, load / pool.length);
	} else if (algorithm === 'least') {
		// A server with fewer open connections gets the next request: a fast
		// server finishes sooner and so gets more, in the end in proportion to
		// what it can take.
		const all = pool.reduce((sum, s) => sum + s.capacity, 0);
		for (const s of pool) out.set(s.id, (load * s.capacity) / all);
	} else {
		for (const c of clients) {
			const s = pool[c.hash % pool.length]!;
			out.set(s.id, out.get(s.id)! + c.load);
		}
	}
	return out;
}

/**
 * With health checks the balancer sends only to the servers that are up.
 * Without them it does not know that one is down and goes on sending it its
 * share, and those requests fail.
 */
export function outcome(algorithm: Algorithm, down: ServerId | 'none', healthChecks: boolean): Outcome {
	const pool = servers.filter((s) => !healthChecks || s.id !== down);
	const shares = split(algorithm, pool);
	let failed = 0;
	const list = servers.map((s): ServerState => {
		const up = s.id !== down;
		const l = shares.get(s.id) ?? 0;
		if (!up) {
			failed += l;
			return {
				id: s.id,
				capacity: s.capacity,
				up,
				load: l,
				utilisation: 0,
				overloaded: false,
				queue: 0,
				responseMs: 0
			};
		}
		const u = l / s.capacity;
		const overloaded = u >= 1;
		return {
			id: s.id,
			capacity: s.capacity,
			up,
			load: l,
			utilisation: u,
			overloaded,
			queue: overloaded ? Infinity : u / (1 - u),
			responseMs: overloaded ? Infinity : s.baseMs / (1 - u)
		};
	});
	const answering = list.filter((s) => s.up && s.load > 0);
	return {
		servers: list,
		failed,
		failedShare: failed / load,
		slowestMs: Math.max(0, ...answering.map((s) => s.responseMs))
	};
}
