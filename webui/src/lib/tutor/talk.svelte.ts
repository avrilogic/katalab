import { errorText, tutor } from '#lib/api.js';
import { TutorPlace, type TutorMessage, type TutorOffer, type TutorRecipient } from '#lib/gen/katalab/v1/tutor_pb.js';
import { RunVerdict } from '#lib/gen/katalab/v1/run_pb.js';
import { plain } from '#lib/learn/ansi.js';
import { verdicts, type Desk } from '#lib/learn/learn.svelte.js';
import { session } from '#lib/session.svelte.js';
import { linesOf, piecesOf, type Lines } from './text.js';

export type Said = Pick<TutorMessage, 'id' | 'text' | 'answer' | 'incomplete' | 'reported'> &
	Partial<Pick<TutorMessage, 'change' | 'changeLost' | 'pictures' | 'review' | 'reviewLost' | 'diagram'>> & {
		/** What was asked, as long as the page is open. */
		offer?: TutorOffer;
	};

interface Question {
	offer: TutorOffer;
	text: string;
	lines?: Lines;
}

/** The output of a run that goes along, in characters; the server cuts it as well. */
const maxOutput = 16_000;

/** The conversation with the tutor about one exercise. */
export class Talk {
	offers = $state.raw<TutorOffer[]>([]);
	/** To whom questions would go and who has not been agreed to yet. */
	askFor = $state.raw<TutorRecipient[]>([]);
	messages = $state.raw<Said[]>([]);
	/** The answer that is being written; undefined if there is none. */
	writing = $state<string>();
	/** The change is being run. */
	checking = $state(false);
	problem = $state('');
	/** The question that waits for the agreement. */
	waiting = $state.raw<Question>();
	/** The code the newest answer is about, and what it points at in there. */
	private about = $state.raw<{ source: string; lines: Lines[] }>();
	private abort: AbortController | undefined;

	constructor(readonly desk: Desk) {}

	get busy() {
		return this.writing !== undefined;
	}

	/** The marks for the editor; they end with the first change of the code. */
	get marks(): Lines[] {
		return this.about && this.about.source === this.desk.draft.source ? this.about.lines : [];
	}

	offersAt(place: TutorPlace) {
		return this.offers.filter((o) => o.place === place);
	}

	async load() {
		try {
			const res = await tutor.getTutor({ exerciseId: this.desk.id });
			this.offers = res.offers;
			this.askFor = res.askFor;
			this.messages = res.messages;
		} catch (err) {
			this.problem = errorText(err);
		}
	}

	async agree() {
		try {
			await tutor.agreeToTutor({ providerIds: this.askFor.map((p) => p.providerId) });
		} catch (err) {
			this.problem = errorText(err);
			return;
		}
		// The other exercises know it as well.
		for (const t of talks.values()) t.askFor = [];
		const q = this.waiting;
		this.waiting = undefined;
		if (q) await this.ask(q.offer, q.text, q.lines);
	}

	stop() {
		this.abort?.abort();
	}

	/** Returns whether the question was taken. */
	async ask(offer: TutorOffer, text = '', lines?: Lines): Promise<boolean> {
		if (this.busy) return false;
		this.problem = '';
		if (this.askFor.length) {
			this.waiting = { offer, text, lines };
			return true;
		}
		const mine = (this.abort = new AbortController());
		const source = this.desk.draft.source;
		const r = this.desk.result;
		const failed = r && r.verdict !== RunVerdict.SOLVED;
		this.about = undefined;
		this.writing = '';
		let taken = false;
		const keep = (m: Said) => (this.messages = [...this.messages, m]);
		try {
			const stream = tutor.askTutor(
				{
					exerciseId: this.desk.id,
					functionId: offer.functionId,
					question: text,
					source,
					verdict: r ? verdicts[r.verdict] + (r.limit ? `: the limit is ${r.limit}` : '') + (r.source === source ? '' : ' (this was an earlier version of the code)') : '',
					output: failed ? plain(r.steps.map((s) => s.output).join('\n')).slice(0, maxOutput) : '',
					firstLine: lines?.first ?? 0,
					lastLine: lines?.last ?? 0
				},
				{ signal: mine.signal }
			);
			for await (const { event } of stream) {
				if (event.case === 'question') {
					taken = true;
					keep(event.value);
				} else if (event.case === 'text') {
					this.writing += event.value;
				} else if (event.case === 'checking') {
					this.checking = true;
				} else if (event.case === 'answer') {
					this.writing = undefined;
					keep({ ...event.value, offer });
					this.about = { source, lines: linesOf(piecesOf(event.value.text), source.split('\n').length) };
				}
			}
		} catch (err) {
			// What has arrived stays; the server has kept it as well.
			if (this.writing) keep({ id: '', text: this.writing, answer: true, incomplete: true, reported: false });
			if (!mine.signal.aborted) this.problem = errorText(err);
		} finally {
			this.writing = undefined;
			this.checking = false;
		}
		return taken;
	}

	async clear() {
		this.stop();
		try {
			await tutor.clearTutor({ exerciseId: this.desk.id });
			this.messages = [];
			this.about = undefined;
			this.problem = '';
		} catch (err) {
			this.problem = errorText(err);
		}
	}

	/** A picture has helped; returns whether the server has heard it. */
	async helped(messageId: string, index: number): Promise<boolean> {
		try {
			await tutor.keepTutorPicture({ messageId, index });
			return true;
		} catch (err) {
			this.problem = errorText(err);
			return false;
		}
	}

	async report(id: string) {
		try {
			await tutor.reportTutor({ messageId: id });
			this.messages = this.messages.map((m) => (m.id === id ? { ...m, reported: true } : m));
		} catch (err) {
			this.problem = errorText(err);
		}
	}
}

const talks = new Map<Desk, Talk>();

/** Every conversation was deleted. */
export const forgetTalks = () => talks.clear();

/** The conversation that belongs to this desk; a desk belongs to one person. */
export function talkOf(desk: Desk): Talk {
	let talk = talks.get(desk);
	if (!talk) {
		talks.set(desk, (talk = new Talk(desk)));
		if (session.me) void talk.load();
	}
	return talk;
}
