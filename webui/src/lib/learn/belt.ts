/** The belts with the share of solved exercises each one needs. */
export const belts = [
	{ id: 'white', name: 'White belt', from: 0 },
	{ id: 'yellow', name: 'Yellow belt', from: 0.1 },
	{ id: 'orange', name: 'Orange belt', from: 0.25 },
	{ id: 'green', name: 'Green belt', from: 0.4 },
	{ id: 'blue', name: 'Blue belt', from: 0.55 },
	{ id: 'brown', name: 'Brown belt', from: 0.75 },
	{ id: 'black', name: 'Black belt', from: 1 }
] as const;

export type Belt = (typeof belts)[number];

export function beltOf(solved: number, total: number): Belt {
	const share = total ? solved / total : 0;
	return belts.findLast((b) => share >= b.from)!;
}

/** The belt after this one, and how many exercises it still takes. */
export function nextBelt(solved: number, total: number): { belt: Belt; left: number } | undefined {
	const belt = belts[belts.indexOf(beltOf(solved, total)) + 1];
	return belt && { belt, left: Math.ceil(belt.from * total) - solved };
}
