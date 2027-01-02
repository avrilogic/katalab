import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { WorkState } from '#lib/gen/katalab/v1/course_pb.js';
import { explainers } from '#lib/explain/explainers.js';
import type { Course, Summary } from '#lib/learn/learn.svelte.js';
import { exercisesOf, explainersAbout, grouped } from './practice.js';

const tagged = JSON.parse(readFileSync('../backend/exercises/explainers.json', 'utf8')) as { id: string; concepts: string[] }[];
const tags = new Map(tagged.map((x) => [x.id, x.concepts]));

function course(id: string, tags: string[][]): Course {
	const all: Summary[] = tags.map((concepts, i) => ({
		id: `${id}/e${i}`,
		name: `e${i}`,
		description: '',
		lesson: 'l',
		course: id,
		state: WorkState.UNTOUCHED,
		concepts,
		difficulty: '',
		item: ''
	}));
	return { id, name: id, description: '', origin: '', license: '', credits: '', next: '', kind: 'exercises', languages: [], lessons: [{ id: 'l', name: 'l', exercises: all, requires: [], intro: '' }], all };
}

describe('concepts', () => {
	it('are named for the same explainers in the backend and here', () => {
		// The backend checks that they are known concepts (backend/crates/content/tests).
		expect(tagged.map((x) => x.id).sort()).toEqual(explainers.map((e) => e.id).sort());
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
		const list = explainersAbout('threads', tags);
		expect(list.map((e) => e.id)).toEqual(['threads', 'deadlock']);
		expect(explainersAbout('undefined-behaviour', tags)[0]!.id).toBe('optimizer');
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
