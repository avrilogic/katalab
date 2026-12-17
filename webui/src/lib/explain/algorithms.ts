// The algorithms of the pattern explainers (spec 009, story 5), step by step.
// Each function runs its algorithm on the learner's input and records every
// step: what the algorithm looks at, the line of the code it is on, and one
// sentence about it. The pages only draw these steps.

/** One step: the line of the code (from 1) and what happens there. */
export interface Step {
	line: number;
	says: string;
}

/** Whole numbers out of a text like "3, 8 1"; undefined if something else is in it or there are too many. */
export function parseValues(text: string, most: number, low = -99, high = 99): number[] | undefined {
	const parts = text.split(/[\s,;]+/).filter(Boolean);
	if (parts.length === 0 || parts.length > most) return undefined;
	if (!parts.every((p) => /^-?\d{1,4}$/.test(p))) return undefined;
	const values = parts.map(Number);
	return values.every((v) => v >= low && v <= high) ? values : undefined;
}

const ascending = (values: number[]) => [...values].sort((a, b) => a - b);
const list = (values: number[]) => values.join(', ');

// --- Two pointers ------------------------------------------------------------

export const twoPointersCode = `def closest_pair(values, target):
    values.sort()
    left, right = 0, len(values) - 1
    best = None
    while left < right:
        total = values[left] + values[right]
        if best is None or abs(total - target) < abs(best - target):
            best = total
        if total == target:
            break
        if total < target:
            left += 1
        else:
            right -= 1
    return best`;

export interface PointerStep extends Step {
	values: number[];
	left: number;
	right: number;
	best: number | undefined;
}

/** The sum of two values closest to the target: two pointers close in on a sorted list. */
export function closestPair(input: number[], target: number): PointerStep[] {
	const values = ascending(input);
	const steps: PointerStep[] = [];
	let left = 0,
		right = values.length - 1;
	let best: number | undefined;
	const at = (line: number, says: string) => steps.push({ values, left, right, best, line, says });
	at(3, `Sorted: ${list(values)}. One pointer starts at the smallest value, the other at the largest.`);
	while (left < right) {
		const total = values[left]! + values[right]!;
		if (best === undefined || Math.abs(total - target) < Math.abs(best - target)) {
			best = total;
			at(8, `${values[left]} + ${values[right]} = ${total}, ${distance(total, target)}. The best so far.`);
		} else {
			at(6, `${values[left]} + ${values[right]} = ${total}, ${distance(total, target)}. Not better than ${best}.`);
		}
		if (total === target) {
			at(10, `${total} is the target itself. Nothing can come closer.`);
			return steps;
		}
		if (total < target) {
			left++;
			at(12, `Too small. Any partner of ${values[left - 1]} is at most ${values[right]}, so ${values[left - 1]} can go: left moves right.`);
		} else {
			right--;
			at(14, `Too large. Any partner of ${values[right + 1]} is at least ${values[left]}, so ${values[right + 1]} can go: right moves left.`);
		}
	}
	at(
		15,
		best === undefined
			? 'Fewer than two values: there is no pair.'
			: `The pointers met. The closest sum is ${best}, after ${steps.length - 1} looks instead of every pair.`
	);
	return steps;
}

function distance(total: number, target: number): string {
	const d = Math.abs(total - target);
	return d === 0 ? 'exactly the target' : `${d} away from ${target}`;
}

// --- Sliding window ----------------------------------------------------------

export const windowCode = `def longest_within(values, budget):
    best, total, left = 0, 0, 0
    for right in range(len(values)):
        total += values[right]
        while total > budget:
            total -= values[left]
            left += 1
        best = max(best, right - left + 1)
    return best`;

export interface WindowStep extends Step {
	/** The window is values[left..right]; right is -1 before it starts. */
	left: number;
	right: number;
	total: number;
	best: number;
	/** Where the best window starts. */
	bestLeft: number;
}

