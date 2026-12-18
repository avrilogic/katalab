// Spec 009, stories 1 and 3: problems in Rust, C, Go and Python.
import { readFileSync } from 'node:fs';
import { Code } from '@connectrpc/connect';
import { describe, expect, inject, it } from 'vitest';
import { WorkState } from '../../src/lib/gen/katalab/v1/course_pb.js';
import { RunVerdict } from '../../src/lib/gen/katalab/v1/run_pb.js';
import { Browser, newPerson, refused } from './client.js';

const read = (path: string) => readFileSync(new URL(`../../../backend/problems/${path}`, import.meta.url), 'utf8').replace('//go:build ignore\n\n', '');
const suffix: Record<string, string> = { rust: 'rs', c: 'c', go: 'go', python: 'py', cpp: 'cpp' };
const solution = (problem: string, language: string) => read(`${problem}/solution.${suffix[language]}`);

async function submit(b: Browser, exerciseId: string, source: string, submit = true) {
	for await (const { event } of b.runs.checkSolution({ exerciseId, source, submit })) {
		if (event.case === 'result') return event.value;
	}
	throw new Error('no result');
}

async function stateOf(b: Browser, id: string) {
	const { courses } = await b.courses.listCourses({});
	return courses.flatMap((c) => c.lessons.flatMap((l) => l.exercises)).find((e) => e.id === id)?.state;
}

describe('the algorithms course', () => {
	it('lists its problems by pattern, each with a difficulty', async () => {
		const { courses } = await new Browser().courses.listCourses({});
		const c = courses.find((x) => x.id === 'algorithms')!;
		expect(c.kind).toBe('problems');
		expect(c.lessons).toHaveLength(18);
		expect(c.lessons[0]!.name).toBe('Arrays and hashing');
		const all = c.lessons.flatMap((l) => l.exercises);
		expect(all).toHaveLength(150);
		for (const e of all) expect(['easy', 'medium', 'hard']).toContain(e.difficulty);
	});

	it('opens a problem in a language, with statement, examples, limits and starter', async () => {
		const g = new Browser();
		const { exercise, work } = await g.courses.getExercise({ id: 'algorithms/fresh-streak/python' });
		expect(exercise).toMatchObject({ language: 'python', name: 'Fresh Streak' });
		expect(exercise!.intro).toContain('longest_fresh');
		// Its languages are those the runners check; without a runner, none.
		expect(exercise!.problem).toMatchObject({ id: 'fresh-streak', difficulty: 'medium', solvedIn: [] });
		expect(exercise!.problem!.languages).toEqual(inject('hasRunner') ? ['rust', 'c', 'go', 'python', 'cpp'] : []);
		expect(exercise!.problem!.examples.length).toBeGreaterThanOrEqual(2);
		expect(exercise!.problem!.examples[0]).toMatchObject({ input: 'log = "abcab"', expected: '3' });
		expect(exercise!.problem!.limits).not.toBe('');
		expect(work!.source).toContain('def longest_fresh(log):');
		await refused(g.courses.getExercise({ id: 'algorithms/fresh-streak' }), Code.NotFound);
	});
});

