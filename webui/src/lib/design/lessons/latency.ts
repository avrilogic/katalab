/**
 * The model of the lesson "Where the time goes". The times are rough orders of
 * magnitude for today's servers; real hardware differs by a factor of a few.
 */

export const steps = [
	{ id: 'memory', name: 'Read a value from memory', ns: 100 },
	{ id: 'memory-mb', name: 'Read 1 MB from memory', ns: 10_000 },
	{ id: 'ssd', name: 'Random read from an SSD', ns: 100_000 },
	{ id: 'dc', name: 'Round trip in a data centre', ns: 500_000 },
	{ id: 'ssd-mb', name: 'Read 1 MB from an SSD', ns: 1_000_000 },
	{ id: 'seek', name: 'Seek on a spinning disk', ns: 10_000_000 },
	{ id: 'network-mb', name: 'Send 1 MB over 1 Gbit/s', ns: 10_000_000 },
	{ id: 'continent', name: 'Round trip between continents', ns: 150_000_000 }
] as const;
export type StepId = (typeof steps)[number]['id'];

/** Where the data of one call is: the steps that call takes. */
export const sources = [
	{ id: 'cache', name: 'Cache in memory', path: ['dc', 'memory'] },
	{ id: 'ssd', name: 'Database on SSD', path: ['dc', 'ssd', 'ssd', 'ssd'] },
	{ id: 'disk', name: 'Database on disk', path: ['dc', 'seek', 'seek', 'seek'] },
	{ id: 'far', name: 'Service on another continent', path: ['continent', 'ssd', 'ssd', 'ssd'] }
] as const satisfies readonly { id: string; name: string; path: readonly StepId[] }[];
export type SourceId = (typeof sources)[number]['id'];

export const calls = [
	{ id: '1', name: '1', n: 1 },
	{ id: '5', name: '5', n: 5 },
	{ id: '20', name: '20', n: 20 }
] as const;

/** About where people start to notice a wait. */
export const noticeMs = 100;

export function step(id: StepId) {
	return steps.find((s) => s.id === id)!;
}

export interface Use {
	id: StepId;
	name: string;
	ns: number;
	/** How often the page takes this step. */
	times: number;
	/** Time of all of them together, in ns. */
	totalNs: number;
}

export interface Outcome {
	uses: Use[];
	/** Time of one call, in ns. */
	callNs: number;
	/** Time of the page with its calls one after another, in ns. */
	totalNs: number;
	noticed: boolean;
}

export function outcome(source: SourceId, n: number): Outcome {
	const path: readonly StepId[] = sources.find((s) => s.id === source)!.path;
	const uses: Use[] = [];
	for (const id of new Set(path)) {
		const s = step(id);
		const times = path.filter((p) => p === id).length * n;
		uses.push({ id, name: s.name, ns: s.ns, times, totalNs: times * s.ns });
	}
	const callNs = path.reduce((sum, id) => sum + step(id).ns, 0);
	const totalNs = callNs * n;
	return { uses, callNs, totalNs, noticed: totalNs / 1e6 >= noticeMs };
}

/** Where a time sits on a scale from 10 ns to 1 s that grows by ten each step: 0 to 1. */
export function logPosition(ns: number): number {
	return Math.max(0, Math.min(1, (Math.log10(ns) - 1) / 8));
}

/** A time in the unit that reads best. */
export function time(ns: number): string {
	const [v, u] = ns >= 1e9 ? [ns / 1e9, 's'] : ns >= 1e6 ? [ns / 1e6, 'ms'] : ns >= 1e3 ? [ns / 1e3, 'µs'] : [ns, 'ns'];
	const text = v >= 100 ? Math.round(v).toLocaleString('en-US') : String(Math.round(v * 10) / 10);
	return `${text} ${u}`;
}