/** The longest run of values whose sum stays within the budget; the values are not negative. */
export function longestWithin(values: number[], budget: number): WindowStep[] {
	const steps: WindowStep[] = [];
	let best = 0,
		bestLeft = 0,
		total = 0,
		left = 0,
		right = -1;
	const at = (line: number, says: string) => steps.push({ left, right, total, best, bestLeft, line, says });
	at(2, `The window is empty. It may hold at most ${budget}.`);
	for (right = 0; right < values.length; right++) {
		total += values[right]!;
		at(4, `${values[right]} comes in on the right: the window holds ${total}.`);
		while (total > budget) {
			total -= values[left]!;
			left++;
			at(7, `Over ${budget}: ${values[left - 1]} leaves on the left, ${total} stay.`);
		}
		const length = right - left + 1;
		if (length > best) {
			best = length;
			bestLeft = left;
			at(8, `${length} value${length === 1 ? '' : 's'} fit: the longest window so far.`);
		} else {
			at(8, `${length} value${length === 1 ? '' : 's'} fit, not more than the best, ${best}.`);
		}
	}
	at(9, `Done after one pass: each value came in once and left at most once. The longest window holds ${best} value${best === 1 ? '' : 's'}.`);
	return steps;
}

// --- Binary search -----------------------------------------------------------

export const searchCode = `def first_at_least(values, target):
    lo, hi = 0, len(values)
    while lo < hi:
        mid = (lo + hi) // 2
        if values[mid] < target:
            lo = mid + 1
        else:
            hi = mid
    return lo`;

export interface SearchStep extends Step {
	values: number[];
	/** The answer lies in lo..hi; mid is what is looked at, -1 if nothing. */
	lo: number;
	hi: number;
	mid: number;
}

/** The first place whose value is at least the target, in a sorted list: the range halves each step. */
export function firstAtLeast(input: number[], target: number): SearchStep[] {
	const values = ascending(input);
	const steps: SearchStep[] = [];
	let lo = 0,
		hi = values.length,
		mid = -1;
	const at = (line: number, says: string) => steps.push({ values, lo, hi, mid, line, says });
	at(2, `Sorted: ${list(values)}. The answer is one of the places 0 to ${values.length}; ${values.length} means "after the end".`);
	while (lo < hi) {
		mid = Math.floor((lo + hi) / 2);
		if (values[mid]! < target) {
			lo = mid + 1;
			at(6, `Place ${mid} holds ${values[mid]}, less than ${target}. It and everything left of it are out: ${left(lo, hi)}.`);
		} else {
			hi = mid;
			at(8, `Place ${mid} holds ${values[mid]}, at least ${target}. It may be the answer, everything right of it is not: ${left(lo, hi)}.`);
		}
	}
	mid = -1;
	const looks = steps.length - 1;
	at(
		9,
		lo === values.length
			? `No value is ${target} or more: the answer is ${lo}, after the end. ${looks} look${looks === 1 ? '' : 's'} for ${values.length} values.`
			: `Place ${lo}, value ${values[lo]}. ${looks} look${looks === 1 ? '' : 's'} for ${values.length} values; reading from the left could take ${lo + 1}.`
	);
	return steps;
}

function left(lo: number, hi: number): string {
	const n = hi - lo;
	return n === 0 ? `only place ${lo} is left` : `${n + 1} places left (${lo} to ${hi})`;
}

// --- Heap --------------------------------------------------------------------

export const heapCode = `def push(heap, value):
    heap.append(value)
    i = len(heap) - 1
    while i > 0 and heap[(i - 1) // 2] > heap[i]:
        swap(heap, i, (i - 1) // 2)
        i = (i - 1) // 2

def pop(heap):
    top = heap[0]
    heap[0] = heap[-1]
    heap.pop()
    i = 0
    while 2 * i + 1 < len(heap):
        c = smaller_child(heap, i)
        if heap[i] <= heap[c]:
            break
        swap(heap, i, c)
        i = c
    return top`;

export interface HeapStep extends Step {
	heap: number[];
	/** The places that are compared or swapped. */
	marked: number[];
	/** What came out so far, smallest first. */
	out: number[];
}