describe.runIf(inject('hasRunner'))('a problem', () => {
	const id = 'algorithms/fresh-streak';

	it('is offered in the languages the runners check', async () => {
		const { courses } = await new Browser().courses.listCourses({});
		expect(courses.find((c) => c.id === 'algorithms')!.languages).toEqual(['rust', 'c', 'go', 'python', 'cpp']);
		expect(courses.find((c) => c.id === 'rustlings')!.languages).toEqual([]);
	});

	it('runs its examples, which solve nothing', async () => {
		const me = (await newPerson()).browser;
		const starter = (await me.courses.getExercise({ id: `${id}/python` })).work!.source;
		let r = await submit(me, `${id}/python`, starter, false);
		expect(r.verdict).toBe(RunVerdict.WRONG_ANSWER);
		expect(r.total).toBe(3);
		expect(r.cases.every((c) => c.example && c.shown)).toBe(true);
		expect(r.cases[0]).toMatchObject({ passed: false, input: 'log = "abcab"', expected: '3', actual: 'null' });
		// What the program printed is shown when the examples run.
		r = await submit(me, `${id}/python`, solution('fresh-streak', 'python').replace('def longest_fresh(log):', 'def longest_fresh(log):\n    print("looking at", log)'), false);
		expect(r).toMatchObject({ verdict: RunVerdict.SOLVED, passed: 3, total: 3 });
		expect(r.steps.at(-1)!.output).toContain('looking at abcab');
		expect(await stateOf(me, id)).toBe(WorkState.UNTOUCHED);
	});

	it('is submitted against hidden cases, which stay hidden', async () => {
		const me = (await newPerson()).browser;
		// Right for short logs, wrong for any with a repeat after six letters.
		const almost = 'def longest_fresh(log):\n    print("secret", log)\n    return len(set(log[:6])) if len(log) < 7 else 7\n';
		const r = await submit(me, `${id}/python`, almost);
		expect(r.verdict).toBe(RunVerdict.WRONG_ANSWER);
		expect(r.passed).toBeLessThan(r.total);
		expect(r.total).toBe(11);
		const failed = r.cases.find((c) => c.index === r.failed)!;
		expect(failed.passed).toBe(false);
		for (const c of r.cases.filter((x) => !x.example && !(x.shown && !x.passed))) expect([c.input, c.expected, c.actual]).toEqual(['', '', '']);
		// Printing does not bring hidden inputs out.
		expect(r.steps.map((s) => s.output).join('')).not.toContain('secret');
		expect(await stateOf(me, id)).toBe(WorkState.UNTOUCHED);
	});

	it('is solved in any of four languages, counts once, and shows the solution of that language', async () => {
		const me = (await newPerson()).browser;
		for (const language of ['rust', 'c', 'go', 'python', 'cpp']) {
			const r = await submit(me, `${id}/${language}`, solution('fresh-streak', language));
			expect([language, r.verdict, r.passed]).toEqual([language, RunVerdict.SOLVED, r.total]);
			if (language === 'rust') {
				expect(await stateOf(me, id)).toBe(WorkState.SOLVED);
				const other = await me.courses.getExercise({ id: `${id}/c` });
				expect(other.exercise!.problem!.solvedIn).toEqual(['rust']);
				expect(other.work!.state).toBe(WorkState.UNTOUCHED);
				await refused(me.courses.getSolution({ exerciseId: `${id}/c` }), Code.FailedPrecondition);
				const s = await me.courses.getSolution({ exerciseId: `${id}/rust` });
				expect(s.source).toContain('fn longest_fresh');
				expect(s.explanation).toContain('window');
			}
		}
		expect((await me.courses.getExercise({ id: `${id}/go` })).exercise!.problem!.solvedIn).toEqual(['rust', 'c', 'go', 'python', 'cpp']);
	});

	it('can be solved by a guest', async () => {
		const g = new Browser();
		const r = await submit(g, 'algorithms/stair-ways/go', solution('stair-ways', 'go'));
		expect(r.verdict).toBe(RunVerdict.SOLVED);
		expect(await stateOf(g, 'algorithms/stair-ways')).toBe(WorkState.SOLVED);
	});

	it('says "too slow" for a right but slow solution, with the size and the complexity expected', async () => {
		const me = (await newPerson()).browser;
		const naive = read('best-sale/naive.c');
		const r = await submit(me, 'algorithms/best-sale/c', naive);
		expect(r.verdict).toBe(RunVerdict.TOO_SLOW);
		expect(r.complexity).toBe('$O(n)$');
		const slow = r.cases.find((c) => c.index === r.failed)!;
		// Either it answered too late, or the time of the run ran out on it.
		expect(slow).toMatchObject({ size: 'n = 100,000', shown: false, input: '' });
		if (slow.slow) expect(slow.ms).toBeGreaterThan(250);
		// Every small case passed.
		expect(r.passed).toBe(r.total - 1);
		// The same idea done right passes.
		expect((await submit(me, 'algorithms/best-sale/c', solution('best-sale', 'c'))).verdict).toBe(RunVerdict.SOLVED);
	});

	it('says when the code crashes, and on which case', async () => {
		const me = (await newPerson()).browser;
		const r = await submit(me, 'algorithms/best-stretch/go', 'package main\n\nfunc bestStretch(changes []int) int {\n\treturn changes[len(changes)]\n}\n');
		expect(r.verdict).toBe(RunVerdict.PROGRAM_FAILED);
		expect(r.failed).toBe(0);
	});
});
