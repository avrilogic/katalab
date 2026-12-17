/** The model of the lesson "Replication and partitions": three copies of the data, and a network that can break. */

export const nodes = ['A', 'B', 'C'] as const;
export type Node = (typeof nodes)[number];
/** A leads when all is well. */
export const leader: Node = 'A';

export const cuts = [
	{ id: 'none', name: 'No cut', sides: [['A', 'B', 'C']] },
	{ id: 'follower', name: 'C cut off', sides: [['A', 'B'], ['C']] },
	{ id: 'leader', name: 'A (the leader) cut off', sides: [['A'], ['B', 'C']] },
	{ id: 'all', name: 'All apart', sides: [['A'], ['B'], ['C']] }
] as const satisfies readonly {
	id: string;
	name: string;
	sides: readonly (readonly Node[])[];
}[];
export type CutId = (typeof cuts)[number]['id'];

export const modes = [
	{ id: 'cp', name: 'Strong: majority (CP)' },
	{ id: 'ap', name: 'Eventual (AP)' }
] as const;
export type Mode = (typeof modes)[number]['id'];

/** fresh: sees every write; stale: may miss writes made on another side; refused: no answer. */
export type ReadResult = 'fresh' | 'stale' | 'refused';
/** ok: stored on a majority; merged: accepted here and merged with the other side later; refused: no write. */
export type WriteResult = 'ok' | 'merged' | 'refused';

export interface Side {
	nodes: readonly Node[];
	/** The node that takes writes on this side, if any. */
	leader: Node | null;
	/** A new leader was chosen because the old one is on another side. */
	newLeader: boolean;
	reads: ReadResult;
	writes: WriteResult;
}

export interface Outcome {
	sides: Side[];
	/** Share of the clients that get answers, with the clients spread evenly over the nodes. */
	served: number;
	/** Two sides take writes at the same time: they may conflict and must be merged later. */
	conflicts: boolean;
}

/**
 * Strong (CP): a write counts once a majority of all three nodes (two) has
 * it, and reads go through the leader of that majority. A side without a
 * majority refuses both, so no one sees old data. Eventual (AP): every node
 * answers and takes writes on its own; the sides drift apart and are merged
 * when the network is whole again.
 */
export function outcome(cut: CutId, mode: Mode): Outcome {
	const parts: readonly (readonly Node[])[] = cuts.find((c) => c.id === cut)!.sides;
	const split = parts.length > 1;
	const majority = Math.floor(nodes.length / 2) + 1;
	const sides = parts.map((list): Side => {
		if (mode === 'cp') {
			if (list.length < majority)
				return {
					nodes: list,
					leader: null,
					newLeader: false,
					reads: 'refused',
					writes: 'refused'
				};
			const head = list.includes(leader) ? leader : list[0]!;
			return {
				nodes: list,
				leader: head,
				newLeader: head !== leader,
				reads: 'fresh',
				writes: 'ok'
			};
		}
		return {
			nodes: list,
			leader: null,
			newLeader: false,
			reads: split ? 'stale' : 'fresh',
			writes: split ? 'merged' : 'ok'
		};
	});
	const servedNodes = sides.filter((s) => s.reads !== 'refused').reduce((sum, s) => sum + s.nodes.length, 0);
	return {
		sides,
		served: servedNodes / nodes.length,
		conflicts: sides.filter((s) => s.writes === 'merged').length > 1
	};
}
