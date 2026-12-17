import { Code } from '@connectrpc/connect';
import { afterAll, beforeAll, describe, expect, inject, it } from 'vitest';
import { WorkState, type DesignCheck } from '../../src/lib/gen/katalab/v1/course_pb.js';
import { agree, Browser, newPerson, refused, withTutor } from './client.js';
import type { Asked } from './model.js';

// Spec 010: lessons with quick checks, design tasks and the tutor's review.
const lessonId = 'system-design/caching';
const taskId = 'system-design/link-shortener';
const asked = async (): Promise<Asked[]> => (await fetch(inject('model') + '/asked')).json() as Promise<Asked[]>;

const rightAnswer = (c: DesignCheck) => ({
	checkId: c.id,
	choice: c.correct,
	order: c.items.map((_, i) => i),
	number: c.value
});
const design = (requirements: string, boxes = [{ id: 'b1', kind: 'service', label: 'API', x: 20, y: 20 }]) =>
	JSON.stringify({ v: 1, steps: { requirements }, diagram: { boxes, arrows: [] } });

async function stateOf(b: Browser, id: string) {
	const { courses } = await b.courses.listCourses({});
	return courses.flatMap((c) => c.lessons.flatMap((l) => l.exercises)).find((e) => e.id === id)!.state;
}

async function review(b: Browser, source: string, functionId = 'design-review', exerciseId = taskId, question = '') {
	for await (const { event } of b.tutor.askTutor({ exerciseId, functionId, source, question })) {
		if (event.case === 'answer') return event.value;
	}
	throw new Error('the stream ended without an answer');
}

describe('the course', () => {
	it('has parts of lessons and tasks, each with its concepts (FR-001, FR-003, SC-001)', async () => {
		const { courses, concepts } = await new Browser().courses.listCourses({});
		const c = courses.find((x) => x.id === 'system-design')!;
		expect(c.kind).toBe('design');
		expect(c.lessons.map((l) => l.id)).toEqual(['basics', 'building-blocks', 'classic-designs']);
		const all = c.lessons.flatMap((l) => l.exercises);
		expect(all.filter((e) => e.item === 'lesson').length).toBeGreaterThanOrEqual(8);
		expect(all.filter((e) => e.item === 'task').map((e) => e.id)).toEqual([
			taskId,
			'system-design/rate-limiter',
			'system-design/key-value-store',
			'system-design/notifications'
		]);
		const known = new Set(concepts.map((k) => k.id));
		for (const e of all) {
			expect(e.concepts.length, e.id).toBeGreaterThan(0);
			for (const k of e.concepts) expect(known.has(k), k).toBe(true);
		}
		expect(c.lessons[0]!.intro).not.toBe('');
	});
});

