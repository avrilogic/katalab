// Spec 011, stories 1 and 3: write assembly and run it; show the assembly of
// C and Rust.
import { readFileSync } from 'node:fs';
import { Code } from '@connectrpc/connect';
import { describe, expect, inject, it } from 'vitest';
import { RunVerdict } from '../../src/lib/gen/katalab/v1/run_pb.js';
import { Browser, check, newPerson, refused } from './client.js';

const asm = (path: string) => readFileSync(new URL(`../../../backend/asm/exercises/${path}`, import.meta.url), 'utf8');
const exercise = (path: string) => readFileSync(new URL(`../../../backend/exercises/${path}`, import.meta.url), 'utf8');
const last = <T>(list: T[]) => list[list.length - 1]!;

describe('the assembly course', () => {
	it('is listed once a runner checks assembly, with task, hint, starter and concepts', async () => {
		const { courses, concepts } = await new Browser().courses.listCourses({});
		const c = courses.find((x) => x.id === 'assembly');
		if (!inject('hasRunner')) {
			expect(c).toBeUndefined();
			return;
		}
		expect(c).toMatchObject({ language: 'asm', kind: 'exercises' });
		const all = c!.lessons.flatMap((l) => l.exercises);
		expect(all.length).toBeGreaterThanOrEqual(15);
		const low = new Set(concepts.filter((k) => k.areaId === 'lowlevel').map((k) => k.id));
		for (const e of all) expect(low.has(e.concepts[0]!), e.id).toBe(true);
		const { exercise: e } = await new Browser().courses.getExercise({ id: 'assembly/add-two' });
		expect(e).toMatchObject({ language: 'asm', name: 'Add two numbers' });
		expect(e!.intro).toContain('rdi');
		expect(e!.hint).not.toBe('');
		expect(e!.source).toContain('.globl add');
	});
});

describe.runIf(inject('hasRunner'))('assembly that runs', () => {
	it('passes with the solution and fails with the starter, through a C harness or alone', async () => {
		const me = (await newPerson()).browser;
		const solved = await check(me, 'assembly/add-two', asm('add-two/solution.s'));
		expect(solved.verdict).toBe(RunVerdict.SOLVED);
		expect(last(solved.steps).output).toContain('add(2, 3) = 5');
		const wrong = await check(me, 'assembly/add-two', asm('add-two/starter.s'));
		expect(wrong.verdict).toBe(RunVerdict.PROGRAM_FAILED);
		expect(last(wrong.steps).output).toContain('expected 5');
		const exit = await check(me, 'assembly/exit-42', asm('exit-42/starter.s'));
		expect(exit.verdict).toBe(RunVerdict.PROGRAM_FAILED);
		expect(last(exit.steps).output).toContain('The exit code is 0, expected 42.');
		expect((await check(me, 'assembly/hello-write', asm('hello-write/solution.s'))).verdict).toBe(RunVerdict.SOLVED);
	});

	it('points to the line of an assembler error and of a crash', async () => {
		const me = (await newPerson()).browser;
		const bad = await check(me, 'assembly/exit-42', '.globl _start\n_start:\n    mov edi, 42, 1\n');
		expect(bad.verdict).toBe(RunVerdict.DOES_NOT_COMPILE);
		expect(last(bad.steps).output).toContain('exercise.s:3');
		const crash = await check(me, 'assembly/second', '.globl second\nsecond:\n    xor eax, eax\n    mov rax, [rax]\n    ret\n');
		expect(crash.verdict).toBe(RunVerdict.PROGRAM_FAILED);
		const out = last(crash.steps).output;
		expect(out).toContain('SIGSEGV');
		expect(out).toContain('line 4 of exercise.s');
		expect(out).toContain('mov rax, [rax]');
	});
});

