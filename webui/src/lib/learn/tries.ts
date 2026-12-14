import { RunVerdict } from '#lib/gen/katalab/v1/run_pb.js';

/** How far a run has come; more is nearer to the solution. */
const reached: Partial<Record<RunVerdict, number>> = {
	[RunVerdict.DOES_NOT_COMPILE]: 0,
	[RunVerdict.PROGRAM_FAILED]: 1,
	[RunVerdict.TIME_LIMIT]: 1,
	[RunVerdict.MEMORY_LIMIT]: 1,
	[RunVerdict.OUTPUT_LIMIT]: 1,
	[RunVerdict.TESTS_FAILED]: 1,
	[RunVerdict.LINT_FAILED]: 2
};

/** After so many failed runs in a row the tutor offers help. */
export const patience = 3;

/** The runs of an exercise since it was solved last. */
export interface Tries {
	failed: number;
	/** The furthest that a run has come, and the first. */
	best: number;
	first: number;
}
export const noTries: Tries = { failed: 0, best: -1, first: -1 };

export function after(t: Tries, verdict: RunVerdict): Tries {
	if (verdict === RunVerdict.SOLVED) return noTries;
	const far = reached[verdict];
	if (far === undefined) return t;
	return { failed: t.failed + 1, best: Math.max(t.best, far), first: t.first < 0 ? far : t.first };
}

/** What already works, in a true sentence; empty if there is nothing to say. */
export function works(t: Tries, verdict: RunVerdict): string {
	if (verdict === RunVerdict.LINT_FAILED) return 'Your code does what it should, only its style is left.';
	const far = reached[verdict] ?? 0;
	if (far > t.first && t.first >= 0) return 'It compiles now, that is further than at the beginning.';
	if (far >= 1) return 'It compiles, so the language is on your side already.';
	return '';
}

const key = 'katalab:no-help-offers';
export function offersWanted(store: Pick<Storage, 'getItem'> | undefined): boolean {
	return store?.getItem(key) !== '1';
}
export function refuseOffers(store: Pick<Storage, 'setItem'> | undefined) {
	try {
		store?.setItem(key, '1');
	} catch {
		// Then it is asked again the next time.
	}
}
