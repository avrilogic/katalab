import { describe, expect, it } from 'vitest';
import { mixed, moved, noAnswer, readNumber, right, shown } from './checks.js';

const estimate = { kind: 'estimate', correct: 0, items: [], value: 1000, factor: 3 };

describe('right', () => {
	it('takes the same answers as the backend', () => {
		const choice = { kind: 'choice', correct: 1, items: [], value: 0, factor: 0 };
		expect(right(choice, { ...noAnswer, choice: 1 })).toBe(true);
		expect(right(choice, { ...noAnswer, choice: 0 })).toBe(false);
		const order = { kind: 'order', correct: 0, items: ['a', 'b', 'c'], value: 0, factor: 0 };
		expect(right(order, { ...noAnswer, order: [0, 1, 2] })).toBe(true);
		expect(right(order, { ...noAnswer, order: [0, 2, 1] })).toBe(false);
		expect(right(order, { ...noAnswer, order: [0, 1] })).toBe(false);
		expect(right(estimate, { ...noAnswer, number: 1000 / 3 })).toBe(true);
		expect(right(estimate, { ...noAnswer, number: 3000 })).toBe(true);
		expect(right(estimate, { ...noAnswer, number: 3001 })).toBe(false);
		expect(right(estimate, { ...noAnswer, number: 300 })).toBe(false);
		expect(right(estimate, noAnswer)).toBe(false);
		expect(right(estimate, { ...noAnswer, number: -1000 })).toBe(false);
		expect(right({ ...estimate, kind: 'riddle' }, { ...noAnswer, number: 1000 })).toBe(false);
	});
});

describe('readNumber', () => {
	it.each([
		['1000', 1000],
		['1,000', 1000],
		['1 000', 1000],
		['12,345,678', 12345678],
		['2,5', 2.5],
		['2.5k', 2500],
		['3 million', 3e6],
		['3M', 3e6],
		['4e6', 4e6],
		['1.5 billion', 1.5e9],
		['.5', 0.5]
	])('reads %s', (text, n) => expect(readNumber(text)).toBe(n));
	it.each(['', 'abc', '1..2', '5 apples', '1,00,0', '--3'])('refuses %s', (text) => expect(readNumber(text)).toBeNaN());
});

describe('shown', () => {
	it('writes large numbers in words', () => {
		expect(shown(1000)).toBe('1,000');
		expect(shown(2_500_000)).toBe('2.5 million');
		expect(shown(7.3e12)).toBe('7.3 trillion');
	});
});

describe('mixed', () => {
	it('is the same every time, never in order, and a permutation', () => {
		for (const n of [2, 3, 5, 7]) {
			const m = mixed('check' + n, n);
			expect(mixed('check' + n, n)).toEqual(m);
			expect([...m].sort()).toEqual(Array.from({ length: n }, (_, i) => i));
			expect(m.every((x, i) => x === i)).toBe(false);
		}
	});
	it('moves one place', () => {
		expect(moved([0, 1, 2], 1, -1)).toEqual([1, 0, 2]);
		expect(moved([0, 1, 2], 2, 1)).toEqual([0, 1, 2]);
	});
});
