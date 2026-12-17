// What the pages of the administration share.
import { TutorPlace } from '#lib/gen/katalab/v1/tutor_pb.js';

/** Amounts travel in millionths of a dollar. */
const unit = 1_000_000;

/** "$1.25"; small amounts with as many digits as they need to be seen. */
export function dollars(amount: bigint): string {
	const n = Number(amount) / unit;
	const digits = n === 0 || n >= 0.1 ? 2 : n >= 0.001 ? 4 : 6;
	return '$' + n.toLocaleString('en', { minimumFractionDigits: 2, maximumFractionDigits: digits });
}

export const toField = (amount: bigint) => String(Number(amount) / unit);

/** The amount typed into a field; undefined if it is none. */
export function fromField(text: string | number): bigint | undefined {
	const s = String(text).trim().replace(',', '.');
	return /^\d{1,7}(\.\d{1,6})?$/.test(s) ? BigInt(Math.round(Number(s) * unit)) : undefined;
}

export const placeNames: Record<TutorPlace, string> = {
	[TutorPlace.UNSPECIFIED]: '',
	[TutorPlace.ERROR]: 'below a failed run',
	[TutorPlace.SELECTION]: 'at selected code',
	[TutorPlace.EXERCISE]: 'always, as a button',
	[TutorPlace.QUESTION]: 'the field for questions',
	[TutorPlace.SOLVED]: 'below a run that has solved it',
	[TutorPlace.FOR_YOU]: 'on For You, with the concept map',
	[TutorPlace.DESIGN_REVIEW]: 'on a design task, as its review'
};

/** Prices for a million tokens as of 2026-12-14, platform.claude.com/docs/en/about-claude/pricing. */
export const presets = [
	{ name: 'claude-sonnet-5-5', input: '2', cached: '0.1', output: '10', effort: 'low' },
	{ name: 'claude-haiku-5-5', input: '0.1', cached: '0.01', output: '0.5', effort: 'low' },
	{ name: 'claude-opus-5-5', input: '4', cached: '0.2', output: '20', effort: 'low' }
];
