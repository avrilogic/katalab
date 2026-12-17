/** The model of the lesson "Rate limiting": the same requests through three kinds of limiter. */

export const limit = 5; // requests a second
export const slotMs = 100;
export const slots = 30; // three seconds
export const windowSlots = 1000 / slotMs; // slots in one second

/** Requests in each slot of 100 ms. */
export const patterns = [
	{
		id: 'steady',
		name: 'Steady',
		counts: Array.from({ length: slots }, (_, i) => (i % 3 === 2 ? 0 : 1))
	},
	{
		id: 'edge',
		name: 'Burst at a window edge',
		counts: Array.from({ length: slots }, (_, i) => ({ 7: 3, 8: 3, 9: 2, 10: 3, 11: 3, 12: 2, 20: 1, 25: 1 })[i] ?? 0)
	},
	{
		id: 'spikes',
		name: 'Spikes',
		counts: Array.from({ length: slots }, (_, i) => (i % 7 === 0 ? 6 : 0))
	}
] as const;

/** How many tokens the bucket holds at most. It always refills at the limit, 5 a second. */
export const buckets = [
	{ id: '2', name: '2 tokens', size: 2 },
	{ id: '5', name: '5 tokens', size: 5 },
	{ id: '10', name: '10 tokens', size: 10 }
] as const;

export const algorithms = [
	{ id: 'bucket', name: 'Token bucket' },
	{ id: 'fixed', name: 'Fixed window' },
	{ id: 'sliding', name: 'Sliding window' }
] as const;
export type Algorithm = (typeof algorithms)[number]['id'];

/** For each slot, how many of its requests are let through. */
export type Decisions = number[];

/**
 * A bucket of `size` tokens, full at the start, refilled by `limit` tokens a
 * second (half a token per slot). Each request takes a token or is refused.
 * Counted in tenths of a token, so no rounding creeps in.
 */
export function tokenBucket(counts: readonly number[], size: number): Decisions {
	const unit = 10;
	const refill = (limit * unit * slotMs) / 1000;
	let tokens = size * unit;
	return counts.map((n, i) => {
		if (i > 0) tokens = Math.min(size * unit, tokens + refill);
		const through = Math.min(n, Math.floor(tokens / unit));
		tokens -= through * unit;
		return through;
	});
}

/** Counts per whole second (0–1 s, 1–2 s, …); at the limit, the rest of that second is refused. */
export function fixedWindow(counts: readonly number[]): Decisions {
	let used = 0;
	return counts.map((n, i) => {
		if (i % windowSlots === 0) used = 0;
		const through = Math.min(n, limit - used);
		used += through;
		return through;
	});
}

/** Keeps a log of the requests it let through; one is let through if fewer than the limit fall into the last second. */
export function slidingWindow(counts: readonly number[]): Decisions {
	const through: number[] = [];
	counts.forEach((n, i) => {
		const recent = through.slice(Math.max(0, i - windowSlots + 1), i).reduce((a, b) => a + b, 0);
		through.push(Math.min(n, Math.max(0, limit - recent)));
	});
	return through;
}

/** The most requests let through in any one second (any ten slots in a row). */
export function mostInOneSecond(through: readonly number[]): {
	count: number;
	from: number;
} {
	let best = { count: 0, from: 0 };
	for (let from = 0; from < through.length; from++) {
		const count = through.slice(from, from + windowSlots).reduce((a, b) => a + b, 0);
		if (count > best.count) best = { count, from };
	}
	return best;
}

export interface Row {
	id: Algorithm;
	name: string;
	through: Decisions;
	passed: number;
	refused: number;
	most: { count: number; from: number };
}

export function compare(counts: readonly number[], size: number): Row[] {
	const all = counts.reduce((a, b) => a + b, 0);
	const decide: Record<Algorithm, Decisions> = {
		bucket: tokenBucket(counts, size),
		fixed: fixedWindow(counts),
		sliding: slidingWindow(counts)
	};
	return algorithms.map((a) => {
		const through = decide[a.id];
		const passed = through.reduce((x, y) => x + y, 0);
		return {
			id: a.id,
			name: a.name,
			through,
			passed,
			refused: all - passed,
			most: mostInOneSecond(through)
		};
	});
}
