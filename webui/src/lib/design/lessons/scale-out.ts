/** The model of the lesson "From one server to many": tiers that fill up as the load grows. */

/** Share of requests that only read. */
export const readShare = 0.9;

export const loads = [
	{ id: '100', name: '100', rps: 100 },
	{ id: '400', name: '400', rps: 400 },
	{ id: '1200', name: '1,200', rps: 1_200 },
	{ id: '4000', name: '4,000', rps: 4_000 }
] as const;

export const stages = [
	{ id: 'one', name: 'One server' },
	{ id: 'split', name: 'Own database' },
	{ id: 'lb', name: 'Load balancer' },
	{ id: 'replicas', name: 'Read replicas' }
] as const;
export type Stage = (typeof stages)[number]['id'];

interface Spec {
	id: string;
	name: string;
	count: number;
	/** Requests a second one instance takes at 100 % busy. */
	capacity: number;
	/** Time one request needs when the instance is idle, in ms. */
	serviceMs: number;
	/** Share of all requests that reach this tier. */
	share: number;
}

const lb: Spec = { id: 'lb', name: 'Load balancer', count: 1, capacity: 20_000, serviceMs: 0.5, share: 1 };
const app = (count: number): Spec => ({ id: 'app', name: count === 1 ? 'App server' : 'App servers', count, capacity: 500, serviceMs: 20, share: 1 });
const db: Spec = { id: 'db', name: 'Database', count: 1, capacity: 1_500, serviceMs: 5, share: 1 };

const plans: Record<Stage, Spec[]> = {
	one: [{ id: 'one', name: 'Server with app and database', count: 1, capacity: 300, serviceMs: 25, share: 1 }],
	split: [app(1), db],
	lb: [lb, app(4), db],
	replicas: [
		lb,
		app(10),
		{ ...db, id: 'primary', name: 'Primary database (writes)', share: 1 - readShare },
		{ ...db, id: 'replicas', name: 'Read replicas', count: 3, share: readShare }
	]
};

export interface Tier extends Spec {
	/** Requests a second on the whole tier. */
	load: number;
	/** How busy each instance is: 1 is full. */
	utilisation: number;
	/** Time a request spends here, in ms: Infinity when the tier is over its limit. */
	ms: number;
}

/**
 * Time in a tier as a single queue: the service time grows as 1 / (1 − busy).
 * At 50 % busy a request takes twice as long as alone, at 90 % ten times.
 */
export function waitMs(serviceMs: number, utilisation: number): number {
	return utilisation >= 1 ? Infinity : serviceMs / (1 - utilisation);
}

export function tiers(stage: Stage, rps: number): Tier[] {
	return plans[stage].map((s) => {
		const load = rps * s.share;
		const utilisation = load / s.count / s.capacity;
		// A request reads from one of the two databases: the time counts by its share.
		return { ...s, load, utilisation, ms: waitMs(s.serviceMs, utilisation) };
	});
}

export interface Outcome {
	tiers: Tier[];
	/** The busiest tier: the one that saturates first. */
	bottleneck: Tier;
	overloaded: boolean;
	/** Average time of a request in ms; Infinity when a tier is over its limit. */
	ms: number;
}

export function outcome(stage: Stage, rps: number): Outcome {
	const list = tiers(stage, rps);
	const bottleneck = list.reduce((a, b) => (b.utilisation > a.utilisation ? b : a));
	const ms = list.reduce((sum, t) => sum + (t.share < 1 ? t.share * t.ms : t.ms), 0);
	return { tiers: list, bottleneck, overloaded: bottleneck.utilisation >= 1, ms };
}

/** Requests a second a stage takes before its first tier is full. */
export function ceiling(stage: Stage): number {
	return Math.min(...plans[stage].map((s) => (s.count * s.capacity) / s.share));
}
