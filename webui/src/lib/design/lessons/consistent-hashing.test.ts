import { describe, expect, it } from 'vitest';
import { arcShares, change, hash, keyCount, moduloOwner, owner, ring, serverNames, step } from './consistent-hashing.js';

describe('consistent hashing', () => {
	it('hashes the same text to the same number', () => {
		expect(hash('k1')).toBe(hash('k1'));
		expect(hash('k1')).not.toBe(hash('k2'));
		expect(hash('k1')).toBeGreaterThanOrEqual(0);
		expect(hash('k1')).toBeLessThan(2 ** 32);
	});
	it('gives a place to the next point clockwise, past the top to the first', () => {
		const list = [
			{ server: 'S1', at: 0.2 },
			{ server: 'S2', at: 0.6 }
		];
		expect(owner(list, 0.1)).toBe('S1');
		expect(owner(list, 0.2)).toBe('S1');
		expect(owner(list, 0.5)).toBe('S2');
		expect(owner(list, 0.9)).toBe('S1');
		expect(arcShares(list).get('S1')).toBeCloseTo(0.6);
		expect(arcShares(list).get('S2')).toBeCloseTo(0.4);
	});
	it('moves few keys on the ring and most with modulo when a server is added (scenario 1.2)', () => {
		const { before, after } = step(5, 'add');
		expect(before).toEqual(serverNames(4));
		expect(after).toEqual(serverNames(5));
		const c = change(before, after, 8);
		expect(c.movedModulo).toBe(c.keys.filter((k) => k.fromModulo !== k.toModulo).length);
		expect(c.movedModulo).toBeGreaterThan(60);
		expect(c.movedRing).toBeLessThan(40);
		// Every key that moves on the ring goes to the new server, none between the old ones.
		for (const k of c.keys.filter((k) => k.from !== k.to)) expect(k.to).toBe('S5');
		const added = c.rows.find((r) => r.server === 'S5')!;
		expect(added.before).toBe(0);
		expect(added.movedIn).toBe(c.movedRing);
	});
	it('moves only the keys of the removed server on the ring', () => {
		const c = change(serverNames(6), serverNames(5), 8);
		const gone = c.rows.find((r) => r.server === 'S6')!;
		expect(gone.after).toBe(0);
		expect(gone.share).toBe(0);
		expect(c.movedRing).toBe(gone.before);
		for (const k of c.keys.filter((k) => k.from !== k.to)) expect(k.from).toBe('S6');
		expect(c.movedModulo).toBeGreaterThan(c.movedRing);
	});
	it('keeps every key somewhere and the shares of the ring sum to one', () => {
		for (const perServer of [1, 8, 32]) {
			const c = change(serverNames(3), serverNames(4), perServer);
			expect(c.rows.reduce((sum, r) => sum + r.after, 0)).toBe(keyCount);
			expect(c.rows.reduce((sum, r) => sum + r.before, 0)).toBe(keyCount);
			expect(c.rows.reduce((sum, r) => sum + r.share, 0)).toBeCloseTo(1);
			expect(c.ring).toHaveLength(4 * perServer);
		}
	});
	it('balances better with more points per server', () => {
		const one = change(serverNames(4), serverNames(5), 1);
		const many = change(serverNames(4), serverNames(5), 8);
		expect(many.imbalance).toBeLessThan(one.imbalance);
		expect(many.imbalance).toBeLessThan(1.5);
	});
	it('uses hash mod n for modulo', () => {
		expect(moduloOwner(['S1', 'S2', 'S3'], 'k7')).toBe(`S${(hash('k7') % 3) + 1}`);
		expect(ring(['S1'], 1)[0]!.server).toBe('S1');
	});
	it('keeps the number of servers within its bounds', () => {
		expect(step(1, 'add')).toEqual({
			before: serverNames(1),
			after: serverNames(2)
		});
		expect(step(20, 'remove')).toEqual({
			before: serverNames(9),
			after: serverNames(8)
		});
	});
});
