<script lang="ts">
	import 'katex/dist/katex.min.css';
	import { Marked } from 'marked';
	import { rendered } from '#lib/math/formulas.js';

	// Only for texts out of backend/exercises, which are part of the program,
	// and the operator's legal texts. Never for what a learner or a program
	// wrote.
	let { text }: { text: string } = $props();

	const escape = (s: string) => s.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('"', '&quot;');
	const marked = new Marked({
		// $a + b$ in a line, $$a + b$$ as a block of its own, if
		// scripts/formulas.mjs has rendered it.
		extensions: [
			{
				name: 'formulaBlock',
				level: 'block',
				start: (src: string) => src.indexOf('$$'),
				tokenizer(src: string) {
					const m = /^\$\$([^$]+)\$\$(?:\n+|$)/.exec(src);
					const html = m && rendered(m[1]!, true);
					return html ? { type: 'formulaBlock', raw: m[0], html } : undefined;
				},
				renderer: (token) => `<div class="overflow-x-auto overflow-y-hidden py-1">${token.html}</div>`
			},
			{
				name: 'formula',
				level: 'inline',
				start: (src: string) => src.indexOf('$'),
				tokenizer(src: string) {
					const m = /^\$([^$\n]+)\$/.exec(src);
					const html = m && rendered(m[1]!);
					return html ? { type: 'formula', raw: m[0], html } : undefined;
				},
				renderer: (token) => token.html
			}
		],
		renderer: {
			html: ({ text }) => escape(text),
			// The page has a first heading of its own.
			heading({ tokens, depth }) {
				const tag = `h${Math.min(depth + 1, 6)}`;
				const id = tokens.map((t) => t.raw).join('').toLowerCase().replace(/[^a-z0-9]+/g, '-');
				return `<${tag} id="${escape(id)}">${this.parser.parseInline(tokens)}</${tag}>`;
			},
			link({ href, tokens }) {
				if (/^(mailto:|#)/.test(href)) return `<a href="${escape(href)}">${this.parser.parseInline(tokens)}</a>`;
				const safe = /^https?:\/\//.test(href) ? href : '#';
				return `<a href="${escape(safe)}" target="_blank" rel="noreferrer">${this.parser.parseInline(tokens)}</a>`;
			}
		}
	});
	const html = $derived(marked.parse(text, { async: false }));
</script>

<div
	class="min-w-0 space-y-3 text-sm leading-relaxed [&_a]:underline [&_a]:underline-offset-4 [&_code]:rounded [&_code]:bg-muted [&_code]:px-1 [&_code]:font-mono [&_code]:text-[0.9em] [&_h2]:text-base [&_h2]:font-semibold [&_h3]:font-semibold [&_h4]:font-medium [&_ol]:list-decimal [&_ol]:pl-5 [&_pre]:overflow-x-auto [&_pre]:rounded-md [&_pre]:bg-muted [&_pre]:p-3 [&_ul]:list-disc [&_ul]:pl-5"
>
	<!-- eslint-disable-next-line svelte/no-at-html-tags -->
	{@html html}
</div>
