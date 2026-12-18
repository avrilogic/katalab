/**
 * Turns a compiler's assembly listing into what "Show the assembly" shows
 * (spec 011, story 3): the instructions of the learner's functions, each with
 * the line of the source it came from, without the directives and labels
 * nobody needs. The listing is text of the compiler about the learner's code
 * and is only ever shown as text.
 */

export interface Line {
	/** The text as shown: an instruction, indented, or a label. */
	text: string;
	/** The line of the source it came from; 0 if none. */
	source: number;
	label: boolean;
}

export interface Listing {
	lines: Line[];
	/** For each line of the source, the indexes of its lines in `lines`. */
	bySource: Map<number, number[]>;
}

const fileLine = /^\s*\.file\s+(\d+)\s+(?:"[^"]*"\s+)?"([^"]*)"/;
const locLine = /^\s*\.loc\s+(\d+)\s+(\d+)/;
const labelLine = /^([A-Za-z_.$][\w.$@]*):/;

/** Is this file the learner's? The runner compiles exercise.c or exercise.rs. */
const isSource = (name: string) => /(^|\/)exercise\.(c|rs)$/.test(name);

/** Legacy Rust names (_ZN…E) in a readable form, without their hash. */
export function demangle(name: string): string {
	if (!name.startsWith('_ZN') || !name.endsWith('E')) return name;
	const parts: string[] = [];
	let i = 3;
	while (i < name.length - 1) {
		let n = 0;
		while (i < name.length && name[i]! >= '0' && name[i]! <= '9') n = n * 10 + Number(name[i++]);
		if (n === 0) return name;
		const part = name.slice(i, i + n);
		// A part that starts with $ is written with a _ before it.
		parts.push(part.startsWith('_$') ? part.slice(1) : part);
		i += n;
	}
	if (parts.length > 1 && /^h[0-9a-f]{16}$/.test(parts.at(-1)!)) parts.pop();
	return parts
		.join('::')
		.replaceAll('$LT$', '<')
		.replaceAll('$GT$', '>')
		.replaceAll('$u20$', ' ')
		.replaceAll('$RF$', '&')
		.replaceAll('$C$', ',')
		.replaceAll('..', '::');
}

/** Parses a listing; see the comment of the module. */
export function parse(text: string): Listing {
	const raw = text.split('\n');
	const mine = new Set<string>();
	for (const l of raw) {
		const m = fileLine.exec(l);
		if (m && isSource(m[2]!)) mine.add(m[1]!);
	}
	// Labels that some instruction names, such as the targets of jumps.
	const used = new Set<string>();
	for (const l of raw) {
		if (!/^\s+[a-z]/.test(l) || /^\s*\./.test(l)) continue;
		for (const w of l.matchAll(/\.L[\w$.]+/g)) used.add(w[0]);
	}

	interface Fn {
		lines: Line[];
		mine: boolean;
	}
	const fns: Fn[] = [];
	let fn: Fn | undefined;
	let source = 0;
	for (const l of raw) {
		const loc = locLine.exec(l);
		if (loc) {
			source = mine.has(loc[1]!) ? Number(loc[2]) : 0;
			continue;
		}
		const label = labelLine.exec(l);
		if (label) {
			const name = label[1]!;
			if (!name.startsWith('.')) {
				fn = { lines: [{ text: demangle(name) + ':', source: 0, label: true }], mine: false };
				fns.push(fn);
				source = 0;
			} else if (used.has(name) && fn) {
				fn.lines.push({ text: name + ':', source: 0, label: true });
			}
			continue;
		}
		const t = l.trim();
		if (!t || t.startsWith('.') || t.startsWith('#') || t.startsWith(';') || !fn) continue;
		const instruction = t.replace(/\s+#.*$/, '').replace(/\s+/, ' ');
		// Calls show the name of what they call in a readable form.
		const shown = instruction.replace(/_ZN[\w$.]+E/g, (n) => demangle(n));
		fn.lines.push({ text: '    ' + shown, source, label: false });
		if (source) fn.mine = true;
	}
	const lines = fns.filter((f) => f.mine).flatMap((f) => f.lines);
	const bySource = new Map<number, number[]>();
	lines.forEach((l, i) => {
		if (l.source) bySource.set(l.source, [...(bySource.get(l.source) ?? []), i]);
	});
	return { lines, bySource };
}
