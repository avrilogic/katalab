<script lang="ts">
	import { words } from './highlight.js';

	// `marked` is where something is wrong, `current` where the program stands.
	let { source, marked = [], current }: { source: string; marked?: number[]; current?: number } = $props();
	const colours = {
		'': '',
		keyword: 'text-(--code-keyword)',
		type: 'text-(--code-type)',
		string: 'text-(--code-string)',
		comment: 'text-muted-foreground'
	};
	const lines = $derived(source.trimEnd().split('\n'));
</script>

<!-- A region of its own, so that the keyboard can scroll it. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<pre class="overflow-x-auto font-mono text-[0.9rem] leading-[26px]" tabindex="0" aria-label="Code">{#each lines as line, i (i)}<span
			class="block min-w-fit pr-4 {marked.includes(i + 1) ? 'bg-destructive/15' : i + 1 === current ? 'bg-accent' : ''}"
			aria-current={i + 1 === current ? 'step' : undefined}
			><span class="mr-4 inline-block w-6 text-right text-muted-foreground select-none" aria-hidden="true">{i + 1}</span
			>{#each words(line) as w, j (j)}<span class={colours[w.kind]}>{w.text}</span>{/each}{'\n'}</span
		>{/each}</pre>
