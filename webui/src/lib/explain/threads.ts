// Two threads that count together, one instruction at a time. The learner is
// the scheduler. threads.test.ts holds the instructions against the recorded
// machine code.
import recorded from './recorded.json' with { type: 'json' };

export type Action = 'read' | 'add' | 'write' | 'all' | 'lock' | 'unlock';
export interface Version {
	id: 'plain' | 'atomic' | 'mutex';
	name: string;
	file: string;
	actions: Action[];
	text: string;
	/** What ThreadSanitizer says about the whole program. */
	says: string;
}

export const versions: Version[] = [
	{
		id: 'plain',
		name: 'counter++',
		file: 'threads_plain.c',
		actions: ['read', 'add', 'write'],
		text: 'One line in C, but three things to do: read the number, add one, write it back. Between them the other thread may get its turn. That is a race condition, and in C it is undefined behaviour.',
		says: recorded.threads.plain
	},
	{
		id: 'atomic',
		name: 'With _Atomic',
		file: 'threads_atomic.c',
		actions: ['all'],
		text: 'The processor does all three in one go, and no other core gets in between. That is enough for one number, and it is the fastest way.',
		says: recorded.threads.atomic
	},
	{
		id: 'mutex',
		name: 'With a mutex',
		file: 'threads_mutex.c',
		actions: ['lock', 'read', 'add', 'write', 'unlock'],
		text: 'Only one thread can hold the lock. The other one waits before it has read anything. This also works when several things have to change together.',
		says: recorded.threads.mutex
	}
];

export const threads = ['a', 'b'] as const;
export type Thread = (typeof threads)[number];

export interface State {
	counter: number;
	/** What each thread holds in its register. */
	register: Record<Thread, number | undefined>;
	/** How many actions each thread has done. */
	done: Record<Thread, number>;
	lock?: Thread;
	history: { thread: Thread; action: Action; text: string }[];
}

const other = (t: Thread): Thread => (t === 'a' ? 'b' : 'a');

export function start(): State {
	return { counter: 0, register: { a: undefined, b: undefined }, done: { a: 0, b: 0 }, history: [] };
}

/** What a thread does next; nothing if it has finished. */
export const nextOf = (v: Version, s: State, t: Thread): Action | undefined => v.actions[s.done[t]];
/** Whether it has to wait for the lock. */
export const waits = (v: Version, s: State, t: Thread) => nextOf(v, s, t) === 'lock' && s.lock === other(t);
export const finished = (v: Version, s: State) => threads.every((t) => !nextOf(v, s, t));

/** One thread does one thing. What is not possible changes nothing. */
export function act(v: Version, s: State, t: Thread): State {
	const action = nextOf(v, s, t);
	if (!action || waits(v, s, t)) return s;
	const n: State = { ...s, register: { ...s.register }, done: { ...s.done, [t]: s.done[t] + 1 } };
	let text = '';
	if (action === 'read') {
		n.register[t] = s.counter;
		text = `reads ${s.counter}`;
	} else if (action === 'add') {
		n.register[t] = s.register[t]! + 1;
		text = `${s.register[t]} + 1 = ${n.register[t]}`;
	} else if (action === 'write') {
		n.counter = s.register[t]!;
		text = `writes ${n.counter}`;
	} else if (action === 'all') {
		n.counter = s.counter + 1;
		text = `${s.counter} becomes ${n.counter}`;
	} else if (action === 'lock') {
		n.lock = t;
		text = 'takes the lock';
	} else {
		n.lock = undefined;
		text = 'gives it back';
	}
	n.history = [...s.history, { thread: t, action, text }];
	return n;
}

/** Plays an order such as "aabb"; letters that are not possible are left out. */
export const play = (v: Version, order: string) => [...order].reduce((s, t) => (t === 'a' || t === 'b' ? act(v, s, t) : s), start());

/** The order in which a count is lost, or the same attempt with the other versions. */
export const unlucky = (v: Version) => v.actions.map(() => 'ab').join('') + 'b'.repeat(v.actions.length);
export const lucky = (v: Version) => 'a'.repeat(v.actions.length) + 'b'.repeat(v.actions.length);

export const machine = recorded.threads.machine;
export const rustSays = recorded.threads.rust;
