<script lang="ts">
	import ChevronFirst from '@lucide/svelte/icons/chevron-first';
	import ChevronLast from '@lucide/svelte/icons/chevron-last';
	import ChevronLeft from '@lucide/svelte/icons/chevron-left';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import { Button } from '#lib/components/ui/button/index.js';
	import { noFill } from '#lib/no-fill.js';
	import * as ToggleGroup from '#lib/components/ui/toggle-group/index.js';
	import { endWords, flags, isSet, registers, show, stackWindow, type State, type View } from './stepper.js';

	// The stepper (spec 011, story 2): registers, flags and the stack before
	// each instruction, forward and back without a new run.
	let {
		states,
		end,
		onstep
	}: {
		states: State[];
		end: string;
		/** The line of exercise.s of the step shown. */
		onstep: (line: number) => void;
	} = $props();

	let at = $state(0);
	let view = $state<View>('hex');
	const views: { value: View; name: string }[] = [
		{ value: 'hex', name: 'Hex' },
		{ value: 'signed', name: 'Signed' },
		{ value: 'unsigned', name: 'Unsigned' },
		{ value: 'chars', name: 'Chars' }
	];
	const last = $derived(states.length - 1);
	const now = $derived(states[Math.min(at, last)]!);
	$effect(() => onstep(now.line));
	// A new run starts at its first step.
	$effect(() => {
		void states;
		at = 0;
	});

	const go = (i: number) => (at = Math.max(0, Math.min(last, i)));
	function key(e: KeyboardEvent) {
		const to = { ArrowLeft: at - 1, ArrowRight: at + 1, Home: 0, End: last }[e.key];
		if (to === undefined || e.target instanceof HTMLInputElement) return;
		e.preventDefault();
		go(to);
	}
	const shown = registers.filter((r) => r !== 'rip');
</script>

<!-- The keys work while the stepper has the focus. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div class="grid min-w-0 gap-3 text-sm" data-testid="stepper" role="group" aria-label="Steps" tabindex="0" onkeydown={key}>
	<div class="flex flex-wrap items-center gap-1">
		<Button size="icon-sm" variant="outline" onclick={() => go(0)} disabled={at === 0} aria-label="To the start"><ChevronFirst /></Button>
		<Button size="icon-sm" variant="outline" onclick={() => go(at - 1)} disabled={at === 0} aria-label="Back"><ChevronLeft /></Button>
		<Button size="icon-sm" variant="outline" onclick={() => go(at + 1)} disabled={at === last} aria-label="Forward"><ChevronRight /></Button>
		<Button size="icon-sm" variant="outline" onclick={() => go(last)} disabled={at === last} aria-label="To the end"><ChevronLast /></Button>
		<span class="px-1 tabular-nums" data-testid="step">Step {at + 1} of {states.length}, line {now.line}</span>
	</div>
	<input
		{...noFill()}
		type="range"
		min="0"
		max={last}
		value={at}
		oninput={(e) => go(Number(e.currentTarget.value))}
		aria-label="Step"
		class="w-full accent-primary"
	/>
	<p class="text-xs text-muted-foreground">{endWords(end, states.length)} Keys: ← → Home End.</p>

	<ToggleGroup.Root type="single" size="sm" variant="outline" class="flex-wrap" bind:value={() => view, (v) => v && (view = v as View)} aria-label="Show values as">
		{#each views as v (v.value)}
			<ToggleGroup.Item value={v.value}>{v.name}</ToggleGroup.Item>
		{/each}
	</ToggleGroup.Root>

	<div class="grid grid-cols-1 gap-x-3 gap-y-0.5 font-mono text-xs min-[400px]:grid-cols-2 xl:grid-cols-3" data-testid="registers">
		{#each shown as r (r)}
			<div class="flex min-w-0 justify-between gap-2 rounded px-1 {now.changed.has(r) ? 'bg-primary/15 font-semibold' : ''}" data-register={r}>
				<span class="text-muted-foreground">{r}</span>
				<span class="truncate">{show(now.regs[r], view)}</span>
			</div>
		{/each}
	</div>

	<div class="flex flex-wrap gap-2" data-testid="flags">
		{#each flags as f (f.name)}
			{@const on = isSet(now.flags, f.bit)}
			<span
				class="flex items-center gap-1.5 rounded-full border px-2 py-0.5 font-mono text-xs {now.changed.has(f.name) ? 'border-primary' : ''}"
				title={f.about}
				data-flag={f.name}
				data-on={on}
			>
				<span class="size-2 rounded-full {on ? 'bg-success' : 'bg-muted-foreground/30'}"></span>{f.name}
			</span>
		{/each}
	</div>

	<div>
		<p class="mb-1 text-xs font-medium text-muted-foreground">Stack, from rsp upward</p>
		<div class="grid gap-0.5 font-mono text-xs" data-testid="stack">
			{#each stackWindow(now) as w (w.address)}
				<div class="flex min-w-0 justify-between gap-2 rounded px-1 {w.changed ? 'bg-primary/15 font-semibold' : ''}">
					<span class="shrink-0 text-muted-foreground"
						>{w.address === now.regs.rsp ? 'rsp → ' : w.address === now.regs.rbp ? 'rbp → ' : ''}0x{w.address.toString(16)}</span
					>
					<span class="truncate">{w.value === undefined ? '?' : show(w.value, view)}</span>
				</div>
			{/each}
		</div>
	</div>
</div>
