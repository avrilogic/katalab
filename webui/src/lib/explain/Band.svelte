<script lang="ts">
	// A ribbon that hangs down: the life of one value.
	let { height, belt, class: className = '' }: { height: number; belt: string; class?: string } = $props();
	const width = 30;
	const list = Array.from({ length: 12 }, (_, i) => i / 11).map((t) => ({ t, shade: Math.sin(t * Math.PI) ** 0.8 }));
</script>

<svg {width} {height} viewBox="0 0 {width} {height}" data-belt={belt} aria-hidden="true" fill="none" class="silk overflow-hidden rounded-[7px] {className}">
	{#each list as { t, shade } (t)}
		{@const x = t * width}
		<path d="M{x} 0C{x + 7} {height / 3} {x - 7} {(height * 2) / 3} {x} {height}" style:--shade={shade} />
	{/each}
</svg>
