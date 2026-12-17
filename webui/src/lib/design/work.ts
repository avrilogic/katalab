/**
 * A design as the work of a task keeps it (spec 010): the texts of the
 * steps and a diagram of boxes of fixed kinds and arrows, as JSON. Nothing of
 * it is ever markup; the page draws it with its own components.
 */

export const kinds = [
	{ id: 'client', name: 'Client' },
	{ id: 'dns', name: 'DNS' },
	{ id: 'cdn', name: 'CDN' },
	{ id: 'load_balancer', name: 'Load balancer' },
	{ id: 'service', name: 'Service' },
	{ id: 'cache', name: 'Cache' },
	{ id: 'database', name: 'Database' },
	{ id: 'queue', name: 'Queue' },
	{ id: 'object_storage', name: 'Object storage' },
	{ id: 'worker', name: 'Worker' },
	{ id: 'search_index', name: 'Search index' },
	{ id: 'external', name: 'External service' }
] as const;
export type Kind = (typeof kinds)[number]['id'];

export const databases = [
	{ id: '', name: 'not said' },
	{ id: 'relational', name: 'relational' },
	{ id: 'key_value', name: 'key-value' },
	{ id: 'document', name: 'document' },
	{ id: 'wide_column', name: 'wide column' },
	{ id: 'graph', name: 'graph' },
	{ id: 'time_series', name: 'time series' }
] as const;

export interface Box {
	id: string;
	kind: Kind;
	label: string;
	/** For a database: its kind; may be empty. */
	db?: string;
	x: number;
	y: number;
	/** Requests a second and milliseconds; 0 or absent if not given. */
	capacity?: number;
	latency?: number;
}
export interface Arrow {
	from: string;
	to: string;
	label?: string;
}
export interface Diagram {
	boxes: Box[];
	arrows: Arrow[];
}
export interface Design {
	steps: Record<string, string>;
	diagram: Diagram;
}

/** The canvas and the size of a box, in the units of the SVG. */
export const canvas = { width: 1000, height: 600 };
export const box = { width: 160, height: 60 };

export const emptyDesign: Design = { steps: {}, diagram: { boxes: [], arrows: [] } };

const kindIds = new Set<string>(kinds.map((k) => k.id));
const clamp = (n: unknown, low: number, high: number) => (typeof n === 'number' && Number.isFinite(n) ? Math.min(high, Math.max(low, n)) : low);
const text = (s: unknown, most: number) => (typeof s === 'string' ? s.slice(0, most) : '');

/** Reads a design from a work's text; what does not fit is left out. */
export function readDesign(source: string): Design {
	let raw: { steps?: unknown; diagram?: { boxes?: unknown; arrows?: unknown } };
	try {
		raw = JSON.parse(source);
	} catch {
		return structuredClone(emptyDesign);
	}
	const steps: Record<string, string> = {};
	if (raw?.steps && typeof raw.steps === 'object') {
		for (const [k, v] of Object.entries(raw.steps)) if (typeof v === 'string') steps[k] = v;
	}
	const boxes: Box[] = [];
	const seen = new Set<string>();
	for (const b of Array.isArray(raw?.diagram?.boxes) ? raw.diagram.boxes : []) {
		const id = text(b?.id, 20);
		if (!id || seen.has(id) || !kindIds.has(b?.kind)) continue;
		seen.add(id);
		const out: Box = {
			id,
			kind: b.kind,
			label: text(b.label, 40),
			x: clamp(b.x, 0, canvas.width - box.width),
			y: clamp(b.y, 0, canvas.height - box.height)
		};
		if (b.kind === 'database' && databases.some((d) => d.id && d.id === b.db)) out.db = b.db;
		if (clamp(b.capacity, 0, 1e9) > 0) out.capacity = clamp(b.capacity, 0, 1e9);
		if (clamp(b.latency, 0, 1e6) > 0) out.latency = clamp(b.latency, 0, 1e6);
		boxes.push(out);
	}
	const arrows: Arrow[] = [];
	for (const a of Array.isArray(raw?.diagram?.arrows) ? raw.diagram.arrows : []) {
		if (!seen.has(a?.from) || !seen.has(a?.to) || a.from === a.to) continue;
		if (arrows.some((x) => x.from === a.from && x.to === a.to)) continue;
		arrows.push({ from: a.from, to: a.to, ...(text(a.label, 40) ? { label: text(a.label, 40) } : {}) });
	}
	return { steps, diagram: { boxes, arrows } };
}

