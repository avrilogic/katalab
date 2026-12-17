import { describe, expect, it } from 'vitest';
import { find, inOrder, position, steps, view } from './approach.js';

describe('approach', () => {
	it('has the seven steps of a design task in their order', () => {
		expect(steps.map((s) => s.id)).toEqual(['requirements', 'estimate', 'api', 'data', 'design', 'deep', 'tradeoffs']);
		expect(inOrder(steps.map((s) => s.id))).toBe(true);
	});
	it('knows a wrong order', () => {
		const ids = steps.map((s) => s.id);
		expect(inOrder([ids[1]!, ids[0]!, ...ids.slice(2)])).toBe(false);
		expect(inOrder(ids.slice(1))).toBe(false);
	});
	it('gives something for the example in every step', () => {
		for (const s of steps) {
			expect(s.gives.length).toBeGreaterThan(0);
			expect(s.skipped).not.toBe('');
		}
	});
	it('lets a skipped step hurt only a later one', () => {
		for (const s of steps) {
			if (s.hurts === null) continue;
			expect(find(s.hurts)).toBeDefined();
			expect(position(s.hurts)).toBeGreaterThan(position(s.id));
		}
		expect(steps.at(-1)!.hurts).toBeNull();
	});
	it('shows what goes wrong later only when the step is skipped', () => {
		expect(view('estimate', false).hurt).toBeUndefined();
		expect(view('estimate', true).hurt?.id).toBe('design');
		expect(view('tradeoffs', true).hurt).toBeUndefined();
		expect(view('tradeoffs', true).skipped).toBe(true);
	});
	it('falls back to the first step for an unknown id', () => {
		expect(view('nonsense', false).step.id).toBe('requirements');
	});
	it('keeps the numbers of the example right', () => {
		expect(100_000 / 86_400).toBeCloseTo(1.16, 2);
		expect((100_000 * 5_000 * 365) / 1e9).toBeCloseTo(182.5);
		expect(62 ** 8).toBeGreaterThan(2e14);
		expect(62 ** 8).toBeLessThan(2.5e14);
	});
});
