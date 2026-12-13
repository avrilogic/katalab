// What the explainers say about the recorded outputs. content.test.ts holds
// the claims against the record.
import recorded from './recorded.json' with { type: 'json' };

export const machines = [
	{ id: 'windows', name: 'Windows', note: '64-bit x86', model: 'LLP64', why: 'Windows keeps long at 4 bytes, so 3 billion does not fit. Use long long or int64_t.' },
	{ id: 'linux-x86', name: 'Linux', note: '64-bit x86', model: 'LP64', why: 'On 64-bit Linux a long has 8 bytes. It fits.' },
	{ id: 'linux-arm', name: 'Linux', note: '64-bit Arm', model: 'LP64', why: 'A long has 8 bytes as on x86. But look at the plain char below.' },
	{ id: 'mac', name: 'macOS', note: 'Arm', model: 'LP64', why: 'Like Linux: a long has 8 bytes.' },
	{ id: 'linux-32', name: 'Linux', note: '32-bit x86', model: 'ILP32', why: 'Long and pointers have 4 bytes here, so 3 billion is too big.' },
	{ id: 'arduino', name: 'Arduino Uno', note: '8-bit AVR', model: '', why: 'Even int shrinks to 2 bytes; it ends at 32767. A double is no better than a float, and long has the 4 bytes that C promises at least.' }
] as const;
export type Machine = (typeof machines)[number]['id'];

/** What the others are compared with. */
export const usual: Machine = 'linux-x86';
export const sizesOf = (id: Machine) => Object.entries(recorded.machines[id].sizes) as [type: string, bytes: number][];
export const valuesOf = (id: Machine) => ({ ms: recorded.machines[id].ms, letter: recorded.machines[id].letter });

export const functions = [
	{
		id: 'wait',
		name: 'Waiting for a flag',
		versions: [
			{ id: 'plain', name: 'As written', file: 'wait' },
			{ id: 'atomic', name: 'With _Atomic', file: 'wait.atomic' },
			{ id: 'volatile', name: 'With volatile', file: 'wait.volatile' }
		],
		says: {
			plain: [
				'Reads flag from memory on every turn. It works, but only because nobody has optimized it yet.',
				'Reads flag once. If it is 0, the last line jumps to itself for ever and never looks again.',
				'The loop is gone. C lets the compiler assume that a loop like this ends, so the function returns without waiting at all.'
			],
			atomic: [
				'Reads flag on every turn, and will keep doing so.',
				'The loop is back: the flag is read on every turn. _Atomic says that another thread may change it.',
				'Still there at full optimization. _Atomic is the right choice between threads: what the other thread wrote before the flag is visible, too.'
			],
			volatile: [
				'Reads flag on every turn, and will keep doing so.',
				'The loop is back. volatile says: every access counts, do not save any.',
				'Still there, but only right for an interrupt or a hardware register. Between threads it is not enough: volatile does not order other accesses and makes nothing atomic.'
			]
		}
	},
	{
		id: 'bigger',
		name: 'Checking an overflow',
		versions: [
			{ id: 'plain', name: 'With int', file: 'bigger' },
			{ id: 'unsigned', name: 'With unsigned', file: 'bigger.unsigned' }
		],
		says: {
			plain: [
				'Does what you wrote: add one, compare, turn the answer into 0 or 1. For the biggest int the sum wraps around and you get 0.',
				'The answer is always 1. Overflow of an int is undefined, so the compiler may assume it never happens, and then x + 1 is always bigger. Even for the biggest int.',
				'The same as before: there was nothing left to remove.'
			],
			unsigned: [
				'Add one, compare, turn the answer into 0 or 1.',
				'The comparison is back. An unsigned number wraps around by definition, so there is exactly one case with the answer 0: the biggest one, written as -1 here.',
				'The same as before.'
			]
		}
	},
	{
		id: 'sum',
		name: 'Adding up',
		versions: [{ id: 'plain', name: 'As written', file: 'sum' }],
		says: {
			plain: [
				'Counts up: one turn for every number, and every step goes through memory.',
				'No loop left. Clang has found the formula n (n + 1) / 2 and needs the same few steps for ten numbers or four billion.',
				'The same as before: the formula was already there.'
			]
		}
	}
] as const;

export const levels = [
	{ id: '2', name: 'Full', note: 'O2' },
	{ id: '1', name: 'Some', note: 'O1' },
	{ id: '0', name: 'None', note: 'O0' }
] as const;

export const assemblyOf = (file: string, level: number) => recorded.assembly[file as keyof typeof recorded.assembly][level]!;
export const instructions = (text: string) => text.split('\n').filter((l) => l.startsWith('    ')).length;

export interface Life {
	name: string;
	role: string;
	belt: string;
	/** First and last line. */
	from: number;
	to: number;
}
const a = { name: 'a', role: 'owner', belt: 'blue' };
const b = { name: 'b', role: 'owner', belt: 'green' };
const result = { name: 'result', role: 'borrows from a or b', belt: 'orange' };

export const lives = [
	{
		id: 'after',
		name: 'Print after the block',
		title: 'b does not live long enough',
		text: 'result may point into b, so b has to last as long as result is used. But b ends with the block, one line too early.',
		marked: 10,
		gone: 11,
		lives: [
			{ ...a, from: 6, to: 13 },
			{ ...b, from: 9, to: 11 },
			{ ...result, from: 10, to: 12 }
		]
	},
	{
		id: 'inside',
		name: 'Print inside the block',
		title: 'It compiles',
		text: 'The last use of result is inside the block now. A borrow ends with its last use, not at the next brace, so b outlives it.',
		lives: [
			{ ...a, from: 6, to: 13 },
			{ ...b, from: 9, to: 12 },
			{ ...result, from: 10, to: 11 }
		]
	},
	{
		id: 'longer',
		name: 'Let b live longer',
		title: 'It compiles',
		text: 'b has moved out of the block and lasts until the end of main. Nothing in earlier has changed.',
		lives: [
			{ ...a, from: 6, to: 13 },
			{ ...b, from: 7, to: 13 },
			{ ...result, from: 10, to: 12 }
		]
	},
	{
		id: 'without',
		name: "Leave out 'a",
		title: 'The compiler cannot know what result borrows from',
		text: "It checks every function by its signature alone. Without 'a that one does not say whether the answer comes from x or from y, so nobody calling it could be checked. 'a says: from either, so both must last. It makes neither live longer.",
		marked: 1,
		lives: [
			{ ...a, from: 6, to: 13 },
			{ ...b, from: 9, to: 11 }
		]
	}
] satisfies { id: string; name: string; title: string; text: string; marked?: number; gone?: number; lives: Life[] }[];

export const saysOf = (id: string) => recorded.lifetimes[id as keyof typeof recorded.lifetimes];
