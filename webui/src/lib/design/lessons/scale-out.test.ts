import { describe, expect, it } from 'vitest';
import { ceiling, outcome, tiers, waitMs } from './scale-out.js';

describe('scale-out', () => {
	it('waits longer the busier a tier is', () => {
		expect(waitMs(10, 0)).toBe(10);
		expect(waitMs(10, 0.5)).toBeCloseTo(20);
		expect(waitMs(10, 0.9)).toBeCloseTo(100);
		expect(waitMs(10, 1)).toBe(Infinity);
	});
	it('copes with little load on one server', () => {
		const o = outcome('one', 100);
		expect(o.overloaded).toBe(false);
		expect(o.tiers).toHaveLength(1);
		expect(o.ms).toBeCloseTo(25 / (1 - 1 / 3));
	});
	it('overloads one server as the users grow', () => {
		expect(outcome('one', 400).overloaded).toBe(true);
		expect(outcome('one', 400).ms).toBe(Infinity);
	});
	it('finds the app server as the first bottleneck once the database has its own', () => {
		const o = outcome('split', 1_200);
		expect(o.bottleneck.id).toBe('app');
		expect(o.overloaded).toBe(true);
	});
	it('moves the bottleneck to the database behind a load balancer', () => {
		const o = outcome('lb', 1_200);
		expect(o.overloaded).toBe(false);
		expect(o.bottleneck.id).toBe('db');
		expect(outcome('lb', 4_000).overloaded).toBe(true);
	});
	it('spreads reads over replicas and only writes reach the primary', () => {
		const list = tiers('replicas', 4_000);
		const primary = list.find((t) => t.id === 'primary')!;
		const replicas = list.find((t) => t.id === 'replicas')!;
		expect(primary.load).toBeCloseTo(400);
		expect(replicas.load).toBeCloseTo(3_600);
		expect(replicas.utilisation).toBeCloseTo(0.8);
		expect(outcome('replicas', 4_000).overloaded).toBe(false);
	});
	it('raises the ceiling with every stage', () => {
		expect(ceiling('one')).toBe(300);
		expect(ceiling('split')).toBe(500);
		expect(ceiling('lb')).toBe(1_500);
		expect(ceiling('replicas')).toBeCloseTo(5_000);
	});
	it('gets faster for the same load when it scales out', () => {
		expect(outcome('replicas', 1_200).ms).toBeLessThan(outcome('lb', 1_200).ms);
	});
});