/** A min-heap: every value pushed, then every value popped. */
export function heapSteps(values: number[]): HeapStep[] {
	const heap: number[] = [];
	const out: number[] = [];
	const steps: HeapStep[] = [];
	const at = (line: number, marked: number[], says: string) => steps.push({ heap: [...heap], out: [...out], marked, line, says });
	const parent = (i: number) => Math.floor((i - 1) / 2);
	at(1, [], 'An empty heap. In the list, the children of place i are at 2i + 1 and 2i + 2.');
	for (const v of values) {
		heap.push(v);
		let i = heap.length - 1;
		at(2, [i], `${v} goes to the end, place ${i}.`);
		while (i > 0 && heap[parent(i)]! > heap[i]!) {
			const p = parent(i);
			[heap[i], heap[p]] = [heap[p]!, heap[i]!];
			at(5, [p, i], `Its parent ${heap[i]} is larger: they swap, ${v} rises to place ${p}.`);
			i = p;
		}
		if (i > 0) at(4, [parent(i), i], `Its parent ${heap[parent(i)]} is not larger: ${v} stays. The smallest is on top: ${heap[0]}.`);
		else if (heap.length > 1) at(4, [0], `${v} reached the top: it is the smallest so far.`);
	}
	while (heap.length > 0) {
		const top = heap[0]!;
		out.push(top);
		const last = heap.pop()!;
		if (heap.length === 0) {
			at(19, [], `${top} comes out, the heap is empty. Out came ${list(out)}: sorted.`);
			break;
		}
		heap[0] = last;
		at(10, [0], `${top} comes out. The last value, ${last}, moves to the top.`);
		let i = 0;
		while (2 * i + 1 < heap.length) {
			let c = 2 * i + 1;
			if (c + 1 < heap.length && heap[c + 1]! < heap[c]!) c++;
			if (heap[i]! <= heap[c]!) {
				at(16, [i, c], `${heap[i]} is not larger than its smaller child ${heap[c]}: it stays.`);
				break;
			}
			[heap[i], heap[c]] = [heap[c]!, heap[i]!];
			at(17, [i, c], `${heap[c]} is larger than its smaller child ${heap[i]}: they swap.`);
			i = c;
		}
	}
	return steps;
}

// --- Graph search ------------------------------------------------------------

export const searches = [
	{ id: 'bfs', name: 'Breadth first', note: 'a queue' },
	{ id: 'dfs', name: 'Depth first', note: 'a stack' }
] as const;
export type Search = (typeof searches)[number]['id'];

export const graphCode = {
	bfs: `def search(maze, start, goal):
    came_from = {start: None}
    waiting = deque([start])
    while waiting:
        cell = waiting.popleft()
        if cell == goal:
            return path(came_from, goal)
        for next in neighbours(maze, cell):
            if next not in came_from:
                came_from[next] = cell
                waiting.append(next)
    return None`,
	dfs: `def search(maze, start, goal):
    came_from = {start: None}
    waiting = [start]
    while waiting:
        cell = waiting.pop()
        if cell == goal:
            return path(came_from, goal)
        for next in neighbours(maze, cell):
            if next not in came_from:
                came_from[next] = cell
                waiting.append(next)
    return None`
};

export const maze = { rows: 6, cols: 8 };
/** Walls of the first maze, as places row * cols + col. */
export const firstWalls = [2, 10, 12, 13, 14, 18, 26, 29, 30, 36, 37, 44];

export interface GraphStep extends Step {
	/** The cell taken out of the waiting line, -1 before the first. */
	cell: number;
	/** When each cell was reached, in order; -1 if not yet. */
	order: number[];
	/** The cells that wait, in the order they will be taken. */
	waiting: number[];
	/** The path found, from start to goal, at the end. */
	path: number[];
}

/** The order in which the neighbours of a cell are tried: right, down, left, up. */
function neighbours(walls: Set<number>, cell: number): number[] {
	const { rows, cols } = maze;
	const r = Math.floor(cell / cols),
		c = cell % cols;
	const out: number[] = [];
	for (const [dr, dc] of [
		[0, 1],
		[1, 0],
		[0, -1],
		[-1, 0]
	] as const) {
		const nr = r + dr,
			nc = c + dc;
		if (nr >= 0 && nr < rows && nc >= 0 && nc < cols && !walls.has(nr * cols + nc)) out.push(nr * cols + nc);
	}
	return out;
}

export const cellName = (cell: number) => `${String.fromCharCode(65 + Math.floor(cell / maze.cols))}${(cell % maze.cols) + 1}`;

