import { describe, expect, it } from 'vitest';
import { beltOf, belts, nextBelt } from './belt.js';

describe('belts', () => {
	it('begin with white and end with black', () => {
		expect(beltOf(0, 95).id).toBe('white');
		expect(beltOf(0, 0).id).toBe('white');
		expect(beltOf(94, 95).id).toBe('brown');
		expect(beltOf(95, 95).id).toBe('black');
	});
	it.each([1, 7, 80, 95])('change exactly when announced, with %i exercises', (total) => {
		for (let solved = 0; solved < total; solved++) {
			const next = nextBelt(solved, total)!;
			expect(next.left).toBeGreaterThan(0);
			expect(belts.indexOf(beltOf(solved + next.left, total))).toBeGreaterThanOrEqual(belts.indexOf(next.belt));
			if (next.left > 1) expect(beltOf(solved + next.left - 1, total)).toBe(beltOf(solved, total));
		}
		expect(nextBelt(total, total)).toBeUndefined();
	});
});
