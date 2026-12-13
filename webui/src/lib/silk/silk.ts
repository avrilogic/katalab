// The ribbon: many strokes between two curves. Each stroke has its own shade,
// and together they look like cloth.

/** A curve of two smoothly joined parts: start, then control, control, end, control, end. */
export type Curve = readonly number[];

/** The size the curves are drawn for; the width is stretched to the window. */
export const size = { width: 1280, height: 320 };

/** The edges of the ribbon that carries the lessons. They meet outside the window. */
export const lessons: [Curve, Curve] = [
	[-40, 232, 240, 24, 470, 306, 700, 172, 1060, 14, 1400, 120],
	[-40, 306, 300, 232, 400, 180, 700, 270, 1000, 232, 1400, 60]
];

/** The edges of a second, pale one behind it. */
export const veil: [Curve, Curve] = [
	[-40, 110, 260, 40, 520, 290, 760, 190, 1120, 270, 1400, 190],
	[-40, 190, 340, 290, 420, 130, 760, 110, 1060, 50, 1400, 280]
];

/** The edges of the one behind other pages. */
export const behind: [Curve, Curve] = [
	[-40, 270, 260, 60, 520, 420, 760, 220, 1120, -40, 1330, 110],
	[-40, 350, 340, 330, 420, 180, 760, 160, 1060, 220, 1330, -90]
];

export interface Thread {
	path: string;
	/** 0 at the edge of the cloth, 1 in its middle. */
	shade: number;
}

const between = (a: Curve, b: Curve, t: number) => a.map((v, i) => v + (b[i]! - v) * t);
const stretch = (c: Curve, x: number) => c.map((v, i) => (i % 2 ? v : v * x));
const round = (c: Curve) => c.map((v) => Math.round(v * 10) / 10);

/** The threads from the edges to the middle, so that the middle lies on top. */
export function threads([a, b]: [Curve, Curve], x = 1, count = 72): Thread[] {
	return Array.from({ length: count }, (_, i) => {
		const t = i / (count - 1);
		const c = round(stretch(between(a, b, t), x));
		return {
			path: `M${c[0]} ${c[1]}C${c.slice(2, 8).join(' ')}S${c.slice(8, 12).join(' ')}`,
			// Fine pleats towards the edges, none under the lessons.
			shade: Math.min(1, Math.max(0, Math.sin(t * Math.PI) ** 1.5 + 0.11 * Math.cos(t * Math.PI) ** 2 * Math.sin(t * Math.PI * 22)))
		};
	}).sort((p, q) => p.shade - q.shade);
}

/** The point at `t` (0 to 1) on the middle of the ribbon. */
export function middle([a, b]: [Curve, Curve], x: number, t: number): { x: number; y: number } {
	const c = stretch(between(a, b, 0.5), x) as number[];
	const points = [
		[c[0]!, c[1]!],
		[c[2]!, c[3]!],
		[c[4]!, c[5]!],
		[c[6]!, c[7]!],
		// The control point mirrored, as S does it.
		[2 * c[6]! - c[4]!, 2 * c[7]! - c[5]!],
		[c[8]!, c[9]!],
		[c[10]!, c[11]!]
	];
	const part = t < 0.5 ? points.slice(0, 4) : points.slice(3);
	const u = t < 0.5 ? t * 2 : t * 2 - 1;
	const v = 1 - u;
	const on = (k: 0 | 1) =>
		v ** 3 * part[0]![k]! + 3 * v * v * u * part[1]![k]! + 3 * v * u * u * part[2]![k]! + u ** 3 * part[3]![k]!;
	return { x: on(0), y: on(1) };
}

/** `count` points at equal distances across `width`, with `margin` left and right. */
export function points(edges: [Curve, Curve], width: number, count: number, margin: number) {
	const x = width / size.width;
	return Array.from({ length: count }, (_, i) => {
		const wanted = count > 1 ? margin + (i * (width - 2 * margin)) / (count - 1) : width / 2;
		// The curve only goes to the right, so halving finds the place.
		let [low, high] = [0, 1];
		for (let n = 0; n < 24; n++) {
			const t = (low + high) / 2;
			if (middle(edges, x, t).x < wanted) low = t;
			else high = t;
		}
		return { x: wanted, y: middle(edges, x, low).y };
	});
}
