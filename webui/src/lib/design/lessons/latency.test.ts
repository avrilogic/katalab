import { describe, expect, it } from 'vitest';
import { logPosition, outcome, step, steps, time } from './latency.js';

describe('latency', () => {
	it('lists the steps from fast to slow', () => {
		const ns = steps.map((s) => s.ns);
		expect([...ns].sort((a, b) => a - b)).toEqual(ns);
	});
	it('keeps the orders of magnitude of the checks', () => {
		expect(step('network-mb').ns / step('memory-mb').ns).toBe(1_000);
		expect(step('continent').ns / step('dc').ns).toBe(300);
	});
	it('answers a cache hit in well under a millisecond', () => {
		const o = outcome('cache', 1);
		expect(o.callNs).toBe(500_100);
		expect(o.noticed).toBe(false);
	});
	it('makes a far service the slowest source', () => {
		const order = (['cache', 'ssd', 'disk', 'far'] as const).map((s) => outcome(s, 1).callNs);
		expect([...order].sort((a, b) => a - b)).toEqual(order);
	});
	it('adds up calls one after another', () => {
		const one = outcome('ssd', 1);
		const twenty = outcome('ssd', 20);
		expect(twenty.totalNs).toBe(one.totalNs * 20);
		expect(twenty.uses.find((u) => u.id === 'ssd')!.times).toBe(60);
		expect(outcome('far', 1).noticed).toBe(true);
		expect(outcome('disk', 5).noticed).toBe(true);
		expect(outcome('ssd', 20).noticed).toBe(false);
	});
	it('counts each step once in the list, with its share of the total', () => {
		const o = outcome('disk', 5);
		expect(o.uses.map((u) => u.id)).toEqual(['dc', 'seek']);
		expect(o.uses.reduce((s, u) => s + u.totalNs, 0)).toBe(o.totalNs);
	});
	it('places times on a scale that grows by ten', () => {
		expect(logPosition(10)).toBe(0);
		expect(logPosition(1e9)).toBe(1);
		expect(logPosition(1e5)).toBeCloseTo(0.5);
		expect(logPosition(1)).toBe(0);
	});
	it('writes times in the unit that reads best', () => {
		expect(time(100)).toBe('100 ns');
		expect(time(500_100)).toBe('500 µs');
		expect(time(1_500)).toBe('1.5 µs');
		expect(time(4e6)).toBe('4 ms');
		expect(time(1.5e9)).toBe('1.5 s');
	});
});
