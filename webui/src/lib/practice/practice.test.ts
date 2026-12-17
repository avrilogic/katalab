import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { WorkState } from '#lib/gen/katalab/v1/course_pb.js';
import { explainers } from '#lib/explain/explainers.js';
import type { Course, Summary } from '#lib/learn/learn.svelte.js';
import { exercisesOf, explainersAbout, grouped } from './practice.js';

const known = JSON.parse(readFileSync('../backend/exercises/concepts.json', 'utf8')) as {
	areas: { id: string }[];
	concepts: { id: string; area: string }[];
};

function course(id: string, tags: string[][]): Course {
	const all: Summary[] = tags.map((concepts, i) => ({
		id: `${id}/e${i}`,
		name: `e${i}`,
		description: '',
		lesson: 'l',
		course: id,
		state: WorkState.UNTOUCHED,
		concepts
	}));
	return { id, name: id, description: '', origin: '', license: '', credits: '', next: '', lessons: [{ id: 'l', name: 'l', exercises: all }], all };
}

describe('concepts', () => {
	it('of every explainer are known, one to three', () => {
		const ids = new Set(known.concepts.map((c) => c.id));
		for (const e of explainers) {
			expect(e.concepts.length, e.id).toBeGreaterThan(0);
			expect(e.concepts.length, e.id).toBeLessThanOrEqual(3);
			for (const c of e.concepts) expect(ids.has(c), `${e.id}: ${c}`).toBe(true);
		}
	});

	it('show the exercises of both courses', () => {
		const rust = course('rustlings', [['ownership'], ['pointers', 'borrowing'], ['threads']]);
		const c = course('clings', [['pointers'], ['heap', 'pointers']]);
		const found = exercisesOf('pointers', [rust, c]);
		expect(found.map((f) => f.course.id)).toEqual(['rustlings', 'clings']);
		expect(found[1]!.exercises.map((t) => [t.exercise.id, t.main])).toEqual([
			['clings/e0', true],
			['clings/e1', false]
		]);
		expect(exercisesOf('async', [rust, c])).toEqual([]);
	});

	it('list the explainers about a concept first', () => {
		const list = explainersAbout('threads');
		expect(list.map((e) => e.id)).toEqual(['threads', 'deadlock']);
		expect(explainersAbout('undefined-behaviour')[0]!.id).toBe('optimizer');
	});

	it('are grouped by area, without empty areas', () => {
		const areas = [
			{ id: 'memory', name: 'Memory', about: '' },
			{ id: 'design', name: 'Design', about: '' }
		];
		const g = grouped(areas, [{ id: 'ownership', name: 'Ownership', area: 'memory', explanation: '' }]);
		expect(g.map((x) => [x.area.id, x.concepts.length])).toEqual([['memory', 1]]);
	});
});
