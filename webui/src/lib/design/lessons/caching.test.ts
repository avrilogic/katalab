import { describe, expect, it } from 'vitest';
import { outcome, topShare } from './caching.js';

describe('caching', () => {
	it('hits by size when every item is asked for alike', () => {
		expect(topShare(500, 10_000, 0)).toBeCloseTo(0.05);
	});
	it('hits far more when a few items are popular', () => {
		expect(topShare(100, 10_000, 1.1)).toBeGreaterThan(0.5);
		expect(topShare(100, 10_000, 1.1)).toBeGreaterThan(topShare(100, 10_000, 0.8));
	});
	it('takes load off the database as reads and cache grow (the independent test)', () => {
		const small = outcome(0.8, 0.01, 0.8);
		const more = outcome(0.95, 0.2, 0.8);
		expect(more.hitRate).toBeGreaterThan(small.hitRate);
		expect(more.databaseLoad).toBeLessThan(small.databaseLoad);
		expect(small.overloaded).toBe(true);
		expect(more.overloaded).toBe(false);
	});
	it('cannot help writes', () => {
		const o = outcome(0.5, 0.5, 1.1);
		expect(o.databaseLoad).toBeGreaterThanOrEqual(o.writes);
		expect(o.overloaded).toBe(true);
	});
	it('makes reads faster', () => {
		expect(outcome(0.95, 0.2, 1.1).readMs).toBeLessThan(outcome(0.95, 0.01, 0).readMs);
	});
});
