<script lang="ts">
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import Pause from '@lucide/svelte/icons/pause';
	import Play from '@lucide/svelte/icons/play';
	import { Button } from '#lib/components/ui/button/index.js';
	import { TutorBlockState, type TutorMemory } from '#lib/gen/katalab/v1/tutor_pb.js';
	import { drawn, heightOf, ribbonsOf, stateNames, wordsOf } from './memory.js';

	let { memory, onlines }: { memory: TutorMemory; onlines?: (first: number) => void } = $props();

	let at = $state(0);
	let playing = $state(false);
	const step = $derived(memory.steps[Math.min(at, memory.steps.length - 1)]!);
	const last = $derived(at >= memory.steps.length - 1);
	const height = $derived(heightOf(memory.steps));

	// Only on request, and it ends by itself.
	$effect(() => {
		if (!playing) return;
		const clock = setInterval(() => {
			if (at < memory.steps.length - 1) at++;
			if (at >= memory.steps.length - 1) playing = false;
		}, 2500);
		return () => clearInterval(clock);
	});

	function go(to: number) {
		playing = false;
		at = to;
	}
	function play() {
		if (last) at = 0;
		playing = !playing;
	}
</script>

<div class="grid grid-cols-[minmax(0,5fr)_minmax(1.5rem,1fr)_minmax(0,5fr)] text-sm" aria-hidden="true">
	<p class="mb-1 font-semibold">Stack</p>
	<span></span>
	<p class="mb-1 font-semibold">Heap</p>
	<div style:height="{height}px">
		{#each step.stack as f, i (i)}
			<div class="overflow-hidden rounded-lg bg-muted" style:margin-bottom="{drawn.gap}px">
				<p class="truncate px-2 pt-1 font-mono text-xs text-muted-foreground" style:height="{drawn.head}px">{f.name}</p>
				{#each f.variables as v, j (j)}
					<p class="flex items-center justify-between gap-2 border-t border-background px-2" style:height="{drawn.row}px">
						<span class="truncate font-mono font-semibold {v.moved ? 'line-through' : ''}">{v.name}</span>
						<span class="min-w-0 truncate {v.dangling ? 'text-destructive' : 'text-muted-foreground'}"
							>{v.to || v.dangling || v.toFrame ? 'address' : v.value}</span
						>
					</p>
				{/each}
			</div>
		{:else}
			<p class="rounded-lg border-2 border-dashed border-input p-2 text-muted-foreground">empty</p>
		{/each}
	</div>
	<svg class="w-full overflow-visible" {height} viewBox="0 0 100 {height}" preserveAspectRatio="none" fill="none">
		{#each ribbonsOf(step) as r (r.key)}
			<path
				d={r.to === undefined
					? `M0 ${r.from}L70 ${r.from}`
					: r.back
						? `M0 ${r.from}C75 ${r.from} 75 ${r.to} 4 ${r.to}`
						: `M0 ${r.from}C55 ${r.from} 45 ${r.to} 100 ${r.to}`}
				stroke-width={r.dead ? 2.5 : 5}
				stroke-dasharray={r.dead ? '5 5' : undefined}
				stroke-linecap={r.dead ? 'butt' : 'round'}
				vector-effect="non-scaling-stroke"
				class={r.dead ? 'stroke-destructive' : 'stroke-primary'}
			/>
		{/each}
	</svg>
	<div style:height="{height}px">
		{#each step.heap as b (b.id)}
			<div
				class="rounded-lg {b.state === TutorBlockState.LIVE
					? 'bg-primary text-primary-foreground'
					: b.state === TutorBlockState.LOST
						? 'text-destructive outline-2 -outline-offset-2 outline-destructive'
						: 'text-muted-foreground outline-2 -outline-offset-2 outline-input outline-dashed'}"
				style:margin-bottom="{drawn.gap}px"
				style:padding="{drawn.pad}px"
			>
				<div class="grid grid-cols-4" style:gap="{drawn.cellGap}px">
					{#each b.cells as cell, i (i)}
						<span
							class="grid min-w-0 place-items-center overflow-hidden rounded border border-current/40 font-mono text-xs font-semibold"
							style:height="{drawn.cell}px"><span class="max-w-full truncate px-0.5">{cell}</span></span
						>
					{/each}
				</div>
				<p class="truncate pt-1 text-xs" style:height="{drawn.state}px">{stateNames[b.state]}</p>
			</div>
		{:else}
			<p class="rounded-lg border-2 border-dashed border-input p-2 text-muted-foreground">empty</p>
		{/each}
	</div>
</div>

<div class="mt-2 border-t pt-3">
	<div class="min-h-16 text-sm leading-relaxed" aria-live="polite" data-testid="picture-says">
		<p>
			{#if step.line && onlines}<button
					type="button"
					class="cursor-pointer rounded bg-chart-1/15 px-1 font-medium text-chart-1 hover:underline"
					onclick={() => onlines(step.line)}>line {step.line}</button
				>{:else if step.line}<strong class="font-medium">line {step.line}</strong>{/if}
			{step.text}
		</p>
		<p class="sr-only">{wordsOf(step)}</p>
	</div>
	{#if memory.steps.length > 1}
		<div class="mt-2 flex flex-wrap items-center gap-2">
			<Button size="sm" variant="outline" onclick={() => go(at - 1)} disabled={at === 0}><ArrowLeft /> Back</Button>
			<Button size="sm" onclick={() => go(at + 1)} disabled={last}>Next <ArrowRight /></Button>
			<Button size="icon-sm" variant="ghost" onclick={play} aria-label={playing ? 'Pause' : 'Play'} title={playing ? 'Pause' : 'Play'}>
				{#if playing}<Pause />{:else}<Play />{/if}
			</Button>
			<span class="text-xs text-muted-foreground tabular-nums">Step {at + 1} of {memory.steps.length}</span>
		</div>
	{/if}
</div>
