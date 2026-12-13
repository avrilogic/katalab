export type Word = { text: string; kind: '' | 'keyword' | 'type' | 'string' | 'comment' };

const parts =
	/(?<comment>\/\/.*)|(?<string>"[^"]*"|\b\d+\b)|(?<keyword>\b(?:fn|let|if|else|while|for|return|main|volatile|_Atomic)\b)|(?<type>\b(?:int|unsigned|void|long|char|str|String)\b|'a\b)/g;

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
