import { Code } from '@connectrpc/connect';
import { beforeAll, describe, expect, inject, it } from 'vitest';
import { WorkState } from '../../src/lib/gen/katalab/v1/course_pb.js';
import { TutorCheck, TutorPlace } from '../../src/lib/gen/katalab/v1/tutor_pb.js';
import { agree, ask, Browser, mailTo, newPerson, refused, withTutor } from './client.js';
import type { Asked } from './model.js';

const exerciseId = 'rustlings/if1';
const asked = async (): Promise<Asked[]> => (await fetch(inject('model') + '/asked')).json() as Promise<Asked[]>;
/** What an answer of the played model costs: 500 fresh, 500 cached, 100 out. */
const price = 2050n;

let t: Awaited<ReturnType<typeof withTutor>>;
beforeAll(async () => {
	t = await withTutor();
});

async function member() {
	const p = await newPerson();
	await agree(p.browser, exerciseId);
	return p;
}

describe('asking', () => {
	it('needs an agreement first, and then answers word by word', async () => {
		const me = (await newPerson()).browser;
		const before = await me.tutor.getTutor({ exerciseId });
		expect(before.offers.map((o) => o.place)).toEqual([
			TutorPlace.ERROR,
			TutorPlace.SELECTION,
			TutorPlace.EXERCISE,
			TutorPlace.EXERCISE,
			TutorPlace.SOLVED,
			TutorPlace.FOR_YOU,
			TutorPlace.DESIGN_REVIEW,
			TutorPlace.QUESTION
		]);
		expect(before.askFor.map((p) => p.name)).toEqual(['Test AI']);
		const sent = (await asked()).length;
		expect(await refused(ask(me, 'why?'), Code.FailedPrecondition)).toContain('agree');
		expect((await asked()).length).toBe(sent);

		await agree(me, exerciseId);
		const { words, answer } = await ask(me, 'why?', { verdict: 'Does not compile', output: 'error[E0308]' });
		expect(words.length).toBeGreaterThan(5);
		expect(words.join('')).toBe('Look at [[2]] again. You asked: why?');
		expect(answer).toMatchObject({ text: words.join(''), answer: true, incomplete: false });

		const after = await me.tutor.getTutor({ exerciseId });
		expect(after.askFor).toEqual([]);
		expect(after.messages.map((m) => [m.answer, m.text])).toEqual([
			[false, 'why?'],
			[true, answer.text]
		]);
	});

	it('tells the model the exercise and the code, but neither person nor solution', async () => {
		const p = await member();
		await ask(p.browser, 'first question');
		await ask(p.browser, 'second question', { source: 'fn main() {\n    let mine = 1;\n}', verdict: 'Does not compile', output: 'error[E0308]: mismatched' });
		const { key, body } = (await asked()).at(-1)!;
		expect(key).toBe('Bearer sk-test');
		expect(body.messages.map((m) => m.role)).toEqual(['system', 'user', 'assistant', 'user']);
		expect(body.messages[0]!.content).toContain('bigger(a: i32, b: i32)');
		expect(body.messages[1]!.content).toBe('first question');
		const last = body.messages.at(-1)!.content;
		for (const part of ['2|     let mine = 1;', 'error[E0308]: mismatched', 'second question']) expect(last).toContain(part);
		const all = JSON.stringify(body);
		expect(all).not.toContain(p.email);
		expect(all).not.toContain('Person');
		// Out of if1.solution.rs.
		expect(all).not.toMatch(/if a > b \{/);
	});

	it('is private, and can be deleted and reported', async () => {
		const me = (await member()).browser;
		const other = (await member()).browser;
		const { answer } = await ask(me, 'my secret question');
		expect((await other.tutor.getTutor({ exerciseId })).messages).toEqual([]);
		await refused(other.tutor.reportTutor({ messageId: answer.id }), Code.NotFound);

		await me.tutor.reportTutor({ messageId: answer.id });
		const { reports } = await t.admin.tutorAdmin.getTutorAdmin({});
		expect(reports.find((r) => r.messageId === answer.id)).toMatchObject({ exerciseId, question: 'my secret question', answer: answer.text });
		await t.admin.tutorAdmin.dismissTutorReport({ messageId: answer.id });

		await me.tutor.clearTutor({ exerciseId });
		expect((await me.tutor.getTutor({ exerciseId })).messages).toEqual([]);
	});

	it('can be stopped; what is there stays', async () => {
		const me = (await member()).browser;
		const stop = new AbortController();
		const words: string[] = [];
		const run = async () => {
			const req = { exerciseId, functionId: 'question', question: 'slow please', source: 'x' };
			for await (const { event } of me.tutor.askTutor(req, { signal: stop.signal })) {
				if (event.case === 'text') words.push(event.value);
				if (words.length === 2) stop.abort();
			}
		};
		await expect(run()).rejects.toThrow();
		await expect
			.poll(async () => (await me.tutor.getTutor({ exerciseId })).messages.map((m) => [m.answer, m.incomplete]))
			.toEqual([
				[false, false],
				[true, true]
			]);
		// And the next question is possible at once.
		await ask(me, 'and now?');
	});

	it('keeps what there is when the provider breaks off', async () => {
		const me = (await member()).browser;
		const { answer } = await ask(me, 'please break off');
		expect(answer).toMatchObject({ text: 'Look', incomplete: true });
	});

	it('answers one question at a time', async () => {
		const me = (await member()).browser;
		const first = ask(me, 'slow one');
		await new Promise((done) => setTimeout(done, 400));
		await refused(ask(me, 'second'), Code.ResourceExhausted);
		await first;
	});

	it('refuses what cannot be a question', async () => {
		const me = (await member()).browser;
		await refused(ask(me, ' '), Code.InvalidArgument);
		await refused(ask(me, 'x'.repeat(2001)), Code.InvalidArgument);
		await refused(ask(me, 'x', { source: 'x'.repeat((64 << 10) + 1) }), Code.InvalidArgument);
		await refused(ask(me, 'x', { exerciseId: 'rustlings/none' }), Code.NotFound);
		await refused(ask(me, 'x', { functionId: 'none' }), Code.FailedPrecondition);
		await refused(ask(me, '', { functionId: 'explain-selection' }), Code.InvalidArgument);
		const { answer } = await ask(me, '', { functionId: 'explain-selection', firstLine: 1, lastLine: 2 });
		expect(answer.text).toContain('Explain: lines 1 to 2');
	});
});

const broken = 'fn bigger(a: i32, b: i32) -> i32 {\n    a > b\n}\n\nfn main() {}\n';

describe('a change', () => {
	it.runIf(inject('hasRunner'))('comes when it is asked for, is run, and solves nothing', async () => {
		const me = (await member()).browser;
		const { answer } = await ask(me, '', { functionId: 'change', source: broken });
		expect(answer.text).not.toContain('```');
		expect(answer.change).toMatchObject({
			check: TutorCheck.PASSED,
			edits: [{ firstLine: 2, old: ['    a > b'], new: ['    if a > b { a } else { b }'], after: '}' }]
		});
		const { courses } = await me.courses.listCourses({});
		const state = courses.flatMap((c) => c.lessons.flatMap((l) => l.exercises)).find((e) => e.id === exerciseId)!.state;
		expect(state).toBe(WorkState.UNTOUCHED);
		// It is still there later.
		expect((await me.tutor.getTutor({ exerciseId })).messages[1]!.change).toEqual(answer.change);
	});

	it('is never offered by a function that may not', async () => {
		const me = (await member()).browser;
		const { answer } = await ask(me, 'Show me the change', { source: broken });
		expect(answer.change).toBeUndefined();
		expect(answer.changeLost).toBe(false);
		expect(answer.text).toBe('Look at [[2]] again. You asked: Show me the change');
	});

	it('says when it does not pass or does not fit', async () => {
		const a = t.admin.tutorAdmin;
		const mine = { name: 'Change', place: TutorPlace.QUESTION, instructions: 'x', modelId: t.models[0]!, maxOutput: 500, enabled: true, mayChange: true };
		const { id } = await a.saveTutorFunction({ function: mine });
		const me = (await member()).browser;
		const wrong = await ask(me, 'a wrong change', { functionId: id, source: broken });
		expect(wrong.answer.change?.check).toBe(inject('hasRunner') ? TutorCheck.FAILED : TutorCheck.UNSPECIFIED);
		const lost = await ask(me, 'a lost change', { functionId: id, source: broken });
		expect([lost.answer.change, lost.answer.changeLost]).toEqual([undefined, true]);
		await a.deleteTutorFunction({ id });
	});
});

describe('a picture', () => {
	it('is data of a known kind', async () => {
		const me = (await member()).browser;
		const draw = async (what: string) => (await ask(me, 'draw ' + what, { source: broken })).answer;
		const memory = await draw('memory');
		expect(memory.text).not.toContain('kind');
		expect(memory.pictures[0]).toMatchObject({ title: 'Who owns the list?', kind: { case: 'memory' } });
		const lives = await draw('lives');
		expect(lives.pictures[0]!.kind).toMatchObject({ case: 'lives', value: { firstLine: 1, troubleLine: 5 } });
		const page = await draw('page');
		expect(page.pictures[0]).toMatchObject({
			title: 'Who cleans up this memory?',
			kind: { case: 'page', value: { href: '/explained/ownership?language=rust&program=moved' } }
		});
		expect((await me.tutor.getTutor({ exerciseId })).messages.filter((m) => m.pictures.length)).toHaveLength(3);
	});
});

describe('the catalogue', () => {
	it('takes what has helped, and others get it once an admin has published it', async () => {
		const a = t.admin.tutorAdmin;
		const me = (await member()).browser;
		const other = (await member()).browser;
		const { answer } = await ask(me, 'draw memory', { source: broken });
		await refused(other.tutor.keepTutorPicture({ messageId: answer.id, index: 0 }), Code.NotFound);
		await refused(me.tutor.keepTutorPicture({ messageId: answer.id, index: 1 }), Code.NotFound);
		await me.tutor.keepTutorPicture({ messageId: answer.id, index: 0 });
		await me.tutor.keepTutorPicture({ messageId: answer.id, index: 0 });
		const mine = async () => (await a.getTutorAdmin({})).pictures.filter((p) => p.createdAt!.seconds >= answer.createdAt!.seconds);
		const waiting = await mine();
		expect(waiting).toHaveLength(1);
		expect(waiting[0]).toMatchObject({ about: 'Who owns the list?', language: 'rust', exerciseId, published: false, shown: 0 });

		// Nobody gets it before.
		const about = `owner of a list ${crypto.randomUUID()}`;
		const p = { id: waiting[0]!.id, about, language: 'rust', data: waiting[0]!.data };
		await a.saveTutorPicture({ ...p, published: false });
		expect((await ask(other, `draw finished: ${about}`)).answer.pictures).toEqual([]);

		await a.saveTutorPicture({ ...p, data: p.data.replace('Who owns the list?', 'Whose list is it?'), published: true });
		const again = (await ask(other, `draw finished: ${about}`)).answer;
		expect(again.pictures[0]).toMatchObject({ title: 'Whose list is it?', saved: true });
		// The lines were those of other code.
		const { kind } = again.pictures[0]!;
		expect(kind.case === 'memory' && kind.value.steps.map((s) => s.line)).toEqual([0, 0, 0]);
		expect((await mine())[0]).toMatchObject({ shown: 1, published: true });
		// What is in the catalogue does not come in again.
		await other.tutor.keepTutorPicture({ messageId: again.id, index: 0 });
		expect(await mine()).toHaveLength(1);

		// In C it is not offered.
		await agree(other, 'clings/11_pointers/deref');
		const inC = await ask(other, `draw finished: ${about}`, { exerciseId: 'clings/11_pointers/deref' });
		expect(inC.answer.pictures).toEqual([]);

		await a.deleteTutorPicture({ id: p.id });
		expect(await mine()).toEqual([]);
		// Who has seen it keeps it.
		expect((await other.tutor.getTutor({ exerciseId })).messages.at(-1)!.pictures).toHaveLength(1);
	});

	it('comes with pictures of KataLab, and takes those of an admin', async () => {
		const me = (await member()).browser;
		const prepared = await ask(me, 'draw finished: what the ? operator does with Ok and Err');
		expect(prepared.answer.pictures[0]).toMatchObject({ title: 'What does ? do?', saved: true, kind: { case: 'flow' } });

		const a = t.admin.tutorAdmin;
		const data = JSON.stringify({ kind: 'bytes', title: 'B', rows: [{ label: 'x', cells: [{ text: '1', of: 'a' }] }] });
		const { id } = await a.saveTutorPicture({ about: 'bytes', language: '', data });
		await a.deleteTutorPicture({ id });
		for (const bad of ['', '{}', '<svg>', '{"kind":"page","page":"lifetimes"}', '{"kind":"saved","picture":"clone"}']) {
			await refused(a.saveTutorPicture({ about: 'x', data: bad }), Code.InvalidArgument);
		}
		await refused(a.saveTutorPicture({ about: ' ', data }), Code.InvalidArgument);
		await refused(a.saveTutorPicture({ about: 'x', language: 'java', data }), Code.InvalidArgument);
		await refused(a.saveTutorPicture({ id: crypto.randomUUID(), about: 'x', data }), Code.NotFound);
	});
});

describe('who may what', () => {
	it('is closed to guests', async () => {
		const g = new Browser();
		expect((await g.site.getSite({})).tutor).toBe(true);
		const calls = [
			() => g.tutor.getTutor({ exerciseId }),
			() => ask(g, 'why?'),
			() => g.tutor.agreeToTutor({}),
			() => g.tutor.clearTutor({}),
			() => g.tutor.reportTutor({}),
			() => g.tutor.keepTutorPicture({}),
			() => g.tutorAdmin.getTutorAdmin({})
		];
		for (const call of calls) await refused(call(), Code.Unauthenticated);
	});

	it('leaves the administration to admins', async () => {
		const { tutorAdmin: a } = (await newPerson()).browser;
		const id = t.models[0]!;
		const calls = [
			() => a.getTutorAdmin({}),
			() => a.saveTutorSettings({ settings: t.settings }),
			() => a.saveTutorProvider({ provider: t.provider }),
			() => a.deleteTutorProvider({ id }),
			() => a.saveTutorModel({ model: { providerId: t.provider.id, name: 'x' } }),
			() => a.deleteTutorModel({ id }),
			() => a.saveTutorFunction({ function: { name: 'x' } }),
			() => a.deleteTutorFunction({ id: 'x' }),
			() => a.tryTutor({ modelId: id }),
			() => a.blockFromTutor({ accountId: id, blocked: true }),
			() => a.dismissTutorReport({ messageId: id }),
			() => a.saveTutorPicture({ about: 'x', data: '{}' }),
			() => a.deleteTutorPicture({ id })
		];
		for (const call of calls) await refused(call(), Code.PermissionDenied);
	});
});

describe('the administration', () => {
	it('never shows a key, and sends none to another address', async () => {
		const a = t.admin.tutorAdmin;
		const res = await a.getTutorAdmin({});
		expect(JSON.stringify(res, (_, v) => (typeof v === 'bigint' ? String(v) : v))).not.toContain('sk-test');
		expect(res.providers.find((p) => p.id === t.provider.id)?.hasKey).toBe(true);
		const moved = { ...t.provider, url: 'https://api.anthropic.com' };
		expect(await refused(a.saveTutorProvider({ provider: moved }), Code.InvalidArgument)).toContain('key again');
		for (const url of ['http://192.168.1.1', inject('model'), 'file:///etc/passwd']) {
			await refused(a.saveTutorProvider({ provider: { ...t.provider, url }, key: 'x' }), Code.InvalidArgument);
		}
	});

	it('keeps what is in use and names it', async () => {
		const a = t.admin.tutorAdmin;
		expect(await refused(a.deleteTutorModel({ id: t.models[0]! }), Code.FailedPrecondition)).toMatch(/Explain this error|Show me the change/);
		await refused(a.deleteTutorProvider({ id: t.provider.id }), Code.FailedPrecondition);
		await refused(a.deleteTutorFunction({ id: 'question' }), Code.FailedPrecondition);
	});

	it('adds functions, tries instructions and goes back to former ones', async () => {
		const a = t.admin.tutorAdmin;
		const mine = { name: 'Praise me', place: TutorPlace.EXERCISE, instructions: 'Say what is good.', modelId: t.models[0]!, maxOutput: 500, adminsOnly: true, enabled: true };
		const { id } = await a.saveTutorFunction({ function: mine });
		await a.saveTutorFunction({ function: { ...mine, id, instructions: 'Be strict.' } });
		const saved = (await a.getTutorAdmin({})).functions.find((f) => f.id === id);
		expect(saved).toMatchObject({ instructions: 'Be strict.', former: ['Say what is good.'], original: '', builtIn: false });
		// For admins only, until it is good enough.
		const me = (await member()).browser;
		const names = async (b: Browser) => (await b.tutor.getTutor({ exerciseId })).offers.map((o) => o.name);
		expect(await names(me)).not.toContain('Praise me');
		expect(await names(t.admin)).toContain('Praise me');

		const trial = { modelId: t.models[0]!, instructions: 'TRIAL INSTRUCTION', exerciseId, question: 'how?', maxOutput: 500 };
		expect(await a.tryTutor(trial)).toMatchObject({ text: 'Look at [[2]] again. You asked: how?', cost: price });
		expect((await asked()).at(-1)!.body.messages[0]!.content).toContain('TRIAL INSTRUCTION');
		await a.deleteTutorFunction({ id });
	});

	it('asks the second model if the first one fails, and counts once', async () => {
		const two = await withTutor(['broken', 'test-model']);
		const me = (await member()).browser;
		const cost = async () => (await two.admin.tutorAdmin.getTutorAdmin({})).costToday;
		const before = await cost();
		await ask(me, 'anybody there?');
		// The one that failed has cost nothing.
		expect((await cost()) - before).toBe(price);

		const none = await withTutor(['broken']);
		const other = (await member()).browser;
		expect(await refused(ask(other, 'anybody there?'), Code.Unavailable)).not.toContain('out of order');
		expect(await refused(none.admin.tutorAdmin.tryTutor({ modelId: none.models[0]! }), Code.Unavailable)).toContain('out of order');
		t = await withTutor();
	});
});

describe('limits', () => {
	const set = (change: object) => t.admin.tutorAdmin.saveTutorSettings({ settings: { ...t.settings, ...change } });

	it('hold for a person and for a network', async () => {
		const me = (await member()).browser;
		await set({ perMinute: 2 });
		await ask(me, '1');
		await ask(me, '2');
		expect(await refused(ask(me, '3'), Code.ResourceExhausted)).toContain('2 questions a minute');
		// A refused question is not in the conversation.
		expect((await me.tutor.getTutor({ exerciseId })).messages).toHaveLength(4);
		await set({ perDay: 2 });
		expect(await refused(ask(me, '3'), Code.ResourceExhausted)).toContain('2 questions a day');

		await set({ perAddressDay: 2 });
		const [a, b] = [(await member()).browser, (await member()).browser];
		a.address = b.address = '203.0.113.' + Math.floor(Math.random() * 256);
		await ask(a, '1');
		await ask(b, '1');
		expect(await refused(ask(a, '2'), Code.ResourceExhausted)).toContain('from one network');
		await set({});
	});

	it('stop everybody at the budget, and tell the admin before', async () => {
		const a = t.admin.tutorAdmin;
		const me = (await member()).browser;
		// Answers that break off are booked with their highest cost, so something is spent in any case.
		for (let i = 0; i < 6; i++) await ask(me, 'please break off');
		const { costMonth, costToday } = await a.getTutorAdmin({});
		// The highest cost of a question does not fit any more, its real cost would.
		await set({ dayBudget: costToday + price });
		expect(await refused(ask(me, 'one more'), Code.ResourceExhausted)).toContain('budget for today');
		await set({ monthBudget: costMonth + price });
		expect(await refused(ask(me, 'one more'), Code.ResourceExhausted)).toContain('this month');
		expect((await a.getTutorAdmin({})).costToday).toBe(costToday);

		await set({ monthBudget: costMonth + 60_000n });
		await ask(me, 'one more');
		// That was more than 80 %.
		await expect.poll(() => mailTo(inject('admin').email).catch(() => ''), { timeout: 15_000 }).toContain('the budget of this month');
		await set({});
		expect((await a.getTutorAdmin({})).costToday).toBe(costToday + price);
	});

	it('switch off for one or for all', async () => {
		const a = t.admin.tutorAdmin;
		const p = await member();
		await ask(p.browser, 'x');
		const accountId = (await p.browser.accounts.getMe({})).account!.id;
		await a.blockFromTutor({ accountId, blocked: true });
		await refused(ask(p.browser, 'x'), Code.PermissionDenied);
		expect((await a.getTutorAdmin({})).accounts.find((x) => x.email === p.email)?.blocked).toBe(true);
		await a.blockFromTutor({ accountId, blocked: false });
		await ask(p.browser, 'x');

		await set({ enabled: false });
		expect((await p.browser.tutor.getTutor({ exerciseId })).offers).toEqual([]);
		expect((await new Browser().site.getSite({})).tutor).toBe(false);
		await refused(ask(p.browser, 'x'), Code.FailedPrecondition);
		await set({});
	});
});
