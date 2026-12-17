// What For You and the profile share (specs/008-for-you, stories 3 and 4).
import { TodayWhy } from '#lib/gen/katalab/v1/practice_pb.js';

/** The date in the reader's zone, YYYY-MM-DD: the day of today's list. */
export function localDay(d = new Date()): string {
	const two = (n: number) => String(n).padStart(2, '0');
	return `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`;
}

/** The five steps of a slider, from 0 to 4. */
export const importanceWords = ['not at all', 'a little', 'somewhat', 'much', 'very'];

export const minuteChoices = [10, 20, 40];

export const languages = [
	{ id: 'rust', name: 'Rust' },
	{ id: 'c', name: 'C' },
	{ id: 'both', name: 'Both' }
];

export const whyWords: Record<TodayWhy, string> = {
	[TodayWhy.UNSPECIFIED]: '',
	[TodayWhy.START]: 'To begin',
	[TodayWhy.PATH]: 'Next step',
	[TodayWhy.GAP]: 'Catch up',
	[TodayWhy.EXPLAIN]: 'Explained',
	[TodayWhy.STRETCH]: 'Stretch',
	[TodayWhy.MORE]: 'One more',
	[TodayWhy.REVIEW]: 'Review'
};

/** Where an entry of an exercise leads: a review opens a copy. */
export function hrefOf(target: string, reviewFor: string): string {
	return reviewFor ? `/${target}?review=${encodeURIComponent(reviewFor)}` : `/${target}`;
}

/** The streak in words; empty when there is none. */
export function streakWords(days: number, doneToday: boolean): string {
	if (days === 0) return '';
	const n = days === 1 ? '1 day' : `${days} days`;
	return doneToday ? `${n} in a row, today included.` : `${n} in a row so far.`;
}

/** The first question of a new member: what they want. */
export const goals = [
	{ id: 'start', label: 'Learn a language from the start', importance: { basics: 4 } },
	{ id: 'memory', label: 'Understand memory, pointers and ownership', importance: { memory: 4, lowlevel: 3 } },
	{ id: 'safe', label: 'Write code that fails less', importance: { errors: 4, types: 3 } },
	{ id: 'concurrency', label: 'Get threads and shared state right', importance: { concurrency: 4, memory: 3 } }
] as const;

export type Goal = (typeof goals)[number]['id'];

/** The profile that the three questions give. */
export function answered(goal: Goal | undefined, language: string, minutes: number) {
	const importance: Record<string, number> = { ...(goals.find((g) => g.id === goal)?.importance ?? {}) };
	return { importance, language, minutes, streak: true };
}
