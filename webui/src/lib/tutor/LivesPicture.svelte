<script lang="ts">
	import Band from '#lib/explain/Band.svelte';
	import type { TutorLives } from '#lib/gen/katalab/v1/tutor_pb.js';

	let { lives }: { lives: TutorLives } = $props();

	const line = 22; // px
	const apart = 40;
	const top = 18; // for the names
	const belts = ['blue', 'orange', 'green', 'yellow', 'brown'];
	const place = (n: number) => (n - lives.firstLine) * line;
</script>

<div class="flex gap-2" aria-hidden="true">
	<div class="relative shrink-0" style:width="{lives.lives.length * apart}px" style:height="{lives.code.length * line + top}px">
		{#each lives.lives as l, i (l.name)}
			<span
				class="absolute truncate text-center font-mono text-xs font-semibold"
				style:left="{i * apart - 4}px"
				style:width="{apart - 2}px"
				style:top="{place(l.firstLine)}px">{l.name}</span
			>
			<div class="absolute" style:left="{i * apart}px" style:top="{place(l.firstLine) + top}px">
				<Band height={(l.lastLine - l.firstLine + 1) * line - 4} belt={belts[i] ?? 'blue'} />
			</div>
		{/each}
	</div>
	<div class="min-w-0 flex-1 overflow-x-auto font-mono text-xs" style:padding-top="{top - 2}px">
		{#each lives.code as text, i (i)}
			{@const n = lives.firstLine + i}
			<div
				class="flex w-max min-w-full whitespace-pre {n === lives.troubleLine ? 'rounded bg-destructive/15' : ''}"
				style:height="{line}px"
				style:line-height="{line}px"
			>
				<span class="w-7 shrink-0 pr-2 text-right text-muted-foreground">{n}</span><span class="pr-2">{text}</span>
			</div>
		{/each}
	</div>
</div>
<ul class="mt-2 space-y-0.5 border-t pt-3 text-sm">
	{#each lives.lives as l (l.name)}
		<li>
			<span class="font-mono font-semibold">{l.name}</span>
			{l.borrows ? `borrows from ${l.borrows},` : 'lives'}
			{l.firstLine === l.lastLine ? `in line ${l.firstLine}` : `lines ${l.firstLine} to ${l.lastLine}`}
		</li>
	{/each}
	{#if lives.troubleLine}<li class="pt-1 font-medium text-destructive">Line {lives.troubleLine}: {lives.trouble}</li>{/if}
</ul>
