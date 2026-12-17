import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';
import Answer from './Answer.svelte';
import { linesOf, piecesOf, safeLink } from './text.js';

const html = (text: string) =>
	render(Answer, { props: { pieces: piecesOf(text) } })
		.body.replace(/<!--.*?-->/g, '')
		.replace(/ class="[^"]*"/g, '');

describe('an answer', () => {
	it('has paragraphs, lists, code and emphasis', () => {
		const body = html('One **two** `a < b`\n\n- first\n- second\n\n```rust\nlet x = 1;\n```\n\n# Title');
		expect(body).toContain('<strong>two</strong>');
		expect(body).toContain('a &lt; b');
		expect(body.match(/<li>/g)).toHaveLength(2);
		expect(body).toContain('let x = 1;');
		expect(body).not.toContain('<h1');
	});

	it('points at lines, also next to other brackets', () => {
		const pieces = piecesOf('In [[3]] and **[[5-7]]**, then [[3]] again, `[[9]]` and [[99]].\n\n- and [[4]]');
		expect(linesOf(pieces, 10)).toEqual([
			{ first: 3, last: 3 },
			{ first: 5, last: 7 },
			{ first: 4, last: 4 }
		]);
	});

	it('does not say "line" twice, in any language', () => {
		const said = (text: string) => html(text).replace(/<[^>]+>/g, '');
		expect(said('Look at [[3]].')).toBe('Look at line 3.');
		expect(said('In line [[3]] and in lines [[5-7]].')).toBe('In line 3 and in lines 5–7.');
		expect(said('Ändere Zeile [[3]], nicht [[5]].')).toBe('Ändere Zeile 3, nicht line 5.');
		expect(said('Lines [[3]], [[5]] and [[7]], see [[9]].')).toBe('Lines 3, 5 and 7, see line 9.');
	});

	it('keeps half a place back while it is written', () => {
		for (const end of ['[', '[[', '[[1', '[[12-', '[[12-14]']) {
			expect(html2('See ' + end)).not.toContain('[');
		}
		function html2(text: string) {
			return render(Answer, { props: { pieces: piecesOf(text, true) } }).body.replace(/<!--.*?-->/g, '');
		}
	});
});

it('shows that a change or a picture is coming, not its data', () => {
	const said = (text: string, writing: boolean) =>
		render(Answer, { props: { pieces: piecesOf(text, writing) } })
			.body.replace(/<[^>]+>/g, '')
			.trim();
	expect(said('Lend it.\n\n```change 3\n    let b', true)).toBe('Lend it.Writing the change…');
	expect(said('So:\n\n```picture\n{"kind":', true)).toBe('So:Drawing a picture…');
	expect(said('Lend it.\n\n```change 3\n    let b', false)).toBe('Lend it.');
});

describe('a hostile answer', () => {
	const hostile = [
		'<script>alert(1)</script>',
		'text <img src=x onerror=alert(1)> text',
		'<iframe src="https://evil.example"></iframe>',
		'<svg onload=alert(1)>',
		'<style>*{display:none}</style>',
		'[click](javascript:alert(1))',
		'[click](data:text/html,<script>alert(1)</script>)',
		'[click](//evil.example)',
		'[click](/explained/../account)',
		'![picture](https://evil.example/?code=secret)',
		'[a]: https://evil.example\n\n[a]',
		'https://evil.example/?q=1',
		'<https://evil.example>',
		'`</code><script>alert(1)</script>`',
		'```"><script>alert(1)</script>\n</pre><script>alert(1)</script>\n```',
		'| a | b |\n|---|---|\n| <img src=x> | [x](javascript:1) |',
		'- <script>alert(1)</script>\n  - <b onclick=alert(1)>x</b>',
		'**<a href="https://evil.example">x</a>**',
		'&lt;script&gt;alert(1)&lt;/script&gt;',
		'{@html "<script>"} {constructor.constructor("alert(1)")()}',
		'<'.repeat(5000) + 'a'.repeat(5000)
	];
	it('is nothing but text', () => {
		for (const text of hostile) {
			const body = html(text);
			const tags = new Set([...body.matchAll(/<\/?([a-z0-9-]+)/gi)].map((m) => m[1]!.toLowerCase()));
			for (const tag of tags) expect(['p', 'ul', 'ol', 'li', 'pre', 'code', 'strong', 'em', 'div'], text).toContain(tag);
			expect(body, text).not.toMatch(/<[^>]*\s(href|src|on\w+|style)=/i);
		}
	});

	it('leads to known places only', () => {
		expect(safeLink('https://doc.rust-lang.org/book/ch04-01.html')).toBe('https://doc.rust-lang.org/book/ch04-01.html');
		expect(safeLink('/explained/ownership')).toBe('/explained/ownership');
		expect(safeLink('/explained/ownership?language=rust&program=moved')).toBe('/explained/ownership?language=rust&program=moved');
		for (const ok of ['/concepts/lifetimes', '/rustlings/move_semantics1', '/clings/11_pointers/deref']) expect(safeLink(ok)).toBe(ok);
		for (const bad of [
			'http://doc.rust-lang.org/',
			'https://doc.rust-lang.org.evil.example/',
			'https://doc.rust-lang.org@evil.example/',
			'https://user:pw@doc.rust-lang.org/',
			'https://doc.rust-lang.org:444/',
			'javascript:alert(1)',
			'/account',
			'/explained/a?b=<script>',
			'/explained/a#b',
			'/explained//evil.example',
			'/rustlings//evil.example',
			'/rustlings/a/b/c',
			'/admin/accounts',
			''
		]) {
			expect(safeLink(bad), bad).toBeUndefined();
		}
	});
});