describe('a lesson', () => {
	it('comes with its checks and their answers, so that the page answers at once', async () => {
		const { exercise } = await new Browser().courses.getExercise({ id: lessonId });
		const l = exercise!.lesson!;
		expect(l.question).not.toBe('');
		expect(l.rule).not.toBe('');
		expect(new Set(l.checks.map((c) => c.kind))).toEqual(new Set(['choice', 'estimate', 'order']));
		for (const c of l.checks.filter((c) => c.kind === 'choice')) expect(c.options.every((o) => o.why)).toBe(true);
		for (const c of l.checks.filter((c) => c.kind === 'estimate')) expect(c.worked).not.toBe('');
	});

	it('counts as done when all its checks are right, checked again by the server (story 2.3)', async () => {
		const me = (await newPerson()).browser;
		const checks = (await me.courses.getExercise({ id: lessonId })).exercise!.lesson!.checks;
		const answers = checks.map(rightAnswer);
		const estimate = checks.findIndex((c) => c.kind === 'estimate');
		// A factor of 3 or whatever the check names: just outside is wrong.
		const wrong = answers.map((a, i) => (i === estimate ? { ...a, number: checks[i]!.value * checks[i]!.factor * 1.01 } : a));
		expect(await refused(me.courses.completeLesson({ exerciseId: lessonId, answers: wrong }), Code.InvalidArgument)).toContain(`question ${estimate + 1}`);
		await refused(me.courses.completeLesson({ exerciseId: lessonId, answers: answers.slice(1) }), Code.InvalidArgument);
		expect(await stateOf(me, lessonId)).toBe(WorkState.UNTOUCHED);
		const edge = answers.map((a, i) => (i === estimate ? { ...a, number: checks[i]!.value / checks[i]!.factor } : a));
		const { work } = await me.courses.completeLesson({ exerciseId: lessonId, answers: edge });
		expect(work!.state).toBe(WorkState.SOLVED);
		expect(await stateOf(me, lessonId)).toBe(WorkState.SOLVED);
		await refused(me.courses.completeLesson({ exerciseId: taskId, answers }), Code.InvalidArgument);
	});

	it('counts for a guest too, in that browser only', async () => {
		const g = new Browser();
		const checks = (await g.courses.getExercise({ id: lessonId })).exercise!.lesson!.checks;
		await g.courses.completeLesson({ exerciseId: lessonId, answers: checks.map(rightAnswer) });
		expect(g.setCookie).toMatch(/^katalab_guest=/);
		expect(await stateOf(g, lessonId)).toBe(WorkState.SOLVED);
		expect(await stateOf(new Browser(), lessonId)).toBe(WorkState.UNTOUCHED);
	});
});

describe('a design task', () => {
	it('shows product, requirements and steps, but neither rubric nor example (story 3.1, FR-008)', async () => {
		const { exercise, work } = await new Browser().courses.getExercise({ id: taskId });
		const t = exercise!.task!;
		expect(t.product).toContain('short');
		expect(t.functional.length).toBeGreaterThan(1);
		expect(t.nonFunctional.length).toBeGreaterThan(1);
		expect(t.steps.map((s) => s.id)).toEqual(['requirements', 'estimates', 'api', 'data', 'diagram', 'deep', 'tradeoffs']);
		expect(t.maxBoxes).toBeGreaterThan(0);
		expect(JSON.parse(work!.source)).toEqual({ v: 1, steps: {}, diagram: { boxes: [], arrows: [] } });
		expect(JSON.stringify(exercise)).not.toContain('Id ranges');
	});

	it('is saved like code (story 3.3)', async () => {
		const me = (await newPerson()).browser;
		const source = design('Shorten links');
		const { work } = await me.courses.saveWork({ exerciseId: taskId, source, version: 0n });
		expect(work!.state).toBe(WorkState.STARTED);
		expect((await me.courses.getExercise({ id: taskId })).work!.source).toBe(source);
		await refused(me.courses.saveWork({ exerciseId: taskId, source: design('other'), version: 0n }), Code.Aborted);
	});

	it('shows the example only after a submission, and a guest ticks it done (story 4.5)', async () => {
		const g = new Browser();
		for (const empty of ['', design('', []), 'nonsense'])
			expect(await refused(g.courses.getDesignExample({ exerciseId: taskId, source: empty }), Code.FailedPrecondition)).toContain('submitted');
		const res = await g.courses.getDesignExample({ exerciseId: taskId, source: design('Shorten links') });
		expect(JSON.parse(res.example).diagram.boxes.length).toBeGreaterThan(3);
		expect(res.rubric.some((p) => p.must)).toBe(true);
		expect(res.rubric.every((p) => p.lesson)).toBe(true);
		const { work } = await g.courses.tickDesign({ exerciseId: taskId });
		expect(work!.state).toBe(WorkState.SOLVED);
		expect(g.setCookie).toMatch(/^katalab_guest=/);
		expect(await stateOf(g, taskId)).toBe(WorkState.SOLVED);
		// Once done, the example comes without a submission.
		expect((await g.courses.getDesignExample({ exerciseId: taskId, source: '' })).example).toBe(res.example);
		await refused(g.courses.tickDesign({ exerciseId: lessonId }), Code.InvalidArgument);
	});
});

