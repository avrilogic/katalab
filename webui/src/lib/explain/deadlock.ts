// Two ways to wait for ever: locks in a circle, and a priority that does not
// help. Both are small simulations; deadlock.test.ts checks every course they
// can take.
import recorded from './recorded.json' with { type: 'json' };

// --- Two locks -----------------------------------------------------------------

export type Person = 'a' | 'b';
export type Thing = 'spoon' | 'knife';
export const people: { id: Person; name: string }[] = [
	{ id: 'a', name: 'Ann' },
	{ id: 'b', name: 'Bob' }
];
export const things: Thing[] = ['spoon', 'knife'];

export interface Order {
	id: 'own' | 'same';
	name: string;
	file: string;
	wants: Record<Person, [Thing, Thing]>;
	text: string;
	says: string;
}
export const orders: Order[] = [
	{
		id: 'own',
		name: 'Each in an order of their own',
		file: 'deadlock.c',
		wants: { a: ['spoon', 'knife'], b: ['knife', 'spoon'] },
		text: 'Ann takes the spoon first, Bob the knife. Often that goes well. But if each of them has one, both wait for the other, and nobody ever puts anything back.',
		says: recorded.deadlock.own
	},
	{
		id: 'same',
		name: 'Both in the same order',
		file: 'deadlock_ordered.c',
		wants: { a: ['spoon', 'knife'], b: ['spoon', 'knife'] },
		text: 'Both take the spoon first. Who does not get it has nothing in hand that the other could be waiting for. So there is no circle, whatever happens.',
		says: recorded.deadlock.same
	}
];

export interface Table {
	/** Who has what. */
	holder: Partial<Record<Thing, Person>>;
	/** 0 to 3: has taken nothing, one, both, has put both back. */
	done: Record<Person, number>;
	history: { person: Person; text: string }[];
}
export const laid = (): Table => ({ holder: {}, done: { a: 0, b: 0 }, history: [] });

/** What a person wants to take next; nothing if they have both or are done. */
export const wanted = (o: Order, t: Table, p: Person): Thing | undefined => o.wants[p][t.done[p]];
export const blocked = (o: Order, t: Table, p: Person) => {
	const w = wanted(o, t, p);
	return w !== undefined && t.holder[w] !== undefined;
};
export const full = (t: Table) => people.every((p) => t.done[p.id] === 3);
export const stuck = (o: Order, t: Table) => people.every((p) => blocked(o, t, p.id));

export function step(o: Order, t: Table, p: Person): Table {
	if (t.done[p] === 3 || blocked(o, t, p)) return t;
	const w = wanted(o, t, p);
	const holder = { ...t.holder };
	if (w) holder[w] = p;
	else for (const x of things) if (holder[x] === p) delete holder[x];
	return {
		holder,
		done: { ...t.done, [p]: t.done[p] + 1 },
		history: [...t.history, { person: p, text: w ? `takes the ${w}` : 'eats, puts both back' }]
	};
}
export const play = (o: Order, moves: string) =>
	[...moves].reduce((t, p) => (p === 'a' || p === 'b' ? step(o, t, p) : t), laid());

// --- Priorities ----------------------------------------------------------------

export type Task = 'bus' | 'radio' | 'weather';
export const tasks: { id: Task; name: string; priority: string }[] = [
	{ id: 'bus', name: 'Bus', priority: 'high' },
	{ id: 'radio', name: 'Radio', priority: 'middle' },
	{ id: 'weather', name: 'Weather', priority: 'low' }
];
export const protocols = [
	{ id: 'off', name: 'As on the way to Mars' },
	{ id: 'on', name: 'With priority inheritance' }
] as const;
export const loads = [
	{ id: '4', name: 'a little' },
	{ id: '8', name: 'more' },
	{ id: '12', name: 'a lot' }
] as const;
/** The bus has to be done by then, or the watchdog starts the computer anew. */
export const deadline = 14;
export const end = 24;

export type Doing = 'runs' | 'holds' | 'waits' | 'ready' | 'off';
export interface Course {
	/** What every task does in each piece of time. */
	lanes: Record<Task, Doing[]>;
	/** When the bus was done. */
	busDone: number;
	inTime: boolean;
}

/** One processor, always given to the task with the highest priority that can run. */
export function mission(inherit: boolean, radioWork: number): Course {
	const begins: Record<Task, number> = { weather: 0, bus: 3, radio: 4 };
	// Pieces of work; l needs the lock.
	const work: Record<Task, string> = { weather: '.llll..', bus: 'l..', radio: '.'.repeat(radioWork) };
	const at: Record<Task, number> = { weather: 0, bus: 0, radio: 0 };
	const lanes: Record<Task, Doing[]> = { weather: [], bus: [], radio: [] };
	let holder: Task | undefined;
	let busDone = Infinity;
	for (let t = 0; t < end; t++) {
		const here = tasks.map((x) => x.id).filter((x) => t >= begins[x] && at[x] < work[x].length);
		const waiting = here.filter((x) => work[x][at[x]] === 'l' && holder && holder !== x);
		const able = here.filter((x) => !waiting.includes(x));
		// tasks are sorted by priority, so the first one is the highest.
		const runs = inherit && holder && waiting.length && able.includes(holder) ? holder : able[0];
		for (const { id } of tasks) {
			if (id === runs) continue;
			lanes[id].push(waiting.includes(id) ? 'waits' : here.includes(id) ? 'ready' : 'off');
		}
		if (!runs) continue;
		const locked = work[runs][at[runs]] === 'l';
		if (locked) holder = runs;
		lanes[runs].push(locked ? 'holds' : 'runs');
		at[runs]++;
		if (holder === runs && work[runs][at[runs]] !== 'l') holder = undefined;
		if (runs === 'bus' && at.bus === work.bus.length) busDone = t + 1;
	}
	return { lanes, busDone, inTime: busDone <= deadline };
}

/** Neighbouring pieces of the same kind, for drawing. */
export function spans(lane: Doing[]): { doing: Doing; from: number; length: number }[] {
	const out: { doing: Doing; from: number; length: number }[] = [];
	lane.forEach((doing, t) => {
		const last = out.at(-1);
		if (last?.doing === doing) last.length++;
		else out.push({ doing, from: t, length: 1 });
	});
	return out.filter((s) => s.doing !== 'off');
}

export function missionSays(inherit: boolean, course: Course): string {
	if (inherit) {
		return 'As soon as Bus waits, Weather gets its high priority on loan. Radio cannot push in, Weather is quickly done with the lock, and Bus has its turn. After that everybody has their own priority again.';
	}
	return course.inTime
		? 'Bus has the highest priority, but it waits for the lock of Weather. Weather cannot go on, because Radio is more important. So Bus waits for Radio, which it has nothing to do with. This time it is still in time.'
		: 'Radio has more to do, and Bus waits all that time, although it is the most important one. It is not done at the end of its time. The watchdog takes that for a crash and starts the computer anew.';
}
