import { describe, expect, it } from 'vitest';
import { WorkState } from '#lib/gen/katalab/v1/course_pb.js';
import type { Lesson, Summary } from './learn.svelte.js';
import { byDifficulty, roadmap } from './roadmap.js';

const problem = (id: string, state = WorkState.UNTOUCHED, difficulty = 'easy'): Summary => ({
	id, name: id, description: '', lesson: '', course: 'algorithms', state, concepts: [], difficulty, item: ''
});
const lesson = (id: string, requires: string[], exercises: Summary[]): Lesson => ({ id, name: id, requires, intro: '', exercises });

describe('the roadmap', () => {
	const lessons = (twoPointersDone: boolean) => [
		lesson('arrays', [], [problem('a', WorkState.SOLVED)]),
		lesson('two-pointers', ['arrays'], [problem('b', twoPointersDone ? WorkState.SOLVED : WorkState.STARTED)]),
		lesson('stack', ['arrays'], [problem('c')]),
		lesson('window', ['two-pointers'], [problem('d')]),
		lesson('linked', ['two-pointers'], [problem('e')])
	];

	it('lays patterns out in rows by their prerequisites', () => {
		const r = roadmap(lessons(false));
		expect(r.nodes.map((n) => [n.lesson.id, n.depth])).toEqual([
			['arrays', 0], ['two-pointers', 1], ['stack', 1], ['window', 2], ['linked', 2]
		]);
		expect(r.edges.map(([a, b]) => `${a.lesson.id}>${b.lesson.id}`)).toEqual(['arrays>two-pointers', 'arrays>stack', 'two-pointers>window', 'two-pointers>linked']);
		expect(r.nodes.find((n) => n.lesson.id === 'arrays')!.x).toBeGreaterThan(0);
	});

	it('recommends what follows a finished pattern', () => {
		const state = (done: boolean) => Object.fromEntries(roadmap(lessons(done)).nodes.map((n) => [n.lesson.id, n.state]));
		expect(state(false)).toEqual({ arrays: 'done', 'two-pointers': 'next', stack: 'next', window: 'open', linked: 'open' });
		// Finish two pointers: sliding window and linked list light up.
		expect(state(true)).toMatchObject({ 'two-pointers': 'done', window: 'next', linked: 'next' });
	});

	it('lists the problems of a pattern by difficulty', () => {
		const list = [problem('x', 0, 'hard'), problem('y', 0, 'easy'), problem('z', 0, 'medium')];
		expect(byDifficulty(list).map((p) => p.id)).toEqual(['y', 'z', 'x']);
	});
});
