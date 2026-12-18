import { readFileSync } from 'node:fs';
import { Code } from '@connectrpc/connect';
import { describe, expect, inject, it } from 'vitest';
import { WorkState } from '../../src/lib/gen/katalab/v1/course_pb.js';
import { check, newPerson, refused, type Browser } from './client.js';

const file = (path: string) => readFileSync(new URL(`../../../backend/exercises/${path}`, import.meta.url), 'utf8');
const id = 'rustlings/variables1';
const original = file('rustlings/01_variables/variables1.rs');
const solution = file('rustlings/01_variables/variables1.solution.rs');

async function overview(b: Browser) {
	const { courses, latestCourseId } = await b.courses.listCourses({});
	const all = courses.flatMap((c) => c.lessons.flatMap((l) => l.exercises));
	return { courses, latestCourseId, state: (id: string) => all.find((e) => e.id === id)?.state, count: all.length };
}

describe('courses', () => {
	it('are there for somebody new, with nothing done', async () => {
		const me = (await newPerson()).browser;
		const o = await overview(me);
		// Assembly only where a runner checks it (spec 011).
		const assembly = inject('hasRunner') ? [['Assembly', 'AGPL-3.0-or-later', 'assembly/exit-42']] : [];
		expect(o.courses.map((c) => [c.name, c.license, c.continueExerciseId])).toEqual([
			['Rustlings', 'MIT', 'rustlings/intro1'],
			['Clings', 'MIT', 'clings/00_intro/start'],
			...assembly,
			['Algorithms', 'AGPL-3.0-or-later', 'algorithms/badge-reuse'],
			['System Design', 'AGPL-3.0-or-later', 'system-design/scale-out']
		]);
		expect([o.count, o.latestCourseId, o.state(id)]).toEqual([175 + 150 + 15 + (inject('hasRunner') ? 15 : 0), '', WorkState.UNTOUCHED]);

		const { exercise, work } = await me.courses.getExercise({ id });
		expect(exercise).toMatchObject({ id, name: 'variables1', language: 'rust', source: original });
		expect(exercise!.intro).toContain('# Variables');
		expect(exercise!.hint).not.toBe('');
		expect(work).toMatchObject({ source: original, version: 0n, state: WorkState.UNTOUCHED });
		await refused(me.courses.getExercise({ id: 'rustlings/none' }), Code.NotFound);
	});

	it('keep what was typed, and say when somebody was faster', async () => {
		const me = (await newPerson()).browser;
		const save = (source: string, version: bigint) => me.courses.saveWork({ exerciseId: id, source, version });
		expect((await save('mine', 0n)).work).toMatchObject({ source: 'mine', version: 1n, state: WorkState.STARTED });
		await refused(save('from another device', 0n), Code.Aborted);
		expect((await me.courses.getExercise({ id })).work).toMatchObject({ source: 'mine', version: 1n });
		expect(await refused(save('x'.repeat((64 << 10) + 1), 1n), Code.InvalidArgument)).toContain('64 KiB');

		let o = await overview(me);
		expect([o.latestCourseId, o.courses[0]!.continueExerciseId, o.state(id)]).toEqual(['rustlings', id, WorkState.STARTED]);
		await save(original, 1n);
		o = await overview(me);
		expect(o.state(id)).toBe(WorkState.UNTOUCHED);
	});

	it('are private', async () => {
		const me = (await newPerson()).browser;
		const other = (await newPerson()).browser;
		await me.courses.saveWork({ exerciseId: id, source: 'mine', version: 0n });
		expect((await other.courses.getExercise({ id })).work).toMatchObject({ source: original, version: 0n });
		await other.courses.saveWork({ exerciseId: id, source: 'theirs', version: 0n });
		expect((await me.courses.getExercise({ id })).work).toMatchObject({ source: 'mine', version: 1n });
	});

	it('show the solution to who has solved it', async () => {
		const me = (await newPerson()).browser;
		await refused(me.courses.getSolution({ exerciseId: id }), Code.FailedPrecondition);
		if (!inject('hasRunner')) return;

		await check(me, id, original); // does not compile
		await refused(me.courses.getSolution({ exerciseId: id }), Code.FailedPrecondition);
		await me.courses.saveWork({ exerciseId: id, source: 'typing', version: 0n });
		await check(me, id, solution);
		expect((await me.courses.getSolution({ exerciseId: id })).source).toBe(solution);

		// Noting the success is no new version, so saving goes on undisturbed.
		expect((await me.courses.getExercise({ id })).work).toMatchObject({ source: 'typing', version: 1n, state: WorkState.SOLVED });
		await me.courses.saveWork({ exerciseId: id, source: original, version: 1n });
		const o = await overview(me);
		expect([o.state(id), o.courses[0]!.continueExerciseId]).toEqual([WorkState.SOLVED, 'rustlings/variables2']);
	});
});
