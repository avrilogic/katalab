import type { TutorEdit } from '#lib/gen/katalab/v1/tutor_pb.js';

type Edit = Pick<TutorEdit, 'firstLine' | 'old' | 'new' | 'before' | 'after'>;

/**
 * The code with the change, or undefined if the code is another one by now at
 * one of its places. The lines around a place count as well: new lines have
 * nothing else to recognise it by.
 */
export function applyChange(source: string, edits: Edit[]): string | undefined {
	const eol = source.includes('\r\n') ? '\r\n' : '\n';
	const lines = source.split(/\r?\n/);
	const out: string[] = [];
	let at = 1;
	for (const e of edits) {
		const end = e.firstLine + e.old.length; // the line behind it
		if (e.firstLine < at || end > lines.length + 1) return;
		const same = (line: number, text: string) => (lines[line - 1] ?? '') === text.replace(/\r$/, '');
		if (!same(e.firstLine - 1, e.before) || !same(end, e.after) || !e.old.every((l, i) => same(e.firstLine + i, l))) return;
		out.push(...lines.slice(at - 1, e.firstLine - 1), ...e.new);
		at = end;
	}
	return [...out, ...lines.slice(at - 1)].join(eol);
}

export interface Row {
	kind: 'same' | 'old' | 'new';
	/** Its number in the code before the change; new lines have none. */
	line?: number;
	text: string;
}

/** An edit as a comparison, with the lines around it. */
export function rowsOf(e: Edit): Row[] {
	const rows: Row[] = [];
	if (e.before.trim()) rows.push({ kind: 'same', line: e.firstLine - 1, text: e.before });
	e.old.forEach((text, i) => rows.push({ kind: 'old', line: e.firstLine + i, text }));
	e.new.forEach((text) => rows.push({ kind: 'new', text }));
	if (e.after.trim()) rows.push({ kind: 'same', line: e.firstLine + e.old.length, text: e.after });
	return rows;
}
