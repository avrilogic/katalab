import { describe, expect, it } from 'vitest';
import { layoutOf } from './flow.js';

const flow = (count: number, ...edges: [number, number][]) => ({
	nodes: Array.from({ length: count }, (_, i) => ({ text: String(i), choice: false }) as never),
	edges: edges.map(([from, to]) => ({ from, to, text: '' }) as never)
});

describe('a flow', () => {
	it('goes from top to bottom', () => {
		const d = layoutOf(flow(4, [0, 1], [1, 2], [1, 3]));
		expect(d.places.map((p) => p.row)).toEqual([0, 1, 2, 2]);
		expect([d.rows, d.columns]).toEqual([3, 2]);
		// One alone stands in the middle, two beside each other.
		expect(d.places.map((p) => p.x)).toEqual([1, 1, 0.5, 1.5]);
	});

	it('draws a loop as a way back', () => {
		const d = layoutOf(flow(3, [0, 1], [1, 0], [0, 2]));
		expect(d.ways.map((w) => w.back)).toEqual([false, true, false]);
		expect(d.places.map((p) => p.row)).toEqual([0, 1, 1]);
	});

	it('stands below everything that leads to it', () => {
		expect(layoutOf(flow(4, [0, 3], [0, 1], [1, 2], [2, 3])).places.map((p) => p.row)).toEqual([0, 1, 2, 3]);
	});

	it('leads past the nodes in between', () => {
		// From 0 and 1 to 4, beside 2 and 3.
		const d = layoutOf(flow(5, [0, 1], [1, 2], [2, 3], [3, 4], [0, 4], [1, 4]));
		const [a, b] = [d.ways[4]!, d.ways[5]!];
		expect(a.via.map((v) => v.row)).toEqual([1, 2, 3]);
		expect(b.via).toEqual(a.via.slice(1));
		for (const v of a.via) {
			const node = d.places.find((p) => p.row === v.row)!;
			expect(Math.abs(v.x - node.x)).toBeGreaterThan(0.5);
		}
		expect(d.ways[0]!.via).toEqual([]);
	});

	it('ends with any data', () => {
		const all: [number, number][] = [];
		for (let a = 0; a < 5; a++) for (let b = 0; b < 5; b++) all.push([a, b]);
		const d = layoutOf(flow(5, ...all));
		expect(d.rows).toBeLessThanOrEqual(5);
		expect(layoutOf(flow(2, [0, 9], [-1, 0])).ways).toEqual([]);
		expect(layoutOf(flow(0)).places).toEqual([]);
	});
});
