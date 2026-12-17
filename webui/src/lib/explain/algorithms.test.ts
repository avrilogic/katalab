import { describe, expect, it } from 'vitest';
import {
	closestPair,
	coinWays,
	firstAtLeast,
	firstWalls,
	graphCode,
	graphSearch,
	heapCode,
	heapSteps,
	longestWithin,
	maze,
	parseValues,
	searchCode,
	tableCode,
	twoPointersCode,
	windowCode,
	type Step
} from './algorithms.js';

// A small generator, so that every run checks the same inputs.
function random(seed: number) {
	return (low: number, high: number) => {
		seed = (seed * 1103515245 + 12345) % 2147483648;
		return low + (seed % (high - low + 1));
	};
}
const lists = (count: number, most: number, low: number, high: number) => {
	const next = random(count * 7 + most);
	return Array.from({ length: count }, () => Array.from({ length: next(0, most) }, () => next(low, high)));
};

function linesFit(steps: Step[], code: string) {
	const lines = code.split('\n').length;
	for (const s of steps) {
		expect(s.line).toBeGreaterThanOrEqual(1);
		expect(s.line).toBeLessThanOrEqual(lines);
		expect(s.says).not.toMatch(/undefined|NaN/);
	}
}

describe('the input', () => {
	it('takes numbers separated by commas or spaces', () => {
		expect(parseValues('3, 8 -1;4', 10)).toEqual([3, 8, -1, 4]);
		expect(parseValues('', 10)).toBeUndefined();
		expect(parseValues('3, x', 10)).toBeUndefined();
		expect(parseValues('1 2 3', 2)).toBeUndefined();
		expect(parseValues('100', 5)).toBeUndefined();
		expect(parseValues('5', 5, 1, 9)).toEqual([5]);
	});
});

describe('two pointers', () => {
	it('find the sum closest to the target, as trying every pair does', () => {
		for (const values of lists(200, 12, -20, 20)) {
			const target = values.length ? values[0]! * 2 - 3 : 4;
			const steps = closestPair(values, target);
			linesFit(steps, twoPointersCode);
			let best: number | undefined;
			for (let i = 0; i < values.length; i++)
				for (let j = i + 1; j < values.length; j++) {
					const s = values[i]! + values[j]!;
					if (best === undefined || Math.abs(s - target) < Math.abs(best - target)) best = s;
				}
			const found = steps.at(-1)!.best;
			expect(found === undefined ? undefined : Math.abs(found - target)).toBe(best === undefined ? undefined : Math.abs(best - target));
			for (const s of steps.slice(0, -1)) expect(s.left).toBeLessThanOrEqual(Math.max(s.right, 0));
		}
	});
});

describe('the sliding window', () => {
	it('finds the longest run within the budget', () => {
		for (const values of lists(200, 14, 0, 9)) {
			const budget = 10;
			const steps = longestWithin(values, budget);
			linesFit(steps, windowCode);
			let best = 0;
			for (let i = 0; i < values.length; i++) {
				let s = 0;
				for (let j = i; j < values.length; j++) {
					s += values[j]!;
					if (s <= budget) best = Math.max(best, j - i + 1);
					else break;
				}
			}
			const last = steps.at(-1)!;
			expect(last.best).toBe(best);
			expect(values.slice(last.bestLeft, last.bestLeft + best).reduce((a, b) => a + b, 0)).toBeLessThanOrEqual(budget);
			for (const s of steps) if (s.line === 8) expect(s.total).toBeLessThanOrEqual(budget);
		}
	});
});

describe('binary search', () => {
	it('finds the first place at least the target, in about log n looks', () => {
		for (const values of lists(200, 15, -9, 9)) {
			for (const target of [-10, 0, 3, 10]) {
				const steps = firstAtLeast(values, target);
				linesFit(steps, searchCode);
				const sorted = [...values].sort((a, b) => a - b);
				const want = sorted.findIndex((v) => v >= target);
				expect(steps.at(-1)!.lo).toBe(want === -1 ? sorted.length : want);
				expect(steps.length - 2).toBeLessThanOrEqual(Math.ceil(Math.log2(sorted.length + 1)));
			}
		}
	});
});

describe('the heap', () => {
	it('keeps the smallest on top and gives the values back sorted', () => {
		for (const values of lists(200, 10, -9, 9)) {
			const steps = heapSteps(values);
			linesFit(steps, heapCode);
			for (const s of steps) {
				if (s.line === 2 || s.line === 5 || s.line === 10 || s.line === 17) continue;
				s.heap.forEach((v, i) => i > 0 && expect(s.heap[Math.floor((i - 1) / 2)]).toBeLessThanOrEqual(v));
			}
			expect(steps.at(-1)!.out).toEqual([...values].sort((a, b) => a - b));
		}
	});
});

describe('graph search', () => {
	const shortest = (walls: Set<number>) => {
		const { rows, cols } = maze;
		const dist = new Map([[0, 0]]);
		const queue = [0];
		while (queue.length) {
			const c = queue.shift()!;
			const r = Math.floor(c / cols),
				k = c % cols;
			for (const [nr, nk] of [
				[r + 1, k],
				[r - 1, k],
				[r, k + 1],
				[r, k - 1]
			] as const) {
				const n = nr * cols + nk;
				if (nr < 0 || nr >= rows || nk < 0 || nk >= cols || walls.has(n) || dist.has(n)) continue;
				dist.set(n, dist.get(c)! + 1);
				queue.push(n);
			}
		}
		return dist.get(rows * cols - 1);
	};
	const next = random(5);
	const mazes = [firstWalls, [], ...Array.from({ length: 100 }, () => Array.from({ length: next(0, 20) }, () => next(1, 46)))];

	it('breadth first finds a shortest way, depth first a way', () => {
		for (const walls of mazes) {
			const want = shortest(new Set(walls));
			for (const search of ['bfs', 'dfs'] as const) {
				const steps = graphSearch(search, walls);
				linesFit(steps, graphCode[search]);
				const path = steps.at(-1)!.path;
				if (want === undefined) {
					expect(path).toEqual([]);
					continue;
				}
				if (search === 'bfs') expect(path.length - 1).toBe(want);
				expect(path[0]).toBe(0);
				expect(path.at(-1)).toBe(maze.rows * maze.cols - 1);
				for (let i = 1; i < path.length; i++) {
					const [a, b] = [path[i - 1]!, path[i]!];
					expect(walls.includes(b)).toBe(false);
					expect(Math.abs(Math.floor(a / maze.cols) - Math.floor(b / maze.cols)) + Math.abs((a % maze.cols) - (b % maze.cols))).toBe(1);
				}
			}
		}
	});
});

describe('the table', () => {
	const count = (coins: number[], amount: number): number =>
		coins.length === 0
			? amount === 0
				? 1
				: 0
			: Array.from({ length: Math.floor(amount / coins[0]!) + 1 }, (_, k) => count(coins.slice(1), amount - k * coins[0]!)).reduce(
					(a, b) => a + b,
					0
				);

	it('counts the ways as trying every mix does, each cell from cells already there', () => {
		for (const coins of [[1, 2, 5], [3], [2, 3], [4, 1, 6, 9], []]) {
			for (const amount of [0, 1, 7, 12]) {
				const steps = coinWays(coins, amount);
				linesFit(steps, tableCode);
				expect(steps.at(-1)!.table[coins.length]![amount]).toBe(count(coins, amount));
				for (let k = 1; k < steps.length; k++) for (const [r, c] of steps[k]!.from) expect(steps[k - 1]!.table[r]![c]).toBeDefined();
			}
		}
	});
});
