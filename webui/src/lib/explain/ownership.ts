// The programs of the explainer about ownership, step by step, and what real
// tools say about them. ownership.test.ts holds the steps against both.
import recorded from './recorded.json' with { type: 'json' };

export interface Variable {
	name: string;
	/** What it holds; nothing if that is an address. */
	value?: string;
	/** Where its address leads: to the heap, or to a place that is gone. */
	to?: 'heap' | 'gone';
	/** Rust: it has given its value away. */
	moved?: boolean;
}
export interface Frame {
	name: string;
	variables: Variable[];
}
export interface Step {
	/** The line that has just run, as it stands in the example. */
	code: string;
	stack: Frame[];
	heap?: { cells: string[]; state: 'live' | 'freed' | 'lost' };
	text: string;
}
export interface Program {
	id: string;
	name: string;
	file: string;
	good: boolean;
	title: string;
	/** Who speaks, and what is said. */
	speaker: string;
	says: string;
	steps: Step[];
}

const main = (...variables: Variable[]): Frame => ({ name: 'main', variables });
const squares = (...variables: Variable[]): Frame => ({ name: 'squares', variables });
const n: Variable = { name: 'n', value: '3' };
const numbers = ['0', '1', '4'];
const live = { cells: numbers, state: 'live' } as const;

// --- C -------------------------------------------------------------------------

const mine: Variable = { name: 'mine', to: 'heap' };
const call = 'int *mine = squares(3);';
const print = 'printf("%d\\n", mine[2]);';

const begin: Step = {
	code: 'int main(void) {',
	stack: [main({ name: 'mine', value: 'not set' })],
	text: 'The stack has a place for every variable of main. mine is one of them; nothing useful is in it yet.'
};
const fetched: Step[] = [
	begin,
	{
		code: 'int *list = malloc(n * sizeof *list);',
		stack: [main({ name: 'mine', value: 'not set' }), squares(n, { name: 'list', to: 'heap' })],
		heap: { cells: ['?', '?', '?'], state: 'live' },
		text: 'squares gets a part of the stack of its own. malloc finds 12 bytes on the heap, and list holds nothing but their address.'
	},
	{
		code: 'return list;',
		stack: [main({ name: 'mine', value: 'not set' }), squares(n, { name: 'list', to: 'heap' })],
		heap: live,
		text: 'The loop has filled the three places. Now squares hands the address back.'
	},
	{
		code: call,
		stack: [main(mine)],
		heap: live,
		text: 'squares is over, and its part of the stack is gone, list included. The heap does not care: the numbers are still there, and mine knows where.'
	}
];
const printed: Step = { code: print, stack: [main(mine)], heap: live, text: 'mine leads to the numbers, and the last one is 4.' };

const c: Program[] = [
	{
		id: 'ok',
		name: 'As it should be',
		file: 'owner_ok.c',
		good: true,
		title: 'One malloc, one free',
		speaker: 'The program prints',
		says: recorded.owner.ok,
		steps: [
			...fetched,
			printed,
			{
				code: 'free(mine);',
				stack: [main(mine)],
				heap: { cells: ['', '', ''], state: 'freed' },
				text: 'free gives the bytes back. mine still holds the old address, and C does not mind. From now on it must not be used.'
			},
			{ code: '}', stack: [], text: 'main ends, and nothing is left over. That this works is the merit of whoever wrote free.' }
		]
	},
	{
		id: 'leak',
		name: 'free forgotten',
		file: 'owner_leak.c',
		good: false,
		title: 'The memory leaks',
		speaker: 'AddressSanitizer says',
		says: recorded.owner.leak,
		steps: [
			...fetched,
			printed,
			{
				code: '}',
				stack: [],
				heap: { cells: numbers, state: 'lost' },
				text: 'mine is gone, and with it the only address. Nobody can give these bytes back any more. When a program ends, the system cleans up; in one that runs for weeks it adds up.'
			}
		]
	},
	{
		id: 'after',
		name: 'Used after free',
		file: 'owner_after.c',
		good: false,
		title: 'It reads what it has given back',
		speaker: 'AddressSanitizer says',
		says: recorded.owner.after,
		steps: [
			...fetched,
			{
				code: 'free(mine);',
				stack: [main(mine)],
				heap: { cells: ['', '', ''], state: 'freed' },
				text: 'free gives the bytes back, one line too early. mine still holds the old address.'
			},
			{
				code: print,
				stack: [main(mine)],
				heap: { cells: ['', '', '?'], state: 'freed' },
				text: 'The bytes may belong to somebody else by now. The program may print 4, print nonsense or crash: the behaviour is undefined.'
			}
		]
	},
	{
		id: 'local',
		name: 'On the stack instead',
		file: 'owner_local.c',
		good: false,
		title: 'It points to where something was',
		speaker: 'The compiler warns',
		says: recorded.owner.local,
		steps: [
			begin,
			{
				code: 'int list[n];',
				stack: [main({ name: 'mine', value: 'not set' }), squares(n, { name: 'list', value: '? ? ?' })],
				text: 'No malloc this time: the three places lie on the stack, in the part of squares.'
			},
			{
				code: 'return list;',
				stack: [main({ name: 'mine', value: 'not set' }), squares(n, { name: 'list', value: '0 1 4' })],
				text: 'The loop has filled them. squares hands back the address of its own variable.'
			},
			{
				code: call,
				stack: [main({ name: 'mine', to: 'gone' })],
				text: 'squares is over, and list with it. mine leads to a part of the stack that the next call will use for something else.'
			},
			{
				code: print,
				stack: [main({ name: 'mine', to: 'gone' })],
				text: 'Whatever lies there now is printed, if the program gets that far: the behaviour is undefined.'
			}
		]
	}
];

