import { describe, expect, it } from 'vitest';
import { load, outcome } from './load-balancing.js';

const at = (o: ReturnType<typeof outcome>, id: string) => o.servers.find((s) => s.id === id)!;

describe('load balancing', () => {
	it('opens with round robin overloading the slowest server', () => {
		const o = outcome('round-robin', 'none', true);
		for (const s of o.servers) expect(s.load).toBe(load / 4);
		expect(at(o, 'D').overloaded).toBe(true);
		expect(at(o, 'A').overloaded).toBe(false);
		expect(o.slowestMs).toBe(Infinity);
	});
	it('least connections loads every server alike for its speed', () => {
		const o = outcome('least', 'none', true);
		for (const s of o.servers) expect(s.utilisation).toBeCloseTo(0.5);
		expect(o.slowestMs).toBeCloseTo(160);
		expect(o.failed).toBe(0);
	});
	it('hashing ignores speed and sends all of a client to one server', () => {
		const o = outcome('hash', 'none', true);
		expect(o.servers.map((s) => s.load)).toEqual([90, 160, 140, 110]);
		expect(at(o, 'D').overloaded).toBe(true);
		expect(o.servers.reduce((sum, s) => sum + s.load, 0)).toBe(load);
	});
	it('with health checks a server that is down gets nothing and nothing fails', () => {
		const o = outcome('least', 'A', true);
		expect(at(o, 'A').load).toBe(0);
		expect(o.failed).toBe(0);
		expect(at(o, 'B').utilisation).toBeCloseTo(500 / 600);
		expect(o.servers.reduce((sum, s) => sum + s.load, 0)).toBeCloseTo(load);
	});
	it('without health checks the share of the server that is down fails', () => {
		const o = outcome('round-robin', 'C', false);
		expect(o.failed).toBe(125);
		expect(o.failedShare).toBeCloseTo(0.25);
		expect(outcome('least', 'A', false).failedShare).toBeCloseTo(0.4);
	});
	it('losing the fastest server overloads the rest under round robin', () => {
		const o = outcome('round-robin', 'A', true);
		expect(at(o, 'D').overloaded).toBe(true);
		expect(at(o, 'B').load).toBeCloseTo(500 / 3);
	});
	it('grows the response time as a server fills up', () => {
		const o = outcome('least', 'none', true);
		expect(at(o, 'A').responseMs).toBeCloseTo(40);
		expect(at(o, 'A').queue).toBeCloseTo(1);
	});
});
