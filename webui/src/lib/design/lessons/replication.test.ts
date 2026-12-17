import { describe, expect, it } from 'vitest';
import { cuts, modes, outcome } from './replication.js';

describe('replication', () => {
	it('answers everywhere and alike when the network is whole', () => {
		for (const m of modes) {
			const o = outcome('none', m.id);
			expect(o.sides).toHaveLength(1);
			expect(o.sides[0]).toMatchObject({ reads: 'fresh', writes: 'ok' });
			expect(o.served).toBe(1);
			expect(o.conflicts).toBe(false);
		}
	});
	it('strong: the majority side goes on, the cut off node refuses (scenario 1.4)', () => {
		const o = outcome('follower', 'cp');
		const [ab, c] = o.sides;
		expect(ab).toMatchObject({
			nodes: ['A', 'B'],
			leader: 'A',
			newLeader: false,
			reads: 'fresh',
			writes: 'ok'
		});
		expect(c).toMatchObject({
			nodes: ['C'],
			leader: null,
			reads: 'refused',
			writes: 'refused'
		});
		expect(o.served).toBeCloseTo(2 / 3);
		expect(o.conflicts).toBe(false);
	});
	it('strong: a cut off leader steps down and the others choose a new one', () => {
		const [a, bc] = outcome('leader', 'cp').sides;
		expect(a).toMatchObject({
			reads: 'refused',
			writes: 'refused',
			leader: null
		});
		expect(bc).toMatchObject({
			leader: 'B',
			newLeader: true,
			reads: 'fresh',
			writes: 'ok'
		});
	});
	it('eventual: both sides answer, reads may be old, writes are merged later (scenario 1.4)', () => {
		const o = outcome('follower', 'ap');
		for (const s of o.sides) expect(s).toMatchObject({ reads: 'stale', writes: 'merged' });
		expect(o.served).toBe(1);
		expect(o.conflicts).toBe(true);
	});
	it('strong: with no majority anywhere nothing is answered', () => {
		const o = outcome('all', 'cp');
		expect(o.served).toBe(0);
		for (const s of o.sides) expect(s.writes).toBe('refused');
	});
	it('eventual: even three lone nodes answer', () => {
		const o = outcome('all', 'ap');
		expect(o.served).toBe(1);
		expect(o.sides).toHaveLength(3);
	});
	it('never has two sides that take strong writes', () => {
		for (const c of cuts) expect(outcome(c.id, 'cp').sides.filter((s) => s.writes === 'ok').length).toBeLessThanOrEqual(1);
	});
});