describe('the review', () => {
	let t: Awaited<ReturnType<typeof withTutor>>;
	beforeAll(async () => {
		t = await withTutor();
	});
	afterAll(() => t.admin.tutorAdmin.saveTutorSettings({ settings: t.settings }));

	async function member() {
		const p = await newPerson();
		await agree(p.browser, taskId);
		return p.browser;
	}

	it('is offered on design tasks only, to members', async () => {
		const me = await member();
		const offers = (await me.tutor.getTutor({ exerciseId: taskId })).offers.map((o) => o.functionId);
		expect(offers).toContain('design-review');
		await refused(review(me, design('x'), 'design-review', 'rustlings/if1'), Code.InvalidArgument);
		await refused(review(me, design('x'), 'explain-error'), Code.InvalidArgument);
		await refused(review(new Browser(), design('x')), Code.Unauthenticated);
	});

	it('answers per rubric point, and a missing must-have leaves the task open (story 4.1, 4.2)', async () => {
		const me = await member();
		const before = (await asked()).length;
		const answer = await review(me, design('Links, no cache, one database'));
		const r = answer.review!;
		expect(r.done).toBe(false);
		const cache = r.points.find((p) => p.id === 'cache')!;
		expect(cache).toMatchObject({ state: 'missing', must: true, lesson: 'caching' });
		expect(cache.point).toContain('cache');
		expect(r.points.filter((p) => p.state !== 'covered').map((p) => p.id)).toEqual(['cache']);
		expect(answer.text).not.toContain('```');
		expect(await stateOf(me, taskId)).not.toBe(WorkState.SOLVED);
		// The tutor can review, so the own tick does not count.
		await refused(me.courses.tickDesign({ exerciseId: taskId }), Code.FailedPrecondition);

		// Task, rubric and design go to the model; no person, no example (FR-006).
		const { body } = (await asked()).at(-1)!;
		expect((await asked()).length).toBe(before + 1);
		const all = body.messages.map((m) => m.content).join('\n');
		expect(all).toContain('id "cache" (must-have)');
		expect(all).toContain('<design_now>');
		expect(all).toContain('box "API" (service)');
		expect(all).not.toContain('Id ranges');
		expect(all).not.toContain('@example.test');

		// The review stays in the conversation, to ask about a point (story 4.3).
		const { messages } = await me.tutor.getTutor({ exerciseId: taskId });
		expect(messages.at(-1)!.review!.points.length).toBe(r.points.length);
	});

	it('completes the task when every must-have is covered (story 4.2)', async () => {
		const me = await member();
		const r = (await review(me, design('all covered'))).review!;
		expect(r.done).toBe(true);
		expect(await stateOf(me, taskId)).toBe(WorkState.SOLVED);
	});

	it('throws away an answer of another form and says so (FR-007)', async () => {
		const me = await member();
		const answer = await review(me, design('broken review'));
		expect(answer.review).toBeUndefined();
		expect(answer.reviewLost).toBe(true);
		expect(await stateOf(me, taskId)).not.toBe(WorkState.SOLVED);
	});

	it('suggests a diagram as data for the learner to take over (story 4.4)', async () => {
		const me = await member();
		const answer = await review(me, design('draw it'), 'question', taskId, 'How would you draw it?');
		expect(answer.diagram!.boxes.map((b) => b.kind)).toEqual(['client', 'cache']);
		expect(answer.review).toBeUndefined();
	});

	it('counts as several questions, and at the limit the own tick counts (FR-009, story 4.5)', async () => {
		await t.admin.tutorAdmin.saveTutorSettings({ settings: { ...t.settings, perDay: 4, reviewWeight: 3 } });
		const me = await member();
		await review(me, design('no cache'));
		expect(await refused(review(me, design('no cache')), Code.ResourceExhausted)).toContain('a review counts as 3');
		const { work } = await me.courses.tickDesign({ exerciseId: taskId });
		expect(work!.state).toBe(WorkState.SOLVED);
		await refused(t.admin.tutorAdmin.saveTutorSettings({ settings: { ...t.settings, reviewWeight: 0 } }), Code.InvalidArgument);
	});
});
