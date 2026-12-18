import { states, type State } from '#lib/asm/stepper.js';
import { courses as api, errorText, runs } from '#lib/api.js';
import { WorkState } from '#lib/gen/katalab/v1/course_pb.js';
import { RunStepKind, RunVerdict } from '#lib/gen/katalab/v1/run_pb.js';
import type { DesignLesson, DesignTask } from '#lib/gen/katalab/v1/course_pb.js';
import { session } from '#lib/session.svelte.js';
import { plain } from './ansi.js';
import { beltOf, type Belt } from './belt.js';
import { Draft, type Saved } from './draft.svelte.js';
import { adopt, guestEntry, guestRemote, lastOfGuest, storage } from './guest.js';
import { marks, type Mark } from './messages.js';
import { after, noTries, type Tries } from './tries.js';

export interface Summary {
	id: string;
	name: string;
	description: string;
	lesson: string;
	course: string;
	state: WorkState;
	/** Concept ids, the main one first. */
	concepts: string[];
	/** For a problem: easy, medium or hard. */
	difficulty: string;
	/** In the system design course: "lesson" or "task". */
	item: string;
}
export interface Area {
	id: string;
	name: string;
	about: string;
}
export interface Concept {
	id: string;
	name: string;
	area: string;
	explanation: string;
}
export interface Lesson {
	id: string;
	name: string;
	exercises: Summary[];
	/** For a pattern: the patterns before it, and its introduction (spec 009). */
	requires: string[];
	intro: string;
}
export interface Course {
	id: string;
	name: string;
	description: string;
	origin: string;
	license: string;
	credits: string;
	lessons: Lesson[];
	/** Every exercise in order. */
	all: Summary[];
	next: string;
	/** "exercises", "problems" for the algorithms course (spec 009) or "design" (spec 010). */
	kind: string;
	/** For problems: the languages that can be run now. */
	languages: string[];
}

/** A problem in one language, as the page shows it. */
export interface ProblemDesk {
	id: string;
	difficulty: string;
	classic: string;
	limits: string;
	languages: string[];
	examples: { input: string; expected: string; explanation: string }[];
}

export interface Result {
	verdict: RunVerdict;
	limit: string;
	steps: { kind: RunStepKind; output: string; truncated: boolean; ms: number }[];
	marks: Mark[];
	/** The text that was checked. */
	source: string;
	/** For a problem: the cases, how many passed of how many, and the first that failed. */
	cases: {
		index: number;
		example: boolean;
		passed: boolean;
		shown: boolean;
		input: string;
		expected: string;
		actual: string;
		size: string;
		ms: number;
		slow: boolean;
		correct: boolean;
	}[];
	passed: number;
	total: number;
	failed: number;
	/** What the problem expects, for "too slow". */
	complexity: string;
	/** Every case ran, not only the examples. */
	submitted: boolean;
	/** For assembly: the states of the stepper and how the trace ended (spec 011). */
	trace?: { states: State[]; end: string };
}

/** Everything the page knows about one exercise; stays while it is open. */
export class Desk {
	run = $state<'idle' | 'sending' | 'waiting' | 'running'>('idle');
	position = $state(0);
	/** Seconds until the run probably starts. */
	estimate = $state(0);
	result = $state.raw<Result>();
	problem = $state('');
	hintOpen = $state(false);
	/** The runs since it was solved last. */
	tries = $state.raw<Tries>(noTries);
	/** For a problem: the languages it is solved in. */
	solvedIn = $state<string[]>([]);
	/** The belt that the last run has earned. */
	earned = $state.raw<Belt>();
	/** Cursor and scroll position, for the editor. */
	view: unknown;
	/** For a lesson of the system design course (spec 010). */
	lesson: DesignLesson | undefined;
	/** For a design task (spec 010); its draft holds the design as JSON. */
	task: DesignTask | undefined;
	private abort: AbortController | undefined;

	constructor(
		readonly id: string,
		readonly name: string,
		readonly language: string,
		readonly description: string,
		readonly hint: string,
		readonly intro: string,
		/** The source as it came. */
		readonly original: string,
		readonly draft: Draft,
		/** Concept ids, the main one first. */
		readonly concepts: string[] = [],
		/** Set on a review copy: the exercise the review counts for (spec 008). */
		readonly reviewFor = '',
		/** Set for a problem in one language (spec 009). */
		readonly problemInfo: ProblemDesk | undefined = undefined
	) {}

