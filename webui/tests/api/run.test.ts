import { readFileSync } from 'node:fs';
import { Code } from '@connectrpc/connect';
import { describe, expect, inject, it } from 'vitest';
import { RunStepKind, RunVerdict } from '../../src/lib/gen/katalab/v1/run_pb.js';
import { check, newPerson, refused } from './client.js';

const file = (path: string) => readFileSync(new URL(`../../../backend/exercises/${path}`, import.meta.url), 'utf8');
const solution = file('rustlings/03_if/if1.solution.rs');
const forever = '#include <unistd.h>\nint main(void) { for (;;) { sleep(1); } }';
const someone = async () => (await newPerson()).browser;
const last = <T>(list: T[]) => list[list.length - 1]!;

// What the sandbox holds back is tested at the runner: backend/crates/runner/tests.
describe.runIf(inject('hasRunner'))('a run', () => {
	it('tells a solution from everything else', async () => {
		const me = await someone();
		const solved = await check(me, 'rustlings/if1', solution);
		expect(solved).toMatchObject({ verdict: RunVerdict.SOLVED, started: true, limit: '' });
		const tests = solved.steps.find((s) => s.kind === RunStepKind.TEST)!;
		expect(tests.output).toContain('3 passed');

		const unsolved = await check(me, 'rustlings/if1', file('rustlings/03_if/if1.rs'));
		expect(unsolved.verdict).toBe(RunVerdict.DOES_NOT_COMPILE);
		expect(last(unsolved.steps).output).toContain('exercise.rs:1:');

		const wrong = await check(me, 'rustlings/if1', solution.replace('if a > b', 'if a < b'));
		expect(wrong.verdict).toBe(RunVerdict.TESTS_FAILED);
		expect(last(wrong.steps).output).toContain('ten_is_bigger_than_eight');

		const lint = await check(me, 'rustlings/clippy1', file('rustlings/22_clippy/clippy1.rs'));
		expect(lint.verdict).toBe(RunVerdict.LINT_FAILED);
		expect(last(lint.steps).output).toContain('approx');

		const c = await check(me, 'clings/11_pointers/deref', file('clings/11_pointers/deref.solution.c'));
		expect(c.verdict).toBe(RunVerdict.SOLVED);
		const leak = await check(me, 'clings/16_malloc_free/memory_leak', file('clings/16_malloc_free/memory_leak.c'));
		expect(leak.verdict).toBe(RunVerdict.PROGRAM_FAILED);
	}, 60_000);

	it('names the limit it hit', async () => {
		const res = await check(await someone(), 'clings/11_pointers/deref', forever);
		expect(res).toMatchObject({ verdict: RunVerdict.TIME_LIMIT, limit: '10 seconds for running' });
	}, 30_000);

	it('is replaced by a newer one of the same person', async () => {
		const me = await someone();
		const older = refused(check(me, 'clings/11_pointers/deref', forever), Code.Aborted);
		await new Promise((done) => setTimeout(done, 1000));
		const newer = await check(me, 'clings/11_pointers/deref', file('clings/11_pointers/deref.solution.c'));
		expect(newer.verdict).toBe(RunVerdict.SOLVED);
		expect(await older).toContain('newer');
	});

	it('ends when the page is closed', async () => {
		const people = await Promise.all(Array.from({ length: 10 }, someone));
		const pages = new AbortController();
		const closed = people.map((p) => refused(check(p, 'clings/11_pointers/deref', forever, pages.signal), Code.Canceled));
		await new Promise((done) => setTimeout(done, 1500));
		pages.abort();
		await Promise.all(closed);
		// The places are free again at once, not after the time limit.
		const start = Date.now();
		const res = await check(await someone(), 'clings/11_pointers/deref', file('clings/11_pointers/deref.solution.c'));
		expect(res.verdict).toBe(RunVerdict.SOLVED);
		expect(Date.now() - start).toBeLessThan(8000);
	}, 40_000);

	it('waits its turn when twenty people press the button', async () => {
		const people = await Promise.all(Array.from({ length: 20 }, someone));
		const start = Date.now();
		const results = await Promise.all(people.map((p) => check(p, 'rustlings/if1', solution)));
		expect(results.map((r) => r.verdict)).toEqual(results.map(() => RunVerdict.SOLVED));
		expect(Date.now() - start).toBeLessThan(60_000);
		const waited = results.filter((r) => r.positions.length);
		expect(waited.length).toBeGreaterThan(0);
		for (const { positions } of waited) expect(positions).toEqual([...positions].sort((a, b) => b - a));
	}, 90_000);

	it('is refused if it cannot be one', async () => {
		const me = await someone();
		const bad = (id: string, source: string) => check(me, id, source);
		await refused(bad('rustlings/none', 'x'), Code.NotFound);
		await refused(bad('clings/11_pointers/deref', ' \n'), Code.InvalidArgument);
		await refused(bad('clings/11_pointers/deref', 'a\0b'), Code.InvalidArgument);
		expect(await refused(bad('clings/11_pointers/deref', 'x'.repeat((64 << 10) + 1)), Code.InvalidArgument)).toContain('64 KiB');
	});

	it('is limited per minute', async () => {
		const me = await someone();
		// Each one replaces the one before, so this is quick.
		const many = Array.from({ length: 30 }, () => check(me, 'clings/11_pointers/deref', forever).catch(() => {}));
		await new Promise((done) => setTimeout(done, 500));
		expect(await refused(check(me, 'clings/11_pointers/deref', forever), Code.ResourceExhausted)).toContain('30');
		void many;
	});
});
