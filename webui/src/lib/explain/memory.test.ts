import { describe, expect, it } from 'vitest';
import { boards, endings, layoutOf, orders, paddingSays, precisions, rowsOf, rustSays, signed, traps, type Board, type Order } from './memory.js';

describe('padding', () => {
	const sizes = (order: Order, board: Board) => {
		const { size, fields } = layoutOf(order, board);
		return { size, empty: size - fields.reduce((sum, f) => sum + f.size, 0) };
	};
	it('is as the texts say', () => {
		expect(sizes('declared', 'linux-x86')).toEqual({ size: 24, empty: 10 });
		expect(paddingSays.declared['linux-x86']).toContain('10 of 24');
		expect(sizes('declared', 'linux-32')).toEqual({ size: 20, empty: 6 });
		for (const board of ['linux-x86', 'linux-32'] as const) {
			expect(sizes('sorted', board)).toEqual({ size: 16, empty: 2 });
			expect(sizes('packed', board)).toEqual({ size: 14, empty: 0 });
			expect(layoutOf('packed', board).fields[1]).toMatchObject({ name: 'value', at: 1 });
		}
		for (const o of orders) expect(sizes(o.id, 'arduino')).toEqual({ size: 8, empty: 0 });
		expect(rustSays).toBe('Reading: 16 bytes\nLikeC: 24 bytes');
	});
	it('draws every byte once', () => {
		for (const o of orders) {
			for (const b of boards) {
				const layout = layoutOf(o.id, b.id);
				const pieces = rowsOf(layout).flat();
				expect(pieces.reduce((sum, p) => sum + p.span, 0)).toBe(layout.size);
				for (const f of layout.fields) {
					const mine = pieces.filter((p) => p.name === f.name);
					expect(mine[0]!.at).toBe(f.at);
					expect(mine.map((p) => p.rest)).toEqual(mine.map((_, i) => i > 0));
					expect(mine.reduce((sum, p) => sum + p.span, 0)).toBe(f.size);
				}
			}
		}
	});
});

describe('numbers', () => {
	it('have 256 bytes, from -128 to 127', () => {
		expect(signed).toHaveLength(256);
		expect([127, 128, 228, 255].map((b) => signed[b])).toEqual([127, -128, -28, -1]);
	});
	it('lie in both orders', () => {
		expect(endings.map((e) => e.bytes.join(''))).toEqual(['44332211', '11223344']);
	});
	it('are one step apart as double and the same as float', () => {
		const step = precisions.map(({ rows }) => BigInt('0b' + rows[2]!.bits) - BigInt('0b' + rows[3]!.bits));
		expect(step).toEqual([1n, 0n]);
		expect(precisions.map((p) => p.equal)).toEqual([false, true]);
		expect(precisions.map((p) => p.rows[0]!.bits.length)).toEqual([64, 32]);
	});
	it('fall into the traps', () => {
		expect(traps.map((t) => t.prints)).toEqual(['300, kept: 44', 'above', 'end of the file']);
	});
});
