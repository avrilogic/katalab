/** The model of the lesson "CDNs": users in four regions, one origin, and edge servers near the users. */

export const requests = 20_000; // a second, from all regions
export const originLimit = 5_000; // requests a second the origin can take
export const originMs = 20; // time the origin needs to answer
export const edgeMs = 15; // round trip from a user to the edge in their region, with the answer

export const regions = [
	{ id: 'eu', name: 'Europe', share: 0.35 },
	{ id: 'na', name: 'North America', share: 0.3 },
	{ id: 'as', name: 'Asia', share: 0.25 },
	{ id: 'sa', name: 'South America', share: 0.1 }
] as const;
export type RegionId = (typeof regions)[number]['id'];

/** Round trip in ms between two regions. */
const trips: Record<string, number> = {
	'eu-eu': 20,
	'eu-na': 90,
	'eu-sa': 190,
	'eu-as': 240,
	'na-na': 20,
	'na-sa': 130,
	'na-as': 180,
	'sa-sa': 20,
	'as-sa': 310,
	'as-as': 20
};
export function roundTrip(a: RegionId, b: RegionId): number {
	return trips[`${a}-${b}`] ?? trips[`${b}-${a}`]!;
}

export const origins = [
	{ id: 'eu', name: 'Europe' },
	{ id: 'na', name: 'North America' },
	{ id: 'as', name: 'Asia' }
] as const;
export const cdns = [
	{ id: 'off', name: 'No CDN' },
	{ id: 'on', name: 'With a CDN' }
] as const;
export const hitRates = [
	{ id: '50', name: '50 %', rate: 0.5 },
	{ id: '80', name: '80 %', rate: 0.8 },
	{ id: '95', name: '95 %', rate: 0.95 },
	{ id: '99', name: '99 %', rate: 0.99 }
] as const;

export interface RegionOutcome {
	id: RegionId;
	name: string;
	/** Average time of a request in ms. */
	ms: number;
	/** The same without a CDN, to compare. */
	withoutMs: number;
}

export interface Outcome {
	regions: RegionOutcome[];
	/** Average over all users, weighted by their share. */
	averageMs: number;
	/** Requests a second that reach the origin. */
	originLoad: number;
	overloaded: boolean;
}

/**
 * Without a CDN every request goes to the origin. With one, the edge in the
 * user's region answers a hit itself; a miss goes on from the edge to the
 * origin, and the edge keeps the answer for the next user.
 */
export function outcome(origin: RegionId, cdn: boolean, hitRate: number): Outcome {
	const hit = cdn ? hitRate : 0;
	const list = regions.map((r): RegionOutcome => {
		const withoutMs = roundTrip(r.id, origin) + originMs;
		const ms = cdn ? hit * edgeMs + (1 - hit) * (edgeMs + roundTrip(r.id, origin) + originMs) : withoutMs;
		return { id: r.id, name: r.name, ms, withoutMs };
	});
	const originLoad = requests * (1 - hit);
	return {
		regions: list,
		averageMs: regions.reduce((sum, r, i) => sum + r.share * list[i]!.ms, 0),
		originLoad,
		overloaded: originLoad > originLimit
	};
}