/** The work's text of a design. */
export function writeDesign(d: Design): string {
	const steps = Object.fromEntries(Object.entries(d.steps).filter(([, v]) => v !== ''));
	return JSON.stringify({ v: 1, steps, diagram: d.diagram });
}

/** A new box of a kind, at the first free place on a grid. */
export function addBox(d: Diagram, kind: Kind): Diagram {
	let n = d.boxes.length + 1;
	while (d.boxes.some((b) => b.id === `b${n}`)) n++;
	const free = (x: number, y: number) => !d.boxes.some((b) => Math.abs(b.x - x) < box.width && Math.abs(b.y - y) < box.height);
	let x = 20,
		y = 20;
	search: for (y = 20; y <= canvas.height - box.height; y += 100) {
		for (x = 20; x <= canvas.width - box.width; x += 190) if (free(x, y)) break search;
	}
	if (y > canvas.height - box.height) [x, y] = [20, 20];
	const name = kinds.find((k) => k.id === kind)!.name;
	return { ...d, boxes: [...d.boxes, { id: `b${n}`, kind, label: name, x, y }] };
}

export function moveBox(d: Diagram, id: string, x: number, y: number): Diagram {
	return {
		...d,
		boxes: d.boxes.map((b) =>
			b.id === id ? { ...b, x: Math.round(clamp(x, 0, canvas.width - box.width)), y: Math.round(clamp(y, 0, canvas.height - box.height)) } : b
		)
	};
}

export function changeBox(d: Diagram, id: string, change: Partial<Omit<Box, 'id'>>): Diagram {
	return {
		...d,
		boxes: d.boxes.map((b) => {
			if (b.id !== id) return b;
			const out = { ...b, ...change };
			if (out.kind !== 'database' || !out.db) delete out.db;
			if (!out.capacity) delete out.capacity;
			if (!out.latency) delete out.latency;
			return out;
		})
	};
}

export function removeBox(d: Diagram, id: string): Diagram {
	return { boxes: d.boxes.filter((b) => b.id !== id), arrows: d.arrows.filter((a) => a.from !== id && a.to !== id) };
}

/** Adds an arrow; one from a box to itself or one that is there already is not. */
export function connect(d: Diagram, from: string, to: string, label = ''): Diagram {
	if (from === to || d.arrows.some((a) => a.from === from && a.to === to)) return d;
	return { ...d, arrows: [...d.arrows, { from, to, ...(label ? { label } : {}) }] };
}

export function relabel(d: Diagram, at: number, label: string): Diagram {
	return { ...d, arrows: d.arrows.map((a, i) => (i === at ? { from: a.from, to: a.to, ...(label ? { label } : {}) } : a)) };
}

export function disconnect(d: Diagram, at: number): Diagram {
	return { ...d, arrows: d.arrows.filter((_, i) => i !== at) };
}

export const kindName = (k: string) => kinds.find((x) => x.id === k)?.name ?? k;
const nameOf = (d: Diagram, id: string) => {
	const b = d.boxes.find((x) => x.id === id);
	return b?.label || kindName(b?.kind ?? '') || id;
};

