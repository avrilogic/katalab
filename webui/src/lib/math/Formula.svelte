<script lang="ts">
	import 'katex/dist/katex.min.css';
	import { rendered } from './formulas.js';

	// A formula in LaTeX. scripts/formulas.mjs has rendered it; no page
	// computes one, and one that is not in the list stands as it is written.
	let { tex }: { tex: string } = $props();
	const html = $derived(rendered(tex));
</script>

<!-- eslint-disable-next-line svelte/no-at-html-tags -->
{#if html}{@html html}{:else}<code>{tex}</code>{/if}
