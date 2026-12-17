// Spec 008, stories 1 and 2: concepts on everything, and the concept map.
import { readFileSync } from 'node:fs';
import { Code } from '@connectrpc/connect';
import { describe, expect, inject, it } from 'vitest';
import { WorkState } from '../../src/lib/gen/katalab/v1/course_pb.js';
import { Certainty, ConceptStep } from '../../src/lib/gen/katalab/v1/practice_pb.js';
import { RunVerdict } from '../../src/lib/gen/katalab/v1/run_pb.js';
import { agree, ask, Browser, check, newPerson, refused, withTutor } from './client.js';

const file = (path: string) => readFileSync(new URL(`../../../backend/exercises/${path}`, import.meta.url), 'utf8');

async function catalogue(b: Browser) {
	const res = await b.courses.listCourses({});
	const all = res.courses.flatMap((c) => c.lessons.flatMap((l) => l.exercises.map((e) => ({ ...e, course: c.id }))));
	return { ...res, all };
}

describe('concepts', () => {
	it('come with explanations and areas, for guests too', async () => {
		const { areas, concepts } = await catalogue(new Browser());
		const lifetimes = concepts.find((c) => c.id === 'lifetimes');
		expect(lifetimes).toMatchObject({ name: 'Lifetimes', areaId: 'memory' });
		expect(lifetimes!.explanation).not.toBe('');
		for (const c of concepts) expect(areas.map((a) => a.id)).toContain(c.areaId);
	});

	it('are named by every exercise, one to three, the main one first', async () => {
		const { all, concepts } = await catalogue(new Browser());
		const ids = new Set(concepts.map((c) => c.id));
		expect(all.length).toBe(175);
		for (const e of all) {
			expect(e.concepts.length, e.id).toBeGreaterThanOrEqual(1);
			expect(e.concepts.length, e.id).toBeLessThanOrEqual(3);
			for (const k of e.concepts) expect(ids.has(k), `${e.id}: ${k}`).toBe(true);
		}
		const { exercise } = await new Browser().courses.getExercise({ id: 'rustlings/lifetimes1' });
		expect(exercise!.concepts[0]).toBe('lifetimes');
	});

	it('show the same idea in both courses', async () => {
		const { all } = await catalogue(new Browser());
		for (const concept of ['pointers', 'lifetimes', 'heap', 'error-handling']) {
			const courses = new Set(all.filter((e) => e.concepts.includes(concept)).map((e) => e.course));
			expect([...courses].sort(), concept).toEqual(['clings', 'rustlings']);
		}
	});
});

describe('the concept map', () => {
	it('is for members only', async () => {
		const g = new Browser();
		await refused(g.practice.getConceptMap({}), Code.Unauthenticated);
		await refused(g.practice.resetConcept({ conceptId: '' }), Code.Unauthenticated);
		await refused(g.practice.noteHint({ exerciseId: 'rustlings/if1' }), Code.Unauthenticated);
	});

	it('is empty for somebody new and refuses what does not exist', async () => {
		const me = (await newPerson()).browser;
		expect(await me.practice.getConceptMap({})).toMatchObject({ levels: [], gains: [] });
		await refused(me.practice.noteHint({ exerciseId: 'rustlings/none' }), Code.NotFound);
		await refused(me.practice.resetConcept({ conceptId: 'none' }), Code.NotFound);
	});

	it('counts questions to the tutor, never their text', async () => {
		await withTutor();
		const me = (await newPerson()).browser;
		await agree(me, 'rustlings/if1');
		await ask(me, 'what is wrong?');
		const { levels } = await me.practice.getConceptMap({});
		const flow = levels.find((l) => l.conceptId === 'control-flow');
		expect(flow).toMatchObject({ step: ConceptStep.NEW });
		expect(flow!.reasons).toContain('Asked the tutor once before solving.');
		expect(levels.flatMap((l) => l.reasons).join(' ')).not.toContain('what is wrong');
	});
});

describe.runIf(inject('hasRunner'))('the concept map after runs', () => {
	const moves = ['move_semantics1', 'move_semantics2', 'move_semantics3'];

	it('shows strong and weak concepts with their reasons, privately, and starts again', async () => {
		const me = (await newPerson()).browser;
		for (const m of moves) {
			const r = await check(me, `rustlings/${m}`, file(`rustlings/06_move_semantics/${m}.solution.rs`));
			expect(r.verdict, m).toBe(RunVerdict.SOLVED);
		}
		await me.practice.noteHint({ exerciseId: 'rustlings/lifetimes1' });
		for (let i = 0; i < 3; i++) await check(me, 'rustlings/lifetimes1', file('rustlings/16_lifetimes/lifetimes1.rs'));

		let map = await me.practice.getConceptMap({});
		const own = map.levels.find((l) => l.conceptId === 'ownership')!;
		const life = map.levels.find((l) => l.conceptId === 'lifetimes')!;
		expect(own).toMatchObject({ step: ConceptStep.MASTERED, certainty: Certainty.HIGH, value: 1, fading: false });
		expect(own.reasons).toContain('Solved 3 of 3 at the first try.');
		expect(own.lastPractice).toBeDefined();
		expect(life).toMatchObject({ step: ConceptStep.LEARNING, value: 0, certainty: Certainty.LOW });
		expect(life.reasons).toEqual(expect.arrayContaining(['Not solved yet: 1 exercise, after 3 failed runs.', 'Opened the hint on 1 exercise.']));
		// Where to gain most: lifetimes, not ownership.
		expect(map.gains).toContain('lifetimes');
		expect(map.gains).not.toContain('ownership');
		// Fading needs weeks; the rule's tests (practice/level_test.go) cover it.

		// Nobody else sees it.
		expect((await (await newPerson()).browser.practice.getConceptMap({})).levels).toEqual([]);

		// One concept again: gone from the map until the next action, still solved.
		await me.practice.resetConcept({ conceptId: 'ownership' });
		map = await me.practice.getConceptMap({});
		expect(map.levels.map((l) => l.conceptId)).not.toContain('ownership');
		expect(map.levels.map((l) => l.conceptId)).toContain('lifetimes');
		const { all } = await catalogue(me);
		for (const m of moves) expect(all.find((e) => e.id === `rustlings/${m}`)!.state).toBe(WorkState.SOLVED);

		// The whole map again.
		await me.practice.resetConcept({ conceptId: '' });
		expect((await me.practice.getConceptMap({})).levels).toEqual([]);
		await check(me, 'rustlings/lifetimes1', file('rustlings/16_lifetimes/lifetimes1.solution.rs'));
		const after = (await me.practice.getConceptMap({})).levels.find((l) => l.conceptId === 'lifetimes')!;
		expect(after).toMatchObject({ value: 1 });
		expect(after.reasons).toEqual(expect.arrayContaining(['Solved 1 of 1 at the first try.', 'Started again today.']));
	});

	it('counts what was solved before attempts were counted, and nothing of guests', async () => {
		const g = new Browser();
		const id = 'clings/11_pointers/deref';
		expect((await check(g, id, file('clings/11_pointers/deref.solution.c'))).verdict).toBe(RunVerdict.SOLVED);
		const p = await newPerson();
		await g.accounts.signIn({ email: p.email, password: p.password });
		await g.courses.adoptGuest({});
		const pointers = (await g.practice.getConceptMap({})).levels.find((l) => l.conceptId === 'pointers')!;
		expect(pointers.reasons).toContain('Solved 1 before KataLab counted attempts.');
		expect(pointers.value).toBeCloseTo(0.7);
	});
});
