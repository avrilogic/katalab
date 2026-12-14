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
	{:else if id === 'padding'}
		<rect x="24" y="18" width="30" height="26" rx="8" style:fill="var(--silk-core)" />
		<rect x="62" y="19" width="233" height="24" rx="8" stroke-width="2" stroke-dasharray="5 6" style:stroke={tone(10)} />
		<rect x="24" y="53" width="272" height="26" rx="8" style:fill="var(--silk-mid)" />
		<rect x="24" y="88" width="30" height="26" rx="8" style:fill="var(--silk-core)" />
		<rect x="62" y="89" width="94" height="24" rx="8" stroke-width="2" stroke-dasharray="5 6" style:stroke={tone(10)} />
		<rect x="164" y="88" width="132" height="26" rx="8" style:fill={tone(30)} />
	{:else if id === 'ownership'}
		<rect x="24" y="22" width="96" height="36" rx="9" style:fill={tone(15)} />
		<rect x="24" y="66" width="96" height="36" rx="9" style:fill={tone(45)} />
		<path d="M122 84C166 84 160 52 206 52" stroke-width="7" style:stroke="var(--silk-core)" />
		<rect x="208" y="30" width="88" height="44" rx="10" style:fill="var(--silk-core)" />
		<path d="M122 40C150 40 150 100 196 104" stroke-width="3" stroke-dasharray="5 7" style:stroke={tone(0)} />
	{:else if id === 'types'}
		<g stroke-width="4">
			<circle cx="124" cy="54" r="36" style:stroke="var(--silk-mid)" />
			<circle cx="196" cy="54" r="36" style:stroke={tone(35)} />
			<circle cx="124" cy="82" r="36" style:stroke={tone(35)} />
			<circle cx="196" cy="82" r="36" style:stroke="var(--silk-mid)" />
		</g>
		<circle cx="160" cy="68" r="12" style:fill="var(--silk-core)" />
	{:else if id === 'ffi'}
		<path d="M104 44C140 26 180 62 216 44M104 88C140 70 180 106 216 88" stroke-width="8" style:stroke="var(--silk-mid)" />
		<rect x="24" y="22" width="80" height="88" rx="14" style:fill="var(--silk-core)" />
		<rect x="216" y="22" width="80" height="88" rx="14" style:fill={tone(30)} />
	{:else if id === 'threads'}
		<path d="M16 34C80 34 96 66 160 66S240 98 304 98" stroke-width="9" style:stroke="var(--silk-mid)" />
		<path d="M16 98C80 98 96 66 160 66S240 34 304 34" stroke-width="9" style:stroke={tone(35)} />
		<circle cx="160" cy="66" r="19" style:fill="var(--silk-core)" />
	{:else if id === 'deadlock'}
		<path d="M128 34A48 48 0 0 1 206 52M192 98A48 48 0 0 1 114 80" stroke-width="9" style:stroke="var(--silk-mid)" />
		<path d="M190 48L209 56L214 36M130 84L111 76L106 96" stroke-width="9" stroke-linejoin="round" style:stroke="var(--silk-mid)" />
		<circle cx="92" cy="52" r="21" style:fill="var(--silk-core)" />
		<circle cx="228" cy="80" r="21" style:fill={tone(30)} />
	{:else if id === 'linking'}
		<path d="M74 38C150 30 160 66 236 66M74 94C150 102 160 66 236 66" stroke-width="7" style:stroke="var(--silk-mid)" />
		<rect x="24" y="20" width="60" height="36" rx="9" style:fill={tone(30)} />
		<rect x="24" y="76" width="60" height="36" rx="9" style:fill={tone(30)} />
		<rect x="216" y="36" width="80" height="60" rx="14" style:fill="var(--silk-core)" />
	{:else if id === 'embedded'}
		<path d="M92 34H60M92 66H60M92 98H60M228 34H260M228 66H260M228 98H260" stroke-width="8" style:stroke={tone(20)} />
		<rect x="92" y="16" width="136" height="100" rx="16" style:fill="var(--silk-core)" />
		<path d="M116 80H136V50H160V80H184V50H204" stroke-width="6" stroke-linejoin="round" style:stroke="var(--silk-dot)" />
	{:else if id === 'numbers'}
		{#each [1, 1, 1, 0, 0, 1, 0, 0] as bit, i (i)}
			<circle
				cx={34 + i * 36}
				cy={66 - Math.sin((i / 7) * Math.PI * 2) * 22}
				r="13"
				stroke-width="4"
				style:stroke="var(--silk-mid)"
				style:fill={bit ? 'var(--silk-core)' : 'none'}
			/>
		{/each}
	{/if}
</svg>
