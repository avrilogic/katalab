import { describe, expect, it } from 'vitest';
import { behind, lessons, middle, points, size, threads } from './silk.js';

describe('the ribbon', () => {
	it.each([
		['lessons', lessons],
		['behind', behind]
	] as const)('%s reaches over both sides of the window', (_, edges) => {
		for (const t of [0, 1]) {
			const { x } = middle(edges as typeof lessons, 1, t);
			if (t) expect(x).toBeGreaterThan(size.width);
			else expect(x).toBeLessThan(0);
		}
	});
	it('has its middle on top', () => {
		expect(threads(lessons).at(-1)!.shade).toBeGreaterThan(0.99);
		expect(threads(lessons)[0]!.shade).toBeLessThan(0.01);
	});
	it.each([320, 1280, 2560])('puts the points at equal distances inside it, at %i px', (width) => {
		const list = points(lessons, width, 28, 30);
		expect(list[0]!.x).toBe(30);
		expect(list.at(-1)!.x).toBeCloseTo(width - 30);
		for (const p of list) {
			expect(p.y).toBeGreaterThan(40);
			expect(p.y).toBeLessThan(size.height - 20);
		}
	});
	it('can carry a single point', () => {
		expect(points(lessons, 1000, 1, 30)).toHaveLength(1);
	});
});
