// The roadmap of a problems course (spec 009, story 4): patterns as a graph
// of prerequisites. Nothing is locked; the graph only recommends.
import { WorkState } from '#lib/gen/katalab/v1/course_pb.js';
import type { Lesson } from './learn.svelte.js';

export type PatternState = 'done' | 'next' | 'started' | 'open';

export interface Node {
	lesson: Lesson;
	depth: number;
	/** Place in its row, from 0. */
	column: number;
	solved: number;
	state: PatternState;
	x: number;
	y: number;
}

export const box = { width: 200, height: 64, gapX: 20, gapY: 44 };

/** Lays the patterns out in rows by the length of their longest chain of prerequisites. */
export function roadmap(lessons: Lesson[]): { nodes: Node[]; edges: [Node, Node][]; width: number; height: number } {
	const byId = new Map(lessons.map((l) => [l.id, l]));
	const depths = new Map<string, number>();
	const depthOf = (l: Lesson, seen = new Set<string>()): number => {
		const known = depths.get(l.id);
		if (known !== undefined) return known;
		if (seen.has(l.id)) return 0; // a cycle would be a mistake of the course; do not loop
		seen.add(l.id);
		const before = l.requires.map((r) => byId.get(r)).filter((x) => x !== undefined);
		const d = before.length ? 1 + Math.max(...before.map((b) => depthOf(b, seen))) : 0;
		depths.set(l.id, d);
		return d;
	};
	const solvedOf = (l: Lesson) => l.exercises.filter((e) => e.state === WorkState.SOLVED).length;
	const done = (l: Lesson) => l.exercises.length > 0 && solvedOf(l) === l.exercises.length;
	const rows: Lesson[][] = [];
	for (const l of lessons) (rows[depthOf(l)] ??= []).push(l);
	const widest = Math.max(1, ...rows.map((r) => r?.length ?? 0));
	const width = widest * (box.width + box.gapX) - box.gapX;
	const nodes: Node[] = [];
	rows.forEach((row, depth) => {
		const rowWidth = row.length * (box.width + box.gapX) - box.gapX;
		row.forEach((lesson, column) => {
			const solved = solvedOf(lesson);
			const ready = lesson.requires.every((r) => {
				const b = byId.get(r);
				return !b || done(b);
			});
			const state: PatternState = done(lesson) ? 'done' : ready ? 'next' : solved > 0 || lesson.exercises.some((e) => e.state === WorkState.STARTED) ? 'started' : 'open';
			nodes.push({
				lesson,
				depth,
				column,
				solved,
				state,
				x: (width - rowWidth) / 2 + column * (box.width + box.gapX),
				y: depth * (box.height + box.gapY)
			});
		});
	});
	const nodeOf = new Map(nodes.map((n) => [n.lesson.id, n]));
	const edges: [Node, Node][] = [];
	for (const n of nodes) for (const r of n.lesson.requires) if (nodeOf.has(r)) edges.push([nodeOf.get(r)!, n]);
	return { nodes, edges, width, height: rows.length * (box.height + box.gapY) - box.gapY };
}

/** The problems of a pattern, easy first. */
export function byDifficulty<T extends { difficulty: string }>(list: T[]): T[] {
	const rank: Record<string, number> = { easy: 0, medium: 1, hard: 2 };
	return [...list].sort((a, b) => (rank[a.difficulty] ?? 3) - (rank[b.difficulty] ?? 3));
}
