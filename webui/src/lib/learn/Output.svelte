<script lang="ts">
	import { spans, type Span } from './ansi.js';
	import { place } from './messages.js';

	let { output, onplace }: { output: string; onplace: (line: number, column: number) => void } = $props();

	type Piece = Span & { line?: number; column?: number };

	/** Cuts out the places, so that they can be buttons. */
	function pieces(list: Span[]): Piece[] {
		return list.flatMap((s) => {
			const out: Piece[] = [];
			let rest = s.text;
			for (let m = rest.match(place); m; m = rest.match(place)) {
				out.push({ text: rest.slice(0, m.index), look: s.look });
				out.push({ text: m[0], look: s.look, line: Number(m[1]), column: Number(m[2] ?? 1) });
				rest = rest.slice(m.index! + m[0].length);
			}
			out.push({ text: rest, look: s.look });
			return out.filter((p) => p.text);
		});
	}
	const shown = $derived(pieces(spans(output)));
</script>

<!-- One line on purpose: every space inside would be shown. -->
<pre
	class="terminal overflow-x-auto font-mono text-[13px] leading-5 whitespace-pre">{#each shown as p, i (i)}{#if p.line}<button
				type="button"
				class="{p.look} cursor-pointer underline underline-offset-2"
				onclick={() => onplace(p.line!, p.column!)}>{p.text}</button
			>{:else}<span class={p.look}>{p.text}</span>{/if}{/each}</pre>
