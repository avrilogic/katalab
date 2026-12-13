import { readFileSync } from 'node:fs';
import { Code } from '@connectrpc/connect';
import { describe, expect, inject, it } from 'vitest';
import { WorkState } from '../../src/lib/gen/katalab/v1/course_pb.js';
import { RunVerdict } from '../../src/lib/gen/katalab/v1/run_pb.js';
import { Browser, check, newPerson, refused } from './client.js';

const file = (path: string) => readFileSync(new URL(`../../../backend/exercises/${path}`, import.meta.url), 'utf8');
const id = 'clings/11_pointers/deref';
const solution = file('clings/11_pointers/deref.solution.c');
const forever = '#include <unistd.h>\nint main(void) { for (;;) { sleep(1); } }';
const sleeps = (s: number) => `#include <unistd.h>\nint main(void) { sleep(${s}); return 0; }`;

async function stateOf(b: Browser, id: string) {
	const { courses } = await b.courses.listCourses({});
	return courses.flatMap((c) => c.lessons.flatMap((l) => l.exercises)).find((e) => e.id === id)!.state;
}

describe('a guest', () => {
	it('looks around without leaving a trace', async () => {
		const g = new Browser();
		expect(await g.site.getSite({})).toMatchObject({ guests: true, registration: true, google: true, mail: true });
		expect(await stateOf(g, id)).toBe(WorkState.UNTOUCHED);
		expect((await g.courses.getExercise({ id })).exercise?.hint).toBe('');
		await refused(g.courses.getSolution({ exerciseId: id }), Code.FailedPrecondition);
		expect(g.cookie).toBe('');
	});
});

describe.runIf(inject('hasRunner'))('a guest who runs code', () => {
	it('solves exercises, and takes them along into an account', async () => {
		const g = new Browser();
		expect((await check(g, id, solution)).verdict).toBe(RunVerdict.SOLVED);
		expect(g.setCookie).toMatch(/^katalab_guest=\S+;.*HttpOnly/);
		expect(await stateOf(g, id)).toBe(WorkState.SOLVED);
		expect((await g.courses.getSolution({ exerciseId: id })).source).toBe(solution);
		// Another browser has solved nothing.
		expect(await stateOf(new Browser(), id)).toBe(WorkState.UNTOUCHED);

		const p = await newPerson();
		await g.accounts.signIn({ email: p.email, password: p.password });
		expect(await stateOf(g, id)).toBe(WorkState.UNTOUCHED);
		expect((await g.courses.adoptGuest({})).solved).toBe(1);
		expect(await stateOf(g, id)).toBe(WorkState.SOLVED);
		expect(await stateOf(p.browser, id)).toBe(WorkState.SOLVED);
		// Only once, and the next person at this browser gets nothing of it.
		expect((await g.courses.adoptGuest({})).solved).toBe(0);
		await g.accounts.signOut({});
		expect(await stateOf(g, id)).toBe(WorkState.UNTOUCHED);
	});

	it('is limited more strictly', async () => {
		const g = new Browser();
		await check(g, id, solution);
		const many = Array.from({ length: 9 }, () => check(g, id, forever).catch(() => {}));
		await new Promise((done) => setTimeout(done, 500));
		expect(await refused(check(g, id, forever), Code.ResourceExhausted)).toContain('10 runs');
		g.cookie = ''; // forgetting the cookie frees the browser, not the address
		void many;
	});

	it('lets members go first, and everybody knows how long it takes', async () => {
		const guests = Array.from({ length: 12 }, () => new Browser());
		const members = await Promise.all(Array.from({ length: 3 }, async () => (await newPerson()).browser));
		const order: string[] = [];
		const run = async (b: Browser, who: string) => {
			const start = Date.now();
			const r = await check(b, id, sleeps(3));
			order.push(who);
			return { ...r, took: (Date.now() - start) / 1000 };
		};
		const first = guests.map((g) => run(g, 'guest'));
		await new Promise((done) => setTimeout(done, 1500));
		const then = members.map((m) => run(m, 'member'));
		const [g, m] = await Promise.all([Promise.all(first), Promise.all(then)]);
		for (const r of [...g, ...m]) expect(r.verdict).toBe(RunVerdict.SOLVED);
		// Guests had to leave places free for the members.
		expect(m.filter((r) => r.positions.length === 0).length).toBeGreaterThanOrEqual(2);
		expect(order.lastIndexOf('member')).toBeLessThan(order.length - 1);
		const waited = g.filter((r) => r.positions.length);
		expect(waited.length).toBeGreaterThanOrEqual(6);
		for (const r of waited) {
			expect(r.estimates.every((e) => e >= 0)).toBe(true);
			expect(r.estimates.length).toBeGreaterThan(1); // it is corrected on the way
		}
	}, 60_000);
});
