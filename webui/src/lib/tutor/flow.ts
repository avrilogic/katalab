import type { TutorFlow } from '#lib/gen/katalab/v1/tutor_pb.js';

export interface Place {
	text: string;
	choice: boolean;
	/** In columns from the left and rows from the top; 0.5 is the middle of the first. */
	x: number;
	row: number;
}
export interface Way {
	from: number;
	to: number;
	text: string;
	/** It leads up or stays, so it goes around at the side. */
	back: boolean;
	/** Where it passes the rows between, beside the nodes there. */
	via: { x: number; row: number }[];
}
export interface Drawing {
	places: Place[];
	ways: Way[];
	rows: number;
	columns: number;
}

/** The width of a lane in columns. */
const lane = 0.3;

/**
 * Puts the nodes into rows: each below all that lead to it, except for ways
 * back. Nodes nobody leads to stand in the first row. A way over several rows
 * gets a lane beside the nodes in between; ways to the same node share it.
 */
export function layoutOf(flow: Pick<TutorFlow, 'nodes' | 'edges'>): Drawing {
	const count = flow.nodes.length;
	const edges = flow.edges.filter((e) => e.from >= 0 && e.to >= 0 && e.from < count && e.to < count);

	// Going through from the start, an edge to a node that is still open leads back.
	const back = new Set<number>();
	const state = new Array<'open' | 'done' | undefined>(count);
	const visit = (n: number) => {
		state[n] = 'open';
		edges.forEach((e, i) => {
			if (e.from !== n) return;
			if (state[e.to] === 'open') back.add(i);
			else if (!state[e.to]) visit(e.to);
		});
		state[n] = 'done';
	};
	for (let n = 0; n < count; n++) if (!state[n]) visit(n);

	// Without the ways back there is no circle, so this ends.
	const row = new Array<number>(count).fill(0);
	for (let round = 0; round < count; round++) {
		edges.forEach((e, i) => {
			if (!back.has(i)) row[e.to] = Math.max(row[e.to]!, row[e.from]! + 1);
		});
	}

	const rows = Math.max(0, ...row) + 1;
	// A slot is a node or the lane to one. From the top, because a lane stands on
	// the side that its way comes from.
	const slots = Array.from({ length: rows }, (_, r) => flow.nodes.map((_, n) => n).filter((n) => row[n] === r).map((n) => ({ to: n, lane: false })));
	const widthOf = (list: { lane: boolean }[]) => list.reduce((sum, s) => sum + (s.lane ? lane : 1), 0);
	const centre = (list: { lane: boolean }[], i: number) => (widthOf(list.slice(0, i)) + widthOf([list[i]!]) / 2) / widthOf(list);
	slots.forEach((list, r) => {
		edges.forEach((e, i) => {
			if (back.has(i) || row[e.from]! >= r || row[e.to]! <= r || list.some((s) => s.lane && s.to === e.to)) return;
			const above = slots[row[e.from]!]!;
			const left = centre(above, above.findIndex((s) => !s.lane && s.to === e.from)) < 0.5;
			list.splice(left ? 0 : list.length, 0, { to: e.to, lane: true });
		});
	});
	const columns = Math.max(1, ...slots.map(widthOf));
	const at = (r: number, to: number, isLane: boolean) => {
		const list = slots[r]!;
		return centre(list, list.findIndex((s) => s.to === to && s.lane === isLane)) * columns;
	};

	return {
		rows,
		columns,
		places: flow.nodes.map((node, n) => ({ text: node.text, choice: node.choice, row: row[n]!, x: at(row[n]!, n, false) })),
		ways: edges.map((e, i) => {
			const between = back.has(i) ? 0 : row[e.to]! - row[e.from]! - 1;
			const via = Array.from({ length: between }, (_, k) => row[e.from]! + 1 + k).map((r) => ({ row: r, x: at(r, e.to, true) }));
			return { from: e.from, to: e.to, text: e.text, back: back.has(i), via };
		})
	};
}
