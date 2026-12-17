import { describe, expect, it } from 'vitest';
import { arriving, burstFactor, perWorker, run, seconds } from './queues.js';

describe('queues', () => {
	it('stays empty while the workers keep up', () => {
		const r = run(100, false, 4, Infinity);
		expect(r.capacity).toBe(4 * perWorker);
		expect(r.longest).toBe(0);
		expect(r.dropped).toBe(0);
		expect(r.done).toBe(100 * seconds);
		expect(r.growing).toBe(false);
	});
	it('takes a burst into the queue and works it off later', () => {
		expect(arriving(5, 100, true)).toBe(100 * burstFactor);
		expect(arriving(10, 100, true)).toBe(100);
		const r = run(100, true, 4, Infinity);
		// Five seconds of 300 against 120: the queue grows by 180 a second.
		expect(r.longest).toBe(900);
		expect(r.longestAt).toBe(9);
		expect(r.longestWait).toBeCloseTo(7.5);
		// Then it shrinks by 20 a second and is empty 45 seconds later.
		expect(r.steps[54]!.queue).toBe(0);
		expect(r.final).toBe(0);
		expect(r.dropped).toBe(0);
		expect(r.done).toBe(r.arrived);
	});
	it('grows without bound when the workers fall behind', () => {
		const r = run(100, false, 3, Infinity);
		expect(r.growing).toBe(true);
		expect(r.final).toBe(10 * seconds);
		for (let t = 1; t < seconds; t++) expect(r.steps[t]!.queue).toBeGreaterThan(r.steps[t - 1]!.queue);
		expect(r.averageWait).toBeGreaterThan(run(100, false, 4, Infinity).averageWait);
	});
	it('drops what does not fit into a limited queue', () => {
		const r = run(100, true, 4, 300);
		expect(Math.max(...r.steps.map((s) => s.queue + s.done))).toBeLessThanOrEqual(300);
		expect(r.dropped).toBe(4 * 180);
		expect(r.done + r.dropped + r.final).toBe(r.arrived);
		expect(r.longestWait).toBeLessThan(run(100, true, 4, Infinity).longestWait);
	});
	it('keeps every message counted when it falls behind with a limit', () => {
		const r = run(120, true, 2, 1000);
		expect(r.done + r.dropped + r.final).toBe(r.arrived);
		expect(r.final).toBeLessThanOrEqual(1000);
		expect(r.dropped).toBeGreaterThan(0);
	});
});
