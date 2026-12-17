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