/** Searches the maze from the top left to the bottom right, breadth first (a queue) or depth first (a stack). */
export function graphSearch(search: Search, wallList: number[]): GraphStep[] {
	const total = maze.rows * maze.cols;
	const start = 0,
		goal = total - 1;
	const walls = new Set(wallList.filter((w) => w !== start && w !== goal));
	const cameFrom = new Map<number, number>([[start, -1]]);
	const order = Array<number>(total).fill(-1);
	order[start] = 0;
	let waiting = [start];
	let cell = -1;
	const steps: GraphStep[] = [];
	const word = search === 'bfs' ? 'queue' : 'stack';
	const at = (line: number, says: string, path: number[] = []) =>
		steps.push({
			cell,
			order: [...order],
			waiting: search === 'bfs' ? [...waiting] : [...waiting].reverse(),
			path,
			line,
			says
		});
	at(3, `The start ${cellName(start)} waits in the ${word}. The goal is ${cellName(goal)}.`);
	let reached = 1;
	while (waiting.length > 0) {
		cell = search === 'bfs' ? waiting.shift()! : waiting.pop()!;
		if (cell === goal) {
			const path: number[] = [];
			for (let c = goal; c !== -1; c = cameFrom.get(c)!) path.unshift(c);
			at(
				7,
				`${cellName(goal)} is the goal. The way back through "came from" is ${path.length - 1} steps long${search === 'bfs' ? ': breadth first finds a shortest way' : ': depth first finds a way, not always a short one'}.`,
				path
			);
			return steps;
		}
		const fresh = neighbours(walls, cell).filter((n) => !cameFrom.has(n));
		for (const n of fresh) {
			cameFrom.set(n, cell);
			order[n] = reached++;
			waiting.push(n);
		}
		at(
			fresh.length ? 11 : 5,
			`${cellName(cell)} is taken from the ${search === 'bfs' ? 'front of the queue' : 'top of the stack'}. ${
				fresh.length ? `New neighbours: ${fresh.map(cellName).join(', ')}.` : 'It has no new neighbours.'
			}`
		);
	}
	cell = -1;
	at(12, `Nothing waits any more and the goal was not reached: the walls cut it off. ${reached} cells were reached.`);
	return steps;
}

// --- Dynamic programming -----------------------------------------------------

export const tableCode = `def ways(coins, amount):
    rows, cols = len(coins) + 1, amount + 1
    table = [[0] * cols for _ in range(rows)]
    table[0][0] = 1
    for i in range(1, len(coins) + 1):
        coin = coins[i - 1]
        for a in range(amount + 1):
            table[i][a] = table[i - 1][a]
            if a >= coin:
                table[i][a] += table[i][a - coin]
    return table[len(coins)][amount]`;

export interface TableStep extends Step {
	/** The table so far; undefined where nothing is written yet. Row 0 is "no coins". */
	table: (number | undefined)[][];
	/** The cell written in this step, and the cells it was read from. */
	cell: [number, number] | undefined;
	from: [number, number][];
}

/** The number of ways to pay an amount with coins of the given values, as a table filled row by row. */
export function coinWays(coins: number[], amount: number): TableStep[] {
	const table: (number | undefined)[][] = Array.from({ length: coins.length + 1 }, () => Array<number | undefined>(amount + 1).fill(undefined));
	const steps: TableStep[] = [];
	const at = (line: number, cell: TableStep['cell'], from: [number, number][], says: string) =>
		steps.push({ table: table.map((r) => [...r]), cell, from, line, says });
	table[0]![0] = 1;
	for (let a = 1; a <= amount; a++) table[0]![a] = 0;
	at(4, [0, 0], [], `Without coins there is one way to pay 0, paying nothing, and no way to pay more.`);
	for (let i = 1; i <= coins.length; i++) {
		const coin = coins[i - 1]!;
		for (let a = 0; a <= amount; a++) {
			const without = table[i - 1]![a]!;
			if (a >= coin) {
				const withIt = table[i]![a - coin]!;
				table[i]![a] = without + withIt;
				at(
					10,
					[i, a],
					[
						[i - 1, a],
						[i, a - coin]
					],
					`${a} without the ${coin}: ${without} way${without === 1 ? '' : 's'}. With at least one ${coin}, the rest is ${a - coin}: ${withIt}. Together ${without + withIt}.`
				);
			} else {
				table[i]![a] = without;
				at(8, [i, a], [[i - 1, a]], `${a} is less than ${coin}, so the ${coin} cannot help: as many ways as without it, ${without}.`);
			}
		}
	}
	const result = table[coins.length]![amount]!;
	at(
		11,
		[coins.length, amount],
		[],
		`${result} way${result === 1 ? '' : 's'} to pay ${amount}. Every cell was computed once, from two cells already there.`
	);
	return steps;
}