	get busy() {
		return this.run !== 'idle';
	}

	/** Ends a run whose result nobody waits for any more. */
	stop() {
		this.abort?.abort();
		this.abort = undefined;
		this.run = 'idle';
	}

	/** submit: for a problem, every case; otherwise its examples. */
	async check(submit = false) {
		this.stop();
		const mine = (this.abort = new AbortController());
		const source = this.draft.source;
		this.run = 'sending';
		this.problem = '';
		this.earned = undefined;
		// From before the run: the live stream may bring "solved" before its result.
		let before = learn.loaded ? learn.belt(this.id) : undefined;
		void this.draft.flush();
		try {
			for await (const { event } of runs.checkSolution({ exerciseId: this.id, source, reviewFor: this.reviewFor, submit }, { signal: mine.signal })) {
				if (this.abort !== mine) return;
				if (event.case === 'waiting') {
					this.run = 'waiting';
					this.position = event.value.position;
					this.estimate = Number(event.value.estimate?.seconds ?? 0n);
				} else if (event.case === 'started') this.run = 'running';
				else if (event.case === 'result') {
					const { verdict, limit, steps, cases, passed, total, failed, complexity, trace } = event.value;
					this.result = {
						verdict,
						limit,
						source,
						cases: cases.map((c) => ({ ...c })),
						passed,
						total,
						failed,
						complexity,
						submitted: submit,
						steps: steps.map((s) => ({
							kind: s.kind,
							output: s.output,
							truncated: s.truncated,
							ms: s.duration ? Number(s.duration.seconds) * 1000 + s.duration.nanos / 1e6 : 0
						})),
						marks: marks(plain(steps.at(-1)?.output ?? '')),
						trace: trace?.steps.length ? { states: states(trace), end: trace.end } : undefined
					};
					this.tries = after(this.tries, verdict);
					// The examples of a problem passing is not solving it.
					if (verdict === RunVerdict.SOLVED && !this.reviewFor && (!this.problemInfo || submit)) {
						if (this.problemInfo && !this.solvedIn.includes(this.language)) this.solvedIn = [...this.solvedIn, this.language];
						before ??= learn.belt(this.id);
						learn.note(this.id, WorkState.SOLVED);
						const after = learn.belt(this.id);
						if (after !== before) this.earned = after;
					}
				}
			}
		} catch (err) {
			if (this.abort === mine) this.problem = errorText(err);
		} finally {
			if (this.abort === mine) {
				this.abort = undefined;
				this.run = 'idle';
			}
		}
	}
}

/** The courses, the progress and the exercises that were opened. */
class Learn {
	courses = $state<Course[]>([]);
	latest = $state('');
	loaded = $state(false);
	areas = $state.raw<Area[]>([]);
	concepts = $state.raw<Concept[]>([]);
	/** The concepts of each explainer, the main one first. */
	explainerConcepts = $state.raw(new Map<string, string[]>());
	private desks = new Map<string, Promise<Desk>>();
	private owner = '';

	/** Forgets everything if somebody else has signed in. */
	private claim() {
		const me = session.me?.id ?? '';
		if (me === this.owner) return;
		this.owner = me;
		this.desks.clear();
		this.courses = [];
		this.loaded = false;
	}

	async load() {
		this.claim();
		const res = await api.listCourses({});
		this.courses = res.courses.map((c) => {
			const lessons = c.lessons.map((l) => ({
				id: l.id,
				name: l.name,
				requires: l.requires,
				intro: l.intro,
				exercises: l.exercises.map((e) => ({
					id: e.id,
					name: e.name,
					description: e.description,
					state: e.state,
					lesson: l.name,
					course: c.id,
					concepts: e.concepts,
					difficulty: e.difficulty,
					item: e.item
				}))
			}));
			return {
				id: c.id,
				name: c.name,
				description: c.description,
				origin: c.origin,
				license: c.license,
				credits: c.credits,
				next: c.continueExerciseId,
				kind: c.kind,
				languages: c.languages,
				lessons,
				all: []
			};
		});
		// From the state's own objects, so that a change shows everywhere.
		for (const c of this.courses) c.all = c.lessons.flatMap((l) => l.exercises);
		this.latest = res.latestCourseId;
		this.areas = res.areas.map((a) => ({ id: a.id, name: a.name, about: a.about }));
		this.concepts = res.concepts.map((k) => ({ id: k.id, name: k.name, area: k.areaId, explanation: k.explanation }));
		this.explainerConcepts = new Map(res.explainers.map((x) => [x.id, x.concepts]));
		if (!session.me) this.overlay();
		this.loaded = true;
	}

