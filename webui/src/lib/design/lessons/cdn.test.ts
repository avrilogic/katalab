import { describe, expect, it } from 'vitest';
import { originLimit, outcome, requests, roundTrip } from './cdn.js';

const at = (o: ReturnType<typeof outcome>, id: string) => o.regions.find((r) => r.id === id)!;

describe('cdn', () => {
	it('knows round trips both ways', () => {
		expect(roundTrip('eu', 'as')).toBe(240);
		expect(roundTrip('as', 'eu')).toBe(240);
		expect(roundTrip('sa', 'as')).toBe(310);
	});
	it('without a CDN sends everything to the origin, and far users wait', () => {
		const o = outcome('eu', false, 0.95);
		expect(o.originLoad).toBe(requests);
		expect(o.overloaded).toBe(true);
		expect(at(o, 'eu').ms).toBe(40);
		expect(at(o, 'as').ms).toBe(260);
	});
	it('opens with a CDN that brings far regions closer and saves the origin', () => {
		const o = outcome('eu', true, 0.8);
		expect(o.originLoad).toBeCloseTo(4_000);
		expect(o.originLoad).toBeLessThan(originLimit);
		expect(at(o, 'as').ms).toBeCloseTo(0.8 * 15 + 0.2 * (15 + 240 + 20));
		expect(at(o, 'as').ms).toBeLessThan(at(o, 'as').withoutMs);
	});
	it('makes a miss slower than going to the origin directly', () => {
		const o = outcome('eu', true, 0);
		expect(at(o, 'eu').ms).toBeGreaterThan(at(o, 'eu').withoutMs);
	});
	it('helps more the higher the hit rate', () => {
		expect(outcome('na', true, 0.99).averageMs).toBeLessThan(outcome('na', true, 0.5).averageMs);
		expect(outcome('na', true, 0.5).overloaded).toBe(true);
		expect(outcome('na', true, 0.95).originLoad).toBeCloseTo(1_000);
	});
	it('helps the regions far from the origin most', () => {
		const o = outcome('eu', true, 0.95);
		const saved = (id: string) => at(o, id).withoutMs - at(o, id).ms;
		expect(saved('as')).toBeGreaterThan(saved('eu'));
	});
});
