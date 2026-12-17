import { describe, expect, it } from 'vitest';
import { answered, localDay } from './today.js';

describe("today's list", () => {
	it('is of the day in the reader’s zone', () => {
		expect(localDay(new Date(2026, 0, 5, 23, 59))).toBe('2026-01-05');
		expect(localDay(new Date(2026, 11, 17, 0, 1))).toBe('2026-12-17');
	});
	it('starts from three answers', () => {
		expect(answered('memory', 'c', 10)).toEqual({ importance: { memory: 4, lowlevel: 3 }, language: 'c', minutes: 10, streak: true });
		expect(answered(undefined, 'both', 20).importance).toEqual({});
	});
});

describe('entries', () => {
	it('open a review as a copy', async () => {
		const { hrefOf, streakWords } = await import('./today.js');
		expect(hrefOf('rustlings/move_semantics2', '')).toBe('/rustlings/move_semantics2');
		expect(hrefOf('rustlings/move_semantics2', 'rustlings/move_semantics1')).toBe('/rustlings/move_semantics2?review=rustlings%2Fmove_semantics1');
		expect(streakWords(0, false)).toBe('');
		expect(streakWords(1, true)).toBe('1 day in a row, today included.');
		expect(streakWords(4, false)).toBe('4 days in a row so far.');
	});
});
