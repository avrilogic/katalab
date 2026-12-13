<script lang="ts">
	import { cn } from '#lib/utils.js';
	import { behind, size, threads } from './silk.js';

	// The ribbon as a background. Its colours come from data-belt (colours.css).
	let { class: className }: { class?: string } = $props();
	const list = threads(behind);
</script>

<svg
	viewBox="0 0 {size.width} {size.height}"
	preserveAspectRatio="xMidYMid slice"
	fill="none"
	aria-hidden="true"
	class={cn('silk pointer-events-none', className)}
>
	{#each list as t (t.path)}<path d={t.path} style:--shade={t.shade} />{/each}
</svg>
