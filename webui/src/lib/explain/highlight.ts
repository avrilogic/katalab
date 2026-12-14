export type Word = { text: string; kind: '' | 'keyword' | 'type' | 'string' | 'comment' };

const parts =
	/(?<comment>\/\/.*|\/\*.*\*\/)|(?<string>"[^"]*"|\b0x[0-9a-fA-F]+\b|\b\d+\b)|(?<keyword>\b(?:fn|let|if|else|while|for|in|return|pub|extern|unsafe|main|struct|mut|sizeof|volatile|_Atomic)\b)|(?<type>\b(?:int|uint8_t|uint16_t|uint32_t|int16_t|float|double|unsigned|void|long|char|str|String|Vec|i32|int32_t|f64)\b|'a\b)/g;

/** Colours for the few lines of an example; the editor has its own. */
export function words(line: string): Word[] {
	const out: Word[] = [];
	let at = 0;
	for (const m of line.matchAll(parts)) {
		if (m.index > at) out.push({ text: line.slice(at, m.index), kind: '' });
		const kind = Object.entries(m.groups!).find(([, v]) => v)![0] as Word['kind'];
		out.push({ text: m[0], kind });
		at = m.index + m[0].length;
	}
	if (at < line.length) out.push({ text: line.slice(at), kind: '' });
	return out;
}
