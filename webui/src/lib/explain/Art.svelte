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
	{:else if id === 'two-pointers'}
		{#each [0, 1, 2, 3, 4, 5, 6, 7] as i (i)}
			<rect x={22 + i * 36} y="46" width="28" height="40" rx="9" style:fill={i === 2 || i === 5 ? 'var(--silk-core)' : i < 2 || i > 5 ? tone(70) : tone(20)} />
		{/each}
		<path d="M36 104C60 116 70 104 90 100M268 104C244 116 234 104 214 100" stroke-width="5" style:stroke="var(--silk-mid)" />
	{:else if id === 'sliding-window'}
		{#each [0, 1, 2, 3, 4, 5, 6, 7] as i (i)}
			<rect x={22 + i * 36} y="50" width="28" height="32" rx="8" style:fill={i >= 2 && i <= 5 ? 'var(--silk-core)' : tone(40)} />
		{/each}
		<rect x="88" y="38" width="144" height="56" rx="14" stroke-width="4" style:stroke="var(--silk-mid)" />
	{:else if id === 'binary-search'}
		{#each [0, 1, 2, 3] as i (i)}
			<rect x={22 + (i * 276) / 8} y={20 + i * 24} width={276 / 2 ** i} height="16" rx="8" style:fill={i === 3 ? 'var(--silk-core)' : tone(15 + i * 15)} />
		{/each}
	{:else if id === 'heap'}
		<path d="M160 28L100 66M160 28L220 66M100 66L70 104M100 66L130 104M220 66L190 104" stroke-width="4" style:stroke="var(--silk-mid)" />
		{#each [[160, 28], [100, 66], [220, 66], [70, 104], [130, 104], [190, 104]] as [x, y], i (i)}
			<circle cx={x} cy={y} r="14" style:fill={i === 0 ? 'var(--silk-core)' : tone(25 + i * 8)} />
		{/each}
	{:else if id === 'graph-search'}
		{#each [0, 1, 2, 3, 4, 5, 6, 7, 8, 9] as c (c)}
			{#each [0, 1, 2, 3] as r (r)}
				{@const d = c + r}
				<rect x={30 + c * 27} y={14 + r * 27} width="22" height="22" rx="6" style:fill={d < 3 ? 'var(--silk-core)' : d < 6 ? tone(30) : tone(75)} />
			{/each}
		{/each}
	{:else if id === 'dp-table'}
		{#each [0, 1, 2, 3] as r (r)}
			{#each [0, 1, 2, 3, 4, 5, 6, 7] as c (c)}
				{@const filled = r * 8 + c <= 19}
				<rect x={34 + c * 32} y={16 + r * 26} width="26" height="20" rx="6" style:fill={r * 8 + c === 19 ? 'var(--silk-core)' : filled ? tone(30) : tone(85)} />
			{/each}
		{/each}
	{:else if id === 'registers'}
		{#each [0, 1, 2, 3, 4, 5, 6, 7] as i (i)}
			<rect x={22 + i * 36} y="44" width="30" height="44" rx="9" style:fill={i === 7 ? 'var(--silk-core)' : i >= 4 ? tone(35) : tone(15)} />
		{/each}
		<path d="M166 102H310" stroke-width="5" style:stroke="var(--silk-mid)" />
	{:else if id === 'flags'}
		{#each [0, 1, 2, 3] as i (i)}
			<circle cx={70 + i * 60} cy="66" r="20" style:fill={i === 1 ? 'var(--silk-core)' : tone(25)} />
		{/each}
	{:else if id === 'addressing'}
		{#each [0, 1, 2, 3, 4, 5] as i (i)}
			<rect x={40 + i * 42} y="64" width="34" height="40" rx="9" style:fill={i === 3 ? 'var(--silk-core)' : tone(25)} />
		{/each}
		<path d="M57 50C110 16 160 16 183 56" stroke-width="5" style:stroke="var(--silk-mid)" />
	{:else if id === 'stack-frame'}
		{#each [0, 1, 2, 3] as i (i)}
			<rect x="100" y={14 + i * 26} width="120" height="20" rx="7" style:fill={i === 0 ? 'var(--silk-core)' : tone(20 + i * 15)} />
		{/each}
		<path d="M240 100L240 26M232 36L240 24L248 36" stroke-width="5" style:stroke="var(--silk-mid)" />
	{:else if id === 'calling-convention'}
		{#each [0, 1, 2, 3, 4, 5] as i (i)}
			<rect x={30 + i * 44} y="30" width="36" height="28" rx="8" style:fill={tone(20 + i * 8)} />
		{/each}
		<rect x="128" y="84" width="64" height="30" rx="10" style:fill="var(--silk-core)" />
	{:else if id === 'syscall'}
		<rect x="40" y="30" width="100" height="72" rx="14" style:fill={tone(25)} />
		<rect x="180" y="30" width="100" height="72" rx="14" style:fill="var(--silk-core)" />
		<path d="M140 66H180M170 56L182 66L170 76" stroke-width="6" style:stroke="var(--silk-mid)" />
	{:else if id === 'platforms'}
		{#each [16, 31, 32] as n, r (r)}
			{#each Array.from({ length: n }, (_, i) => i) as i (i)}
				<rect x={26 + (i % 16) * 17} y={10 + r * 40 + (i >= 16 ? 17 : 0)} width="13" height="13" rx="4" style:fill={i === [4, 0, 10][r] ? 'var(--silk-core)' : tone(20 + r * 22)} />
			{/each}
		{/each}
	{/if}
</svg>
