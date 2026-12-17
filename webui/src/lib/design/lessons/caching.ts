/** The model of the lesson "Caching": a cache in front of a database. */

export const items = 10_000;
export const requests = 10_000; // a second
export const databaseLimit = 4_000; // requests a second it can take
export const cacheMs = 1;
export const databaseMs = 12;

/** How unevenly items are asked for: the exponent of a Zipf distribution. */
export const skews = [
	{ id: 'even', name: 'Evenly', s: 0 },
	{ id: 'some', name: 'Some favourites', s: 0.8 },
	{ id: 'few', name: 'A few stars', s: 1.1 }
] as const;
export const sizes = [
	{ id: '1', name: '1 %', share: 0.01 },
	{ id: '5', name: '5 %', share: 0.05 },
	{ id: '20', name: '20 %', share: 0.2 },
	{ id: '50', name: '50 %', share: 0.5 }
] as const;
export const reads = [
	{ id: '50', name: '50 %', share: 0.5 },
	{ id: '80', name: '80 %', share: 0.8 },
	{ id: '95', name: '95 %', share: 0.95 },
	{ id: '99', name: '99 %', share: 0.99 }
] as const;

/** Share of all requests that go to the k most popular of n items. */
export function topShare(k: number, n: number, s: number): number {
	let top = 0,
		all = 0;
	for (let i = 1; i <= n; i++) {
		const w = i ** -s;
		all += w;
		if (i <= k) top += w;
	}
	return top / all;
}

export interface Outcome {
	/** Share of reads the cache answers. */
	hitRate: number;
	reads: number;
	writes: number;
	hits: number;
	/** Requests a second that reach the database: misses and every write. */
	databaseLoad: number;
	overloaded: boolean;
	/** Average time of a read in ms. */
	readMs: number;
}

/**
 * A cache that holds the most asked for items (what an LRU cache comes close
 * to when the popularity stays the same). Writes go to the database and
 * delete the key in the cache.
 */
export function outcome(readShare: number, cacheShare: number, s: number): Outcome {
	const hitRate = topShare(Math.round(items * cacheShare), items, s);
	const r = requests * readShare;
	const writes = requests - r;
	const hits = r * hitRate;
	const databaseLoad = r - hits + writes;
	return {
		hitRate,
		reads: r,
		writes,
		hits,
		databaseLoad,
		overloaded: databaseLoad > databaseLimit,
		readMs: hitRate * cacheMs + (1 - hitRate) * (cacheMs + databaseMs)
	};
}
