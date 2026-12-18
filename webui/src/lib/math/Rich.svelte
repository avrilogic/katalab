<script lang="ts">
	import Formula from './Formula.svelte';
	import { pieces } from './formulas.js';

	// A line of text with formulas between dollars; everything else is text.
	let { text }: { text: string } = $props();
</script>

{#each pieces(text) as p, i (i)}{#if p.tex}<Formula tex={p.tex} />{:else}{p.text}{/if}{/each}