describe.runIf(inject('hasRunner'))('the steps of a run', () => {
	it('come with a run in assembly: every state, on lines of the source, to the end or the crash', async () => {
		const me = (await newPerson()).browser;
		const source = asm('sum-array/solution.s');
		const solved = await check(me, 'assembly/sum-array', source);
		expect(solved.verdict).toBe(RunVerdict.SOLVED);
		const t = solved.trace!;
		expect(t.end).toBe('exit');
		expect(t.steps.length).toBeGreaterThan(10);
		const lines = source.split('\n').length;
		for (const s of t.steps) expect(s.line).toBeGreaterThanOrEqual(1), expect(s.line).toBeLessThanOrEqual(lines);
		// The first step has every register and the flags; later ones what changed.
		expect(t.steps[0]!.registers.map((r) => r.name)).toContain('rsp');
		expect(t.steps[0]!.registers).toHaveLength(17);
		expect(t.steps[0]!.flags).toBeDefined();
		expect(t.steps[1]!.registers.length).toBeLessThan(17);

		const crash = await check(me, 'assembly/second', '.globl second\nsecond:\n    xor eax, eax\n    mov rax, [rax]\n    ret\n');
		expect(crash.trace!.end).toBe('SIGSEGV');
		expect(crash.trace!.steps.at(-1)!.line).toBe(4);

		// Other languages have no steps.
		expect((await check(me, 'clings/11_pointers/deref', exercise('clings/11_pointers/deref.solution.c'))).trace).toBeUndefined();
	});

	it('stop after 5,000 steps and leave the verdict alone', async () => {
		const me = (await newPerson()).browser;
		const r = await check(me, 'assembly/sum-to', asm('sum-to/solution.s'));
		expect(r.verdict).toBe(RunVerdict.SOLVED);
		expect(r.trace!.end).toBe('steps');
		expect(r.trace!.steps).toHaveLength(5000);
	});
});

describe('show the assembly', () => {
	it('is for members, for exercises in C and Rust, at levels 0 to 2', async () => {
		await refused(new Browser().runs.showAssembly({ exerciseId: 'clings/00_intro/start', source: 'int main(void) { return 0; }', level: '0' }), Code.Unauthenticated);
		const me = (await newPerson()).browser;
		await refused(me.runs.showAssembly({ exerciseId: 'clings/00_intro/start', source: 'x', level: '3' }), Code.InvalidArgument);
		await refused(me.runs.showAssembly({ exerciseId: 'algorithms/anagram-tags/c', source: 'x', level: '0' }), Code.InvalidArgument);
		await refused(me.runs.showAssembly({ exerciseId: 'nothing/here', source: 'x', level: '0' }), Code.NotFound);
	});

	it.runIf(inject('hasRunner'))('compiles without running, with the lines of the source, and changes with the level', async () => {
		const me = (await newPerson()).browser;
		const source = exercise('clings/11_pointers/deref.solution.c');
		const none = await me.runs.showAssembly({ exerciseId: 'clings/11_pointers/deref', source, level: '0' });
		expect(none.result!.verdict).toBe(RunVerdict.SOLVED);
		expect(none.listing).toMatch(/\.loc\s+\d+\s+\d+/);
		expect(none.listing).not.toContain('.debug_info');
		const full = await me.runs.showAssembly({ exerciseId: 'clings/11_pointers/deref', source, level: '2' });
		expect(full.listing).not.toBe(none.listing);
		const rust = await me.runs.showAssembly({ exerciseId: 'rustlings/if1', source: exercise('rustlings/03_if/if1.solution.rs'), level: '1' });
		expect(rust.result!.verdict).toBe(RunVerdict.SOLVED);
		expect(rust.listing).toContain('exercise.rs');
		const broken = await me.runs.showAssembly({ exerciseId: 'clings/11_pointers/deref', source: 'int main(void) { return x; }', level: '0' });
		expect(broken.result!.verdict).toBe(RunVerdict.DOES_NOT_COMPILE);
		expect(broken.listing).toBe('');
		expect(last(broken.result!.steps).output).toContain('exercise.c:1');
	});
});
