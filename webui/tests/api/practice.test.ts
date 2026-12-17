// Spec 008, stories 1 and 2: concepts on everything, and the concept map.
import { readFileSync } from 'node:fs';
import { Code } from '@connectrpc/connect';
import { describe, expect, inject, it } from 'vitest';
import { WorkState } from '../../src/lib/gen/katalab/v1/course_pb.js';
import { Certainty, ConceptStep, TodayKind, TodayState, TodayWhy } from '../../src/lib/gen/katalab/v1/practice_pb.js';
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

const today = () => {
	const d = new Date();
	return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
};

describe('what matters', () => {
	it('starts in the middle, is checked and saved against its version', async () => {
		const me = (await newPerson()).browser;
		const fresh = await me.practice.getProfile({});
		expect(fresh).toMatchObject({ saved: false, version: 0n, profile: { minutes: 20, language: 'both', importance: {} } });
		const profile = { importance: { concurrency: 4, memory: 0 }, minutes: 10, language: 'rust', streak: true };
		await refused(me.practice.saveProfile({ profile: { ...profile, minutes: 30 }, version: 0n }), Code.InvalidArgument);
		await refused(me.practice.saveProfile({ profile: { ...profile, importance: { cooking: 2 } }, version: 0n }), Code.InvalidArgument);
		await refused(me.practice.saveProfile({ profile: { ...profile, importance: { memory: 5 } }, version: 0n }), Code.InvalidArgument);
		expect((await me.practice.saveProfile({ profile, version: 0n })).version).toBe(1n);
		await refused(me.practice.saveProfile({ profile, version: 0n }), Code.Aborted);
		expect(await me.practice.getProfile({})).toMatchObject({ saved: true, version: 1n, profile });
		// Nobody else's.
		expect((await (await newPerson()).browser.practice.getProfile({})).saved).toBe(false);
		await refused(new Browser().practice.getProfile({}), Code.Unauthenticated);
	});
});

