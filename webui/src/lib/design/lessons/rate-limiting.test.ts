import { describe, expect, it } from 'vitest';
import { compare, fixedWindow, limit, mostInOneSecond, patterns, slidingWindow, tokenBucket, windowSlots } from './rate-limiting.js';

const counts = (id: string) => patterns.find((p) => p.id === id)!.counts;

describe('rate limiting', () => {
	it('shows all three limiters side by side for the same burst (scenario 1.3)', () => {
		const rows = compare(counts('edge'), 5);
		expect(rows.map((r) => r.id)).toEqual(['bucket', 'fixed', 'sliding']);
		const all = counts('edge').reduce((a, b) => a + b, 0);
		for (const r of rows) {
			expect(r.through).toHaveLength(counts('edge').length);
			expect(r.passed + r.refused).toBe(all);
			r.through.forEach((t, i) => expect(t).toBeLessThanOrEqual(counts('edge')[i]!));
		}
		expect(rows.map((r) => r.passed)).toEqual([9, 12, 7]);
	});
	it('lets twice the limit through a fixed window around its edge', () => {
		const fixed = fixedWindow(counts('edge'));
		// 5 just before 1 s, 5 just after it.
		expect(fixed.slice(7, 13)).toEqual([3, 2, 0, 3, 2, 0]);
		expect(fixed.slice(7, 13).reduce((a, b) => a + b, 0)).toBe(2 * limit);
		expect(mostInOneSecond(fixed).count).toBe(2 * limit);
	});
	it('never lets more than the limit into any one second with a sliding window', () => {
		for (const p of patterns) {
			const through = slidingWindow(p.counts);
			for (let from = 0; from < through.length; from++) {
				expect(through.slice(from, from + windowSlots).reduce((a, b) => a + b, 0)).toBeLessThanOrEqual(limit);
			}
		}
		expect(slidingWindow(counts('edge')).slice(7, 13)).toEqual([3, 2, 0, 0, 0, 0]);
	});
	it('lets a token bucket burst up to its size, then refill at the limit', () => {
		expect(tokenBucket(counts('spikes'), 5)).toEqual(counts('spikes').map((n, i) => [5, 3, 4, 3, 4][i / 7] ?? n));
		expect(tokenBucket([9], 5)).toEqual([5]);
		expect(tokenBucket([9], 2)).toEqual([2]);
		// Within one second: the full bucket plus what refills.
		for (const size of [2, 5, 10]) {
			for (const p of patterns) expect(mostInOneSecond(tokenBucket(p.counts, size)).count).toBeLessThanOrEqual(size + limit);
		}
	});
	it('lets everything through that stays below the limit', () => {
		const calm = Array.from({ length: 30 }, (_, i) => (i % 5 === 0 ? 1 : 0));
		for (const r of compare(calm, 5)) expect(r.refused).toBe(0);
		for (const r of compare(Array(30).fill(0), 5)) expect(r.passed).toBe(0);
	});
	it('treats spikes alike in the windows, but not in their position', () => {
		const rows = compare(counts('spikes'), 5);
		const fixed = rows.find((r) => r.id === 'fixed')!;
		const sliding = rows.find((r) => r.id === 'sliding')!;
		expect(fixed.passed).toBe(sliding.passed);
		expect(fixed.most.count).toBe(10);
		expect(sliding.most.count).toBe(5);
	});
});