	/** The server does not know what a guest has typed; the browser does. */
	private overlay() {
		const last = lastOfGuest();
		for (const c of this.courses) {
			for (const e of c.all) if (guestEntry(e.id)?.started) this.note(e.id, WorkState.STARTED);
			const at = c.all.findIndex((e) => e.id === last);
			if (at < 0) continue;
			this.latest = c.id;
			c.next = c.all[at]!.state === WorkState.SOLVED ? (nextUnsolved(c.all, at)?.id ?? '') : last;
		}
	}

	/** Takes the work of the guest along into the account. */
	async adopt() {
		const me = session.me;
		if (!me) return;
		await api.adoptGuest({});
		await adopt(me.id, (exerciseId, source) => api.saveWork({ exerciseId, source, version: 0n }));
	}

	course(id: string | undefined) {
		return this.courses.find((c) => c.id === id);
	}

	/** Opens an exercise; a second time it is as it was left. */
	open(id: string): Promise<Desk> {
		this.claim();
		let desk = this.desks.get(id);
		if (!desk) {
			desk = this.fetch(id);
			this.desks.set(id, desk);
			desk.catch(() => this.desks.delete(id));
		}
		return desk;
	}

	private async fetch(id: string): Promise<Desk> {
		const { exercise: e, work: w } = await api.getExercise({ id });
		const note = (state: WorkState) => this.note(id, state);
		let draft: Draft;
		if (!session.me) {
			const remote = guestRemote(id, e!.source, (started) => note(started ? WorkState.STARTED : WorkState.UNTOUCHED));
			// Saving is quick here, so it needs no second copy.
			draft = new Draft(await remote.load(), remote, undefined, '', 0);
		} else {
			const remote = {
				save: async (source: string, version: bigint) => {
					const { work } = await api.saveWork({ exerciseId: id, source, version });
					note(work!.state);
					return work!;
				},
				load: async () => (await api.getExercise({ id })).work!
			};
			draft = new Draft(w!, remote, storage(), `katalab:${this.owner}:${id}`);
		}
		const p = e!.problem;
		const problem = p
			? {
					id: p.id,
					difficulty: p.difficulty,
					classic: p.classic,
					limits: p.limits,
					languages: p.languages,
					examples: p.examples.map((x) => ({ input: x.input, expected: x.expected, explanation: x.explanation }))
				}
			: undefined;
		const desk = new Desk(e!.id, e!.name, e!.language, e!.description, e!.hint, e!.intro, e!.source, draft, e!.concepts, '', problem);
		desk.solvedIn = [...(p?.solvedIn ?? [])];
		desk.lesson = e!.lesson;
		desk.task = e!.task;
		return desk;
	}

	/**
	 * A review copy: the original code, kept in memory only. Nothing is saved
	 * and its runs solve nothing (FR-011).
	 */
	async review(id: string, reviewFor: string): Promise<Desk> {
		const { exercise: e } = await api.getExercise({ id });
		const original = { source: e!.source, version: 0n };
		const remote = { load: async () => original, save: async (source: string, version: bigint) => ({ source, version: version + 1n }) };
		return new Desk(e!.id, e!.name, e!.language, e!.description, e!.hint, e!.intro, e!.source, new Draft(original, remote, undefined, '', 0), e!.concepts, reviewFor);
	}

	/** Fetches what is probably opened next. */
	prepare(ids: (string | undefined)[]) {
		for (const id of ids) if (id) this.open(id).catch(() => {});
	}

	/** The belt in the course of this exercise. */
	belt(id: string): Belt {
		const all = this.course(id.split('/')[0])?.all ?? [];
		return beltOf(solvedOf(all), all.length);
	}

