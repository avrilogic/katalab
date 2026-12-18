// The formulas of our own texts, rendered by KaTeX before the app is built
// (docu/formulas.md). Only what is in the list counts as a formula: a dollar
// in any other text stays a dollar.
import list from './formulas.json' with { type: 'json' };

const known = list as Record<string, string>;

/** The HTML of a formula, or nothing if nobody has rendered it. */
export const rendered = (tex: string, display = false): string | undefined => known[display ? `$$${tex}$$` : `$${tex}$`];

/** A text in pieces of text and of formulas. */
export function pieces(text: string): { text: string; tex?: string }[] {
	const out: { text: string; tex?: string }[] = [];
	let at = 0;
	for (const m of text.matchAll(/\$([^$\n]+)\$/g)) {
		if (!rendered(m[1]!)) continue;
		if (m.index > at) out.push({ text: text.slice(at, m.index) });
		out.push({ text: m[0], tex: m[1] });
		at = m.index + m[0].length;
	}
	if (at < text.length) out.push({ text: text.slice(at) });
	return out;
}
