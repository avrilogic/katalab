import { create } from '@bufbuild/protobuf';
import { expect, it } from 'vitest';
import { TutorBlockState, TutorMemoryStepSchema } from '#lib/gen/katalab/v1/tutor_pb.js';
import { drawn, heightOf, ribbonsOf, wordsOf } from './memory.js';

const step = create(TutorMemoryStepSchema, {
	line: 3,
	text: 'x',
	stack: [
		{ name: 'main', variables: [{ name: 'a', to: 'list' }, { name: 'n', value: '3' }] },
		{ name: 'f', variables: [{ name: 'p', dangling: true }, { name: 'b', to: 'old' }] }
	],
	heap: [
		{ id: 'list', cells: ['1', '2', '3', '4', '5'], state: TutorBlockState.LIVE },
		{ id: 'old', cells: ['?'], state: TutorBlockState.FREED }
	]
});

it('leads from every address to its block', () => {
	const main = 2 * drawn.row + drawn.head + drawn.gap;
	const first = 2 * drawn.pad + 2 * drawn.cell + drawn.cellGap + drawn.state + drawn.gap;
	expect(ribbonsOf(step)).toEqual([
		{ key: '0.0', from: drawn.head + drawn.row / 2, to: drawn.pad + drawn.cell / 2, dead: false },
		{ key: '1.0', from: main + drawn.head + drawn.row / 2, to: undefined, dead: true },
		{ key: '1.1', from: main + drawn.head + 1.5 * drawn.row, to: first + drawn.pad + drawn.cell / 2, dead: true }
	]);
	expect(heightOf([step])).toBeGreaterThanOrEqual(2 * main);
	expect(heightOf([])).toBeGreaterThan(0);
});

it('leads back to another variable', () => {
	const back = create(TutorMemoryStepSchema, {
		stack: [{ name: 'main', variables: [{ name: 'n', value: '1' }, { name: 'p', toFrame: 1, toVariable: 1 }] }]
	});
	const n = drawn.head + drawn.row / 2;
	expect(ribbonsOf(back)).toEqual([{ key: '0.1', from: n + drawn.row, to: n, dead: false, back: true }]);
	expect(wordsOf(back)).toBe('Stack: main has n: 1; p leads to n of main. Heap: empty.');
});

it('says the same in words', () => {
	expect(wordsOf(step)).toBe(
		'Stack: main has a leads to list; n: 3. f has p leads to something that is gone; b leads to old. Heap: list holds 1, 2, 3, 4, 5, in use. old holds ?, given back.'
	);
});
