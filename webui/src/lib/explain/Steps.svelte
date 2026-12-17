<script lang="ts">
	import ChevronFirst from '@lucide/svelte/icons/chevron-first';
	import ChevronLast from '@lucide/svelte/icons/chevron-last';
	import ChevronLeft from '@lucide/svelte/icons/chevron-left';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import Pause from '@lucide/svelte/icons/pause';
	import Play from '@lucide/svelte/icons/play';
	import { onDestroy } from 'svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { noFill } from '#lib/no-fill.js';

	// Going through the steps of an algorithm: one at a time, all of them, or on its own.
	let { count, step, onstep, says }: { count: number; step: number; onstep: (n: number) => void; says: string } = $props();
	let timer: ReturnType<typeof setInterval> | undefined = $state();
	const last = $derived(Math.max(count - 1, 0));

	function stop() {
		clearInterval(timer);
		timer = undefined;
	}
	function play() {
		if (timer) return stop();
		if (step >= last) onstep(0);
		timer = setInterval(() => {
			if (step >= last) stop();
			else onstep(step + 1);
		}, 900);
	}
	const go = (n: number) => {
		stop();
		onstep(Math.min(Math.max(n, 0), last));
	};
	onDestroy(stop);
</script>

<div class="grid gap-3">
	<div class="flex flex-wrap items-center gap-2">
		<Button variant="outline" size="icon" onclick={() => go(0)} disabled={step === 0} aria-label="First step"><ChevronFirst /></Button>
		<Button variant="outline" size="icon" onclick={() => go(step - 1)} disabled={step === 0} aria-label="Step back"><ChevronLeft /></Button>
		<Button onclick={play} aria-label={timer ? 'Pause' : 'Play'} class="min-w-24">
			{#if timer}<Pause /> Pause{:else}<Play /> Play{/if}
		</Button>
		<Button variant="outline" size="icon" onclick={() => go(step + 1)} disabled={step >= last} aria-label="Next step"><ChevronRight /></Button>
		<Button variant="outline" size="icon" onclick={() => go(last)} disabled={step >= last} aria-label="Last step"><ChevronLast /></Button>
		<input
			{...noFill({ type: 'range' })}
			type="range"
			min="0"
			max={last}
			value={step}
			oninput={(e) => go(Number(e.currentTarget.value))}
			aria-label="Step"
			class="min-w-32 grow accent-(--primary)"
		/>
		<span class="text-sm text-muted-foreground tabular-nums" data-testid="step">Step {step + 1} of {count}</span>
	</div>
	<p class="min-h-14 border-t pt-3 text-lg" aria-live="polite" data-testid="says">{says}</p>
</div>
