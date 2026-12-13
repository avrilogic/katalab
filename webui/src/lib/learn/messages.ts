/** A place in the source that a compiler or a program complained about. */
export interface Mark {
	line: number;
	column: number;
	severity: 'error' | 'warning';
	message: string;
}

/** Where output names a place: "exercise.rs:3:5" or "exercise.c:12". */
export const place = /exercise\.(?:rs|c):(\d+)(?::(\d+))?/;

const rustHead = /^(error|warning)(?:\[[^\]]+\])?: (.+)$/;
const gcc = /^exercise\.c:(\d+):(\d+): (fatal error|error|warning|runtime error): (.+)$/;

/** Finds the places in output without colours (plain()). */
export function marks(output: string): Mark[] {
	const found: Mark[] = [];
	const add = (line: string | undefined, column: string | undefined, severity: Mark['severity'], message: string) => {
		const mark = { line: Number(line), column: Number(column ?? 1), severity, message: message.trim() };
		if (!found.some((f) => f.line === mark.line && f.message === mark.message)) found.push(mark);
	};
	const lines = output.split('\n');
	let head: RegExpMatchArray | null = null;
	lines.forEach((text, i) => {
		const c = text.match(gcc);
		if (c) return add(c[1], c[2], c[3] === 'warning' ? 'warning' : 'error', c[4]!);
		head = text.match(rustHead) ?? head;
		const at = text.match(place);
		if (!at) return;
		if (/^\s*--> /.test(text) && head) {
			add(at[1], at[2], head[1] as Mark['severity'], head[2]!);
			head = null; // further places explain the same message
		} else if (/ panicked at /.test(text)) {
			add(at[1], at[2], 'error', lines[i + 1] || 'panicked');
		} else if (/^\s*Location: /.test(text)) {
			// clings.h: one or two lines before say what was expected.
			const why = lines.slice(Math.max(0, i - 2), i).filter((l) => /Assertion failed|Message:/.test(l));
			add(at[1], at[2], 'error', why.map((l) => l.replace(/^\W*(Assertion failed:|Message:)/, '').trim()).join(': ') || 'failed');
		}
	});
	return found;
}
