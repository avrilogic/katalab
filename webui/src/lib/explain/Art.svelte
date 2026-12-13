<script lang="ts">
	// The small picture of an explainer: curves that say what the page shows.
	let { id }: { id: string } = $props();
	const tone = (part: number) => `color-mix(in oklab, var(--silk-mid), var(--silk-edge) ${part}%)`;
</script>

<svg viewBox="0 0 320 132" aria-hidden="true" fill="none" stroke-linecap="round" class="block w-full bg-muted">
	{#if id === 'data-types'}
		{#each [1, 2, 4, 4, 8] as n, i (i)}
			<rect x="24" y={18 + i * 21} width={n * 33} height="13" rx="6.5" style:fill={i === 3 ? 'var(--silk-core)' : tone(25)} />
		{/each}
	{:else if id === 'optimizer'}
		{#each [0, 1, 2, 3, 4, 5, 6] as i (i)}
			<path d="M16 {18 + i * 16}C130 {18 + i * 16} 150 66 304 66" stroke-width="5" style:stroke={i === 3 ? 'var(--silk-core)' : tone(i * 8)} />
		{/each}
	{:else if id === 'lifetimes'}
		<g stroke-width="15">
			<path d="M28 32C110 8 190 52 292 30" style:stroke="var(--silk-mid)" />
			<path d="M70 68C130 50 180 84 238 66" style:stroke={tone(45)} />
			<path d="M112 104C150 92 176 116 214 102" style:stroke="var(--silk-core)" />
		</g>
	{/if}
</svg>
