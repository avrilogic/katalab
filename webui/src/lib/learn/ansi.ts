/** A piece of terminal output with one look. */
export interface Span {
	text: string;
	/** Classes of app.css: "b" for bold, "c1" to "c6" and "c8" for colours. */
	look: string;
}

// Every escape sequence; only those that end in "m" set colours.
// eslint-disable-next-line no-control-regex
const escape = /\x1b(?:\[([0-9;?]*)([A-Za-z])|\][^\x07\x1b]*(?:\x07|\x1b\\)|.)/g;
// eslint-disable-next-line no-control-regex
const control = /[\x00-\x08\x0b-\x1f\x7f]/g;

/** Splits output into spans. What a program wrote stays text: no markup. */
export function spans(output: string): Span[] {
	const list: Span[] = [];
	let bold = false;
	let colour = 0;
	const push = (raw: string) => {
		const text = raw.replaceAll('\r\n', '\n').replace(control, '');
		if (!text) return;
		const look = [bold && 'b', colour && `c${colour}`].filter(Boolean).join(' ');
		const last = list.at(-1);
		if (last?.look === look) last.text += text;
		else list.push({ text, look });
	};
	let at = 0;
	for (const m of output.matchAll(escape)) {
		push(output.slice(at, m.index));
		at = m.index + m[0].length;
		if (m[2] !== 'm') continue;
		const codes = (m[1] || '0').split(';').map(Number);
		for (let i = 0; i < codes.length; i++) {
			const c = codes[i]!;
			if (c === 0) [bold, colour] = [false, 0];
			else if (c === 1) bold = true;
			else if (c === 22) bold = false;
			else if (c === 39) colour = 0;
			else if (c >= 30 && c <= 37) colour = c - 30;
			else if (c >= 90 && c <= 97) colour = c === 90 ? 8 : c - 90;
			// 256 colours: the first sixteen are the same ones again.
			else if (c === 38 && codes[i + 1] === 5) {
				const n = codes[i + 2] ?? 0;
				colour = n < 16 ? (n === 8 ? 8 : n % 8) : 0;
				i += 2;
			}
		}
		if (colour === 7) colour = 0; // white is the normal colour here
	}
	push(output.slice(at));
	return list;
}

export function plain(output: string): string {
	return spans(output)
		.map((s) => s.text)
		.join('');
}