describe("today's list", () => {
	it('starts with the first exercises of the chosen language and one explainer', async () => {
		const me = (await newPerson()).browser;
		await me.practice.saveProfile({ profile: { importance: {}, minutes: 20, language: 'c', streak: true }, version: 0n });
		const { today: t } = await me.practice.getToday({ day: today() });
		const kinds = t!.entries.map((e) => [e.kind, e.why]);
		expect(t!.entries[0]).toMatchObject({ target: 'clings/00_intro/start', why: TodayWhy.START, state: TodayState.OPEN, minutes: 4 });
		expect(t!.entries[0]!.reason).toBe('A good place to start in Clings.');
		expect(kinds.filter(([k]) => k === TodayKind.EXPLAINER)).toHaveLength(1);
		expect(t!.entries.every((e) => e.kind === TodayKind.EXPLAINER || e.target.startsWith('clings/'))).toBe(true);
		expect(t!.entries.length).toBeGreaterThanOrEqual(3);
		expect(t!.entries.length).toBeLessThanOrEqual(6);
		const sum = t!.entries.reduce((n, e) => n + e.minutes, 0);
		expect(sum).toBeLessThanOrEqual(20 + 10);
		for (const e of t!.entries) expect(e.concepts.length).toBeGreaterThan(0);

		// The same on another device, and on the same day again.
		const again = (await me.practice.getToday({ day: today() })).today!;
		expect(again.entries.map((e) => e.target)).toEqual(t!.entries.map((e) => e.target));
		expect(again.version).toBe(t!.version);
	});

	it('refuses a day that is not today and guests', async () => {
		const me = (await newPerson()).browser;
		await refused(me.practice.getToday({ day: '2020-01-01' }), Code.InvalidArgument);
		await refused(me.practice.getToday({ day: 'today' }), Code.InvalidArgument);
		await refused(new Browser().practice.getToday({ day: today() }), Code.Unauthenticated);
	});

	it('changes at once when what matters changes, and says so', async () => {
		const me = (await newPerson()).browser;
		const first = (await me.practice.getToday({ day: today() })).today!;
		expect(first.note).toBe('');
		await me.practice.saveProfile({ profile: { importance: { basics: 0 }, minutes: 10, language: 'rust', streak: true }, version: 0n });
		const after = (await me.practice.getToday({ day: today() })).today!;
		expect(after.note).toContain('changed');
		expect(after.minutes).toBe(10);
		const { concepts } = await catalogue(me);
		const basics = new Set(concepts.filter((c) => c.areaId === 'basics').map((c) => c.id));
		for (const e of after.entries) {
			expect(basics.has(e.concepts[0]!), `${e.target} is of the basics`).toBe(false);
			if (e.kind === TodayKind.EXERCISE) expect(e.target.startsWith('rustlings/'), e.target).toBe(true);
		}
	});

	it('takes entries off with "not now" and "too easy", and offers one more', async () => {
		const me = (await newPerson()).browser;
		await me.practice.saveProfile({ profile: { importance: {}, minutes: 10, language: 'rust', streak: true }, version: 0n });
		let t = (await me.practice.getToday({ day: today() })).today!;
		const exercise = t.entries.findIndex((e) => e.kind === TodayKind.EXERCISE);
		const explainer = t.entries.findIndex((e) => e.kind === TodayKind.EXPLAINER);
		await refused(me.practice.changeTodayEntry({ day: t.day, index: exercise, state: TodayState.DONE, version: t.version }), Code.FailedPrecondition);
		await refused(me.practice.changeTodayEntry({ day: t.day, index: explainer, state: TodayState.TOO_EASY, version: t.version }), Code.FailedPrecondition);
		await refused(me.practice.changeTodayEntry({ day: t.day, index: 0, state: TodayState.NOT_NOW, version: t.version - 1n }), Code.Aborted);

		const easy = t.entries[exercise]!;
		t = (await me.practice.changeTodayEntry({ day: t.day, index: exercise, state: TodayState.TOO_EASY, version: t.version })).today!;
		expect(t.entries[exercise]!.state).toBe(TodayState.TOO_EASY);
		// "Too easy" raises the level of its concepts.
		const level = (await me.practice.getConceptMap({})).levels.find((l) => l.conceptId === easy.concepts[0])!;
		expect(level.value).toBe(1);
		expect(level.reasons).toContain('Said 1 exercise was too easy.');

		t = (await me.practice.changeTodayEntry({ day: t.day, index: explainer, state: TodayState.DONE, version: t.version })).today!;
		for (const [i, e] of t.entries.entries()) {
			if (e.state === TodayState.OPEN) t = (await me.practice.changeTodayEntry({ day: t.day, index: i, state: TodayState.NOT_NOW, version: t.version })).today!;
		}
		expect(t.entries.some((e) => e.state === TodayState.OPEN)).toBe(false);
		const before = t.entries.length;
		t = (await me.practice.addTodayEntry({ day: t.day, version: t.version })).today!;
		expect(t.entries.length).toBe(before + 1);
		expect(t.entries.at(-1)).toMatchObject({ why: TodayWhy.MORE, state: TodayState.OPEN });
		expect(t.entries.at(-1)!.reason).toMatch(/^One more: /);
		expect(new Set(t.entries.map((e) => e.target)).size).toBe(t.entries.length);
	});
});

describe.runIf(inject('hasRunner'))("today's list after runs", () => {
	it('ticks a solved exercise off, the same on every device', async () => {
		const p = await newPerson();
		const me = p.browser;
		await me.practice.saveProfile({ profile: { importance: {}, minutes: 10, language: 'rust', streak: true }, version: 0n });
		const t = (await me.practice.getToday({ day: today() })).today!;
		expect(t.entries[0]!.target).toBe('rustlings/intro1');
		await check(me, 'rustlings/intro1', file('rustlings/00_intro/intro1.solution.rs'));
		const other = new Browser();
		await other.accounts.signIn({ email: p.email, password: p.password });
		const seen = (await other.practice.getToday({ day: today() })).today!;
		expect(seen.entries[0]!.state).toBe(TodayState.DONE);
		expect(seen.entries.map((e) => e.target)).toEqual(t.entries.map((e) => e.target));
	});
});
