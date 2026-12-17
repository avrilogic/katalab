<script lang="ts">
	// Writes what a model said. Every piece is text to Svelte; there is no
	// {@html} here and there must never be one.
	import type { Block, Inline } from './text.js';

	const coming = { picture: 'Drawing a picture…', change: 'Writing the change…', review: 'Writing the review…', diagram: 'Drawing a diagram…' };
	let { pieces, onlines }: { pieces: Block[]; onlines?: (first: number) => void } = $props();

	function label({ first, last, named }: Extract<Inline, { kind: 'lines' }>): string {
		const numbers = first === last ? `${first}` : `${first}–${last}`;
		return named ? numbers : `${first === last ? 'line' : 'lines'} ${numbers}`;
	}
</script>

{#snippet inline(parts: Inline[])}
	{#each parts as p, i (i)}
		{#if p.kind === 'text'}{p.text}{:else if p.kind === 'code'}<code class="rounded bg-muted px-1 font-mono text-[0.9em] wrap-break-word"
				>{p.text}</code
			>{:else if p.kind === 'strong'}<strong class="font-semibold">{@render inline(p.parts)}</strong
			>{:else if p.kind === 'em'}<em>{@render inline(p.parts)}</em
			>{:else if p.kind === 'link'}<a class="underline underline-offset-4" href={p.href} target="_blank" rel="noreferrer"
				>{@render inline(p.parts)}</a
			>{:else if onlines}<button
				type="button"
				class="cursor-pointer rounded bg-chart-1/15 px-1 font-medium text-chart-1 hover:underline focus-visible:outline-2"
				aria-label={label({ ...p, named: false })}
				onclick={() => onlines(p.first)}>{label(p)}</button
			>{:else}<strong class="font-medium">{label(p)}</strong>{/if}
	{/each}
{/snippet}

{#snippet block(b: Block)}
	{#if b.kind === 'paragraph'}
		<p class="whitespace-pre-line wrap-break-word">{@render inline(b.parts)}</p>
	{:else if b.kind === 'coming'}
		<p class="text-muted-foreground">{coming[b.what]}</p>
	{:else if b.kind === 'code'}
		<!-- svelte-ignore a11y_no_noninteractive_tabindex (it scrolls) -->
		<pre class="overflow-x-auto rounded-md bg-muted p-3 font-mono text-[0.9em]" tabindex="0">{b.text}</pre>
	{:else if b.ordered}
		<ol class="list-decimal space-y-1 pl-5" start={b.start}>
			{#each b.items as item, i (i)}<li>{#each item as c, j (j)}{@render block(c)}{/each}</li>{/each}
		</ol>
	{:else}
		<ul class="list-disc space-y-1 pl-5">
			{#each b.items as item, i (i)}<li>{#each item as c, j (j)}{@render block(c)}{/each}</li>{/each}
		</ul>
	{/if}
{/snippet}

<div class="min-w-0 space-y-3 text-sm leading-relaxed">
	{#each pieces as b, i (i)}{@render block(b)}{/each}
</div>