/** The diagram in words, for screen readers and for comparing. */
export function describe(d: Diagram): string[] {
	if (!d.boxes.length) return ['The diagram is empty.'];
	const lines = d.boxes.map((b) => {
		const kind = kindName(b.kind) + (b.db ? `, ${databases.find((x) => x.id === b.db)?.name}` : '');
		const numbers = [b.capacity ? `${b.capacity} requests a second` : '', b.latency ? `${b.latency} ms` : ''].filter(Boolean);
		return `Box "${b.label || kindName(b.kind)}" (${kind})${numbers.length ? ', ' + numbers.join(', ') : ''}.`;
	});
	for (const a of d.arrows) lines.push(`Arrow from "${nameOf(d, a.from)}" to "${nameOf(d, a.to)}"${a.label ? `: ${a.label}` : ''}.`);
	return lines;
}

export interface Difference {
	added: Box[];
	removed: Box[];
	/** Boxes with the same id and another label or kind. */
	changed: { before: Box; after: Box }[];
	addedArrows: Arrow[];
	removedArrows: Arrow[];
}

/** What a suggested diagram adds, removes and changes. */
export function differ(before: Diagram, after: Diagram): Difference {
	const same = (a: Arrow) => (b: Arrow) => a.from === b.from && a.to === b.to;
	return {
		added: after.boxes.filter((b) => !before.boxes.some((x) => x.id === b.id)),
		removed: before.boxes.filter((b) => !after.boxes.some((x) => x.id === b.id)),
		changed: after.boxes.flatMap((b) => {
			const was = before.boxes.find((x) => x.id === b.id);
			return was && (was.label !== b.label || was.kind !== b.kind || (was.db ?? '') !== (b.db ?? '')) ? [{ before: was, after: b }] : [];
		}),
		addedArrows: after.arrows.filter((a) => !before.arrows.some(same(a))),
		removedArrows: before.arrows.filter((a) => !after.arrows.some(same(a)))
	};
}

export const noDifference = (d: Difference) =>
	!d.added.length && !d.removed.length && !d.changed.length && !d.addedArrows.length && !d.removedArrows.length;

/** Where an arrow between two boxes begins and ends, and its soft curve. */
export function curve(from: Box, to: Box): { path: string; mid: { x: number; y: number } } {
	const c = (b: Box) => ({ x: b.x + box.width / 2, y: b.y + box.height / 2 });
	const a = c(from),
		b = c(to);
	const dx = b.x - a.x,
		dy = b.y - a.y;
	// Leave and enter through the sides that face each other.
	const sideways = Math.abs(dx) / box.width >= Math.abs(dy) / box.height;
	const edge = (p: { x: number; y: number }, sign: number) =>
		sideways ? { x: p.x + (sign * box.width) / 2, y: p.y } : { x: p.x, y: p.y + (sign * box.height) / 2 };
	const s = edge(a, sideways ? Math.sign(dx) || 1 : Math.sign(dy) || 1);
	const e = edge(b, sideways ? -(Math.sign(dx) || 1) : -(Math.sign(dy) || 1));
	const pull = sideways ? Math.max(30, Math.abs(e.x - s.x) / 2) : Math.max(30, Math.abs(e.y - s.y) / 2);
	const [c1, c2] = sideways
		? [
				{ x: s.x + Math.sign(dx || 1) * pull, y: s.y },
				{ x: e.x - Math.sign(dx || 1) * pull, y: e.y }
			]
		: [
				{ x: s.x, y: s.y + Math.sign(dy || 1) * pull },
				{ x: e.x, y: e.y - Math.sign(dy || 1) * pull }
			];
	const f = (n: number) => n.toFixed(1);
	return {
		path: `M${f(s.x)} ${f(s.y)} C${f(c1.x)} ${f(c1.y)} ${f(c2.x)} ${f(c2.y)} ${f(e.x)} ${f(e.y)}`,
		mid: { x: (s.x + 3 * c1.x + 3 * c2.x + e.x) / 8, y: (s.y + 3 * c1.y + 3 * c2.y + e.y) / 8 }
	};
}

/** Whether a design has anything in it: a box, or a step with text. */
export const isEmpty = (d: Design) => !d.diagram.boxes.length && !Object.values(d.steps).some((s) => s.trim());