	/** Another page of the account, or this one, has changed a work. */
	changed(id: string, work: Saved & { state: WorkState }) {
		if (!session.me) return;
		this.claim();
		this.note(id, work.state);
		this.desks
			.get(id)
			?.then((d) => d.draft.receive(work))
			.catch(() => {});
	}

	/** Reads again what the page shows, after a time without news. */
	async resync() {
		if (!session.me) return;
		this.claim();
		const desks = [...this.desks];
		if (this.loaded) {
			const res = await api.listCourses({});
			for (const c of res.courses) {
				const here = this.course(c.id);
				if (!here) continue;
				here.next = c.continueExerciseId;
				for (const e of c.lessons.flatMap((l) => l.exercises)) this.note(e.id, e.state);
			}
			this.latest = res.latestCourseId;
		}
		await Promise.all(
			desks.map(async ([id, desk]) => {
				const d = await desk;
				const { work } = await api.getExercise({ id });
				d.draft.receive(work!);
			})
		);
	}

	/** The state of an exercise has changed; solved stays solved. */
	note(id: string, state: WorkState) {
		const e = this.course(id.split('/')[0])?.all.find((x) => x.id === id);
		if (e && e.state !== WorkState.SOLVED) e.state = state;
	}
}

export const learn = new Learn();

export function solvedOf(list: Summary[]): number {
	return list.filter((e) => e.state === WorkState.SOLVED).length;
}

/** Where a lesson is opened: its first unsolved exercise. */
export function entryOf(l: Lesson): string {
	return (l.exercises.find((e) => e.state !== WorkState.SOLVED) ?? l.exercises[0]!).id;
}

/** The next unsolved exercise after the one at `at`, from the start again if need be. */
export function nextUnsolved(all: Summary[], at: number): Summary | undefined {
	for (let i = 1; i < all.length; i++) {
		const e = all[(at + i) % all.length]!;
		if (e.state !== WorkState.SOLVED) return e;
	}
}

export const verdicts: Record<RunVerdict, string> = {
	[RunVerdict.UNSPECIFIED]: 'No verdict',
	[RunVerdict.SOLVED]: 'Solved',
	[RunVerdict.DOES_NOT_COMPILE]: 'Does not compile',
	[RunVerdict.TESTS_FAILED]: 'Tests failed',
	[RunVerdict.LINT_FAILED]: 'Works, but the linter complains',
	[RunVerdict.PROGRAM_FAILED]: 'The program failed',
	[RunVerdict.TIME_LIMIT]: 'Took too long',
	[RunVerdict.MEMORY_LIMIT]: 'Needed too much memory',
	[RunVerdict.OUTPUT_LIMIT]: 'Wrote too much',
	[RunVerdict.WRONG_ANSWER]: 'Wrong answer',
	[RunVerdict.TOO_SLOW]: 'Too slow'
};

/** Why a problem was too slow, in words; empty for any other verdict. */
export function slowWords(r: Pick<Result, 'verdict' | 'cases' | 'failed' | 'complexity'>): string {
	if (r.verdict !== RunVerdict.TOO_SLOW) return '';
	const c = r.cases.find((x) => x.index === r.failed);
	const where = `case ${r.failed + 1}${c?.size ? ` (${c.size})` : ''}`;
	const how = c?.slow && c.correct ? `Correct, but too slow on ${where}: ${c.ms} ms.` : `Too slow on ${where}.`;
	return r.complexity ? `${how} This problem expects ${r.complexity}.` : how;
}

/** The languages of problems, as their names are written. */
export const languageNames: Record<string, string> = { rust: 'Rust', c: 'C', go: 'Go', python: 'Python', cpp: 'C++', asm: 'Assembly' };

/** The language a problem opens in: the one used last, or Python, if it can run now; else the first that can. */
export function preferredLanguage(store: Pick<Storage, 'getItem'> | undefined, available: string[]): string {
	const l = store?.getItem('katalab:problem-language') ?? '';
	return [l, 'python', ...available].find((x) => available.includes(x)) ?? 'python';
}

export const stepNames: Record<RunStepKind, string> = {
	[RunStepKind.UNSPECIFIED]: '',
	[RunStepKind.BUILD]: 'Compiler',
	[RunStepKind.TEST]: 'Tests',
	[RunStepKind.LINT]: 'Linter',
	[RunStepKind.RUN]: 'Program'
};
