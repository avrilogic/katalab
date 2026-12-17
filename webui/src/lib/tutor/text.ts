// What a model wrote, cut into pieces that Svelte writes as text. Nothing of
// it ever becomes markup: what is not in this list stays the text it was.
import { Marked, type Token, type Tokens } from 'marked';

export type Inline =
	| { kind: 'text'; text: string }
	| { kind: 'code'; text: string }
	| { kind: 'strong'; parts: Inline[] }
	| { kind: 'em'; parts: Inline[] }
	| { kind: 'link'; href: string; parts: Inline[] }
	/** A place in the learner's code. */
	| { kind: 'lines'; first: number; last: number; named: boolean };

export type Block =
	| { kind: 'paragraph'; parts: Inline[] }
	| { kind: 'code'; text: string }
	/** A change or a picture that is still being written. */
	| { kind: 'coming'; what: 'change' | 'picture' | 'review' | 'diagram' }
	| { kind: 'list'; ordered: boolean; start: number; items: Block[][] };

const marked = new Marked();

/** Where links may lead: KataLab itself and the documentation of the languages. */
const hosts = new Set(['doc.rust-lang.org', 'en.cppreference.com']);

export function safeLink(href: string): string | undefined {
	if (/^\/(explained|concepts)(\/[a-z0-9-]+)?(\?[a-z0-9=&-]+)?$/.test(href)) return href;
	// Exercises, for the tutor on For You. A new course is one more name here.
	if (/^\/(rustlings|clings)\/[a-z0-9_]+(\/[a-z0-9_]+)?$/.test(href)) return href;
	try {
		const url = new URL(href);
		if (url.protocol === 'https:' && hosts.has(url.host) && !url.username && !url.password) return url.href;
	} catch {
		// no address
	}
	return undefined;
}

const place = /\[\[(\d{1,5})(?:\s*[-–]\s*(\d{1,5}))?\]\]/g;

/** The word for line stands in front of it already. */
const word = /\b(lines?|zeilen?|lignes?|l[ií]neas?|righe|riga|linhas?)\s*$/i;
/** Between the numbers of "lines 3, 5 and 7". */
const more = /^\s*(,|and|or|to|und|oder|bis|et|ou|y|o|e|[-–&])?\s*(and|und|or|oder)?\s*$/i;

function withPlaces(text: string): Inline[] {
	const parts: Inline[] = [];
	let at = 0;
	let named = false;
	for (const m of text.matchAll(place)) {
		if (m.index > at) parts.push({ kind: 'text', text: text.slice(at, m.index) });
		const first = Number(m[1]);
		const before = text.slice(at, m.index);
		named = word.test(before) || (named && more.test(before));
		parts.push({ kind: 'lines', first, last: Math.max(first, Number(m[2] ?? first)), named });
		at = m.index + m[0].length;
	}
	if (at < text.length) parts.push({ kind: 'text', text: text.slice(at) });
	return parts;
}

function inline(tokens: Token[] | undefined): Inline[] {
	const parts = (tokens ?? []).flatMap((t): Inline[] => {
		switch (t.type) {
			case 'codespan':
				return [{ kind: 'code', text: t.text }];
			case 'strong':
			case 'em':
				return [{ kind: t.type, parts: inline(t.tokens) }];
			case 'link': {
				const href = safeLink(t.href);
				return href ? [{ kind: 'link', href, parts: inline(t.tokens) }] : [{ kind: 'text', text: t.raw }];
			}
			case 'br':
				return [{ kind: 'text', text: '\n' }];
			case 'escape':
				return [{ kind: 'text', text: t.text }];
			case 'text':
				return t.tokens ? inline(t.tokens) : [{ kind: 'text', text: t.raw }];
			default:
				return [{ kind: 'text', text: t.raw }];
		}
	});
	// marked cuts text at brackets, so a place may lie in several pieces.
	const joined: Inline[] = [];
	for (const p of parts) {
		const last = joined.at(-1);
		if (p.kind === 'text' && last?.kind === 'text') last.text += p.text;
		else joined.push(p);
	}
	return joined.flatMap((p) => (p.kind === 'text' ? withPlaces(p.text) : [p]));
}

function blocks(tokens: Token[]): Block[] {
	return tokens.flatMap((t): Block[] => {
		switch (t.type) {
			case 'space':
			case 'hr':
			case 'checkbox':
				return [];
			case 'code': {
				// The server takes these blocks out of an answer that is complete.
				const what = /^(change|insert|picture|review|diagram)\b/.exec(t.lang ?? '')?.[1];
				if (what) return [{ kind: 'coming', what: what === 'insert' ? 'change' : (what as 'change' | 'picture' | 'review' | 'diagram') }];
				return [{ kind: 'code', text: t.text }];
			}
			case 'list':
				return [{ kind: 'list', ordered: t.ordered, start: Number(t.start) || 1, items: (t as Tokens.List).items.map((i) => blocks(i.tokens)) }];
			case 'blockquote':
				return blocks(t.tokens ?? []);
			case 'heading':
				return [{ kind: 'paragraph', parts: [{ kind: 'strong', parts: inline(t.tokens) }] }];
			case 'paragraph':
			case 'text':
				return [{ kind: 'paragraph', parts: t.tokens ? inline(t.tokens) : withPlaces(t.raw) }];
			default:
				return t.raw.trim() ? [{ kind: 'paragraph', parts: [{ kind: 'text', text: t.raw.trim() }] }] : [];
		}
	});
}

/** The pieces of an answer. While it is being written its end may be half a place, which is left out. */
export function piecesOf(answer: string, writing = false): Block[] {
	const list = blocks(marked.lexer(writing ? answer.replace(/\[\[?[\d\s–-]*\]?$/, '') : answer));
	return list.filter((b, i) => b.kind !== 'coming' || (writing && i === list.length - 1));
}

export interface Lines {
	first: number;
	last: number;
}

/** The places an answer points at, each once, as far as the code has them. */
export function linesOf(list: Block[], count: number): Lines[] {
	const found: Lines[] = [];
	const look = (parts: Inline[]) => {
		for (const p of parts) {
			if (p.kind === 'lines') {
				if (p.first >= 1 && p.last <= count && !found.some((f) => f.first === p.first && f.last === p.last)) {
					found.push({ first: p.first, last: p.last });
				}
			} else if ('parts' in p) look(p.parts);
		}
	};
	const walk = (b: Block) => {
		if (b.kind === 'paragraph') look(b.parts);
		else if (b.kind === 'list') b.items.flat().forEach(walk);
	};
	list.forEach(walk);
	return found;
}