// --- Rust ----------------------------------------------------------------------

const vec: Variable = { name: 'mine', to: 'heap' };
const built: Step[] = [
	{ code: 'fn main() {', stack: [main()], text: 'main begins. In Rust a variable cannot be read before it has a value, so there is nothing to see yet.' },
	{
		code: 'let mut list = Vec::new();',
		stack: [main(), squares(n, { name: 'list', value: 'empty' })],
		text: 'A Vec without elements. It needs no memory on the heap yet.'
	},
	{
		code: 'list',
		stack: [main(), squares(n, { name: 'list', to: 'heap' })],
		heap: live,
		text: 'push has fetched memory for the numbers. list is their owner. The last line hands the Vec to the caller, and the ownership moves along.'
	},
	{
		code: 'let mine = squares(3);',
		stack: [main(vec)],
		heap: live,
		text: 'squares is over. list had given its value away, so nothing was freed. Now mine is the owner.'
	}
];

const rust: Program[] = [
	{
		id: 'ok',
		name: 'As it should be',
		file: 'owner_ok.rs',
		good: true,
		title: 'The owner cleans up',
		speaker: 'The program prints',
		says: recorded.owner['rust-ok'],
		steps: [
			...built,
			{ code: 'println!("{}", mine[2]);', stack: [main(vec)], heap: live, text: 'mine leads to the numbers, and the last one is 4.' },
			{
				code: '}',
				stack: [],
				heap: { cells: ['', '', ''], state: 'freed' },
				text: 'mine ends at this brace. It is the owner, so the memory is freed right here. Nobody had to write that, and nobody can forget it.'
			}
		]
	},
	{
		id: 'moved',
		name: 'Used after a move',
		file: 'owner_moved.rs',
		good: false,
		title: 'It does not even start',
		speaker: 'The compiler says',
		says: recorded.owner['rust-moved'],
		steps: [
			...built,
			{
				code: 'let yours = mine;',
				stack: [main({ name: 'mine', value: 'moved away', moved: true }, { name: 'yours', to: 'heap' })],
				heap: live,
				text: 'The numbers stay where they are; only the owner changes. With two owners, both would free the same memory in the end.'
			},
			{
				code: 'println!("{}", mine[2]);',
				stack: [main({ name: 'mine', value: 'moved away', moved: true }, { name: 'yours', to: 'heap' })],
				heap: live,
				text: 'mine has nothing any more, so the compiler refuses. In C the mistakes on this page show up while the program runs, if you are lucky. Here there is no program.'
			}
		]
	}
];

export const languages = [
	{ id: 'c', name: 'C', programs: c },
	{ id: 'rust', name: 'Rust', programs: rust }
];

/** The number of the line that a step stands on; braces mean the last one. */
export function lineOf(source: string, step: Step): number {
	return source.trimEnd().split('\n').findLastIndex((l) => l.trim() === step.code) + 1;
}

/** Heights of the drawing in px; the ribbon from a variable to the heap needs them. */
export const drawn = { head: 32, row: 44, gap: 12 };

/** How far down the middle of each variable with an address lies. */
export function origins(stack: Frame[]): { name: string; to: 'heap' | 'gone'; y: number }[] {
	let top = 0;
	return stack.flatMap((f) => {
		const mid = (i: number) => top + drawn.head + i * drawn.row + drawn.row / 2;
		const found = f.variables.flatMap((v, i) => (v.to ? [{ name: `${f.name}.${v.name}`, to: v.to, y: mid(i) }] : []));
		top += drawn.head + f.variables.length * drawn.row + drawn.gap;
		return found;
	});
}
