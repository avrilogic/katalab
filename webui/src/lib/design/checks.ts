import type { DesignCheck } from '#lib/gen/katalab/v1/course_pb.js';

/** An answer to one check, as CompleteLesson takes it. */
export interface Answer {
	choice: number;
	/** Indexes of the items in the learner's order. */
	order: number[];
	number: number;
}

export const noAnswer: Answer = { choice: -1, order: [], number: NaN };

type Check = Pick<DesignCheck, 'kind' | 'correct' | 'items' | 'value' | 'factor'>;

/** The same rule as `right` in backend/crates/core/src/course/check.rs, so that the page answers at once. */
export function right(c: Check, a: Answer): boolean {
	switch (c.kind) {
		case 'choice':
			return a.choice === c.correct;
		case 'order':
			return a.order.length === c.items.length && a.order.every((n, i) => n === i);
		case 'estimate':
			return Number.isFinite(a.number) && a.number > 0 && a.number >= c.value / c.factor && a.number <= c.value * c.factor;
	}
	return false;
}

const suffixes: Record<string, number> = { k: 1e3, thousand: 1e3, m: 1e6, million: 1e6, mio: 1e6, g: 1e9, b: 1e9, billion: 1e9, bn: 1e9, t: 1e12, trillion: 1e12 };

/**
 * A number as people type it: "1,000", "1 000", "2.5k", "3 million", "4e6".
 * A comma before exactly three digits groups them; otherwise it is a decimal point.
 * NaN for anything else.
 */
export function readNumber(text: string): number {
	let t = text.trim().toLowerCase().replace(/[\s_']/g, '');
	const m = /^([0-9.,]+(?:e[+-]?\d+)?)([a-z]*)$/.exec(t);
	if (!m) return NaN;
	let digits = m[1]!;
	const scale = m[2] ? suffixes[m[2]] : 1;
	if (scale === undefined) return NaN;
	if (/^\d{1,3}(,\d{3})+(\.\d+)?$/.test(digits)) digits = digits.replaceAll(',', '');
	else if (/^\d+,\d+$/.test(digits)) digits = digits.replace(',', '.');
	t = digits;
	if (!/^(\d+\.?\d*|\.\d+)(e[+-]?\d+)?$/.test(t)) return NaN;
	return Number(t) * scale;
}

/** A number in words for an answer: 1,000 or 2.5 million. */
export function shown(n: number): string {
	if (!Number.isFinite(n)) return '';
	const abs = Math.abs(n);
	if (abs >= 1e12) return `${round(n / 1e12)} trillion`;
	if (abs >= 1e9) return `${round(n / 1e9)} billion`;
	if (abs >= 1e6) return `${round(n / 1e6)} million`;
	return n.toLocaleString('en-US', { maximumFractionDigits: 2 });
}
const round = (n: number) => Number(n.toPrecision(3)).toLocaleString('en-US');

/**
 * The items of an order mixed, the same way every time for the same check,
 * and never already in their order.
 */
export function mixed(id: string, count: number): number[] {
	let seed = 0;
	for (const ch of id) seed = (seed * 31 + ch.charCodeAt(0)) >>> 0;
	const next = () => {
		seed = (seed * 1664525 + 1013904223) >>> 0;
		return seed / 2 ** 32;
	};
	const list = Array.from({ length: count }, (_, i) => i);
	for (let i = count - 1; i > 0; i--) {
		const j = Math.floor(next() * (i + 1));
		[list[i], list[j]] = [list[j]!, list[i]!];
	}
	if (count > 1 && list.every((n, i) => n === i)) [list[0], list[1]] = [list[1]!, list[0]!];
	return list;
}

/** Moves the item at `from` one place up (-1) or down (+1). */
export function moved(order: number[], from: number, by: -1 | 1): number[] {
	const to = from + by;
	if (to < 0 || to >= order.length) return order;
	const out = [...order];
	[out[from], out[to]] = [out[to]!, out[from]!];
	return out;
}
