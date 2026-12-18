<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import Rich from '#lib/math/Rich.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';
	import { position, product, steps, view } from './approach.js';

	const modes = [
		{ id: 'do', name: 'Do it' },
		{ id: 'skip', name: 'Skip it' }
	] as const;
	const step = $derived(chosen(steps, 'step', 'deep'));
	const mode = $derived(chosen(modes, 'mode', 'skip'));
	const v = $derived(view(step.id, mode.id === 'skip'));
</script>

<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
	<section class="surface grid gap-4 p-4 sm:p-6" aria-label="Controls">
		<Choice label="Step" options={steps} value={step.id} onchoose={(id) => choose({ step: id })} />
		<Choice label="This step" options={modes} value={mode.id} onchoose={(id) => choose({ mode: id })} />
	</section>
	<section class="surface-solid grid gap-5 p-4 sm:p-6" aria-label="What follows" data-testid="approach">
		<p class="text-sm text-muted-foreground">The example: {product}. The steps, in their order:</p>
		<ol class="flex flex-wrap gap-1.5 text-sm" aria-label="The steps of a design">
			{#each steps as s, i (s.id)}
				{@const here = s.id === v.step.id}
				{@const hurt = s.id === v.hurt?.id}
				<li
					class="rounded-lg border px-2.5 py-1 {here && v.skipped ? 'border-dashed text-muted-foreground line-through' : ''} {here && !v.skipped
						? 'border-primary bg-primary text-primary-foreground'
						: ''} {hurt ? 'border-destructive text-destructive' : ''}"
					aria-current={here ? 'step' : undefined}
				>
					{i + 1}. {s.name}{#if here && v.skipped}<span class="sr-only"> (skipped)</span>{/if}{#if hurt}<span class="sr-only"> (goes wrong here)</span>{/if}
				</li>
			{/each}
		</ol>
		<div class="grid gap-2">
			<h3 class="text-sm font-semibold">
				Step {position(v.step.id) + 1}, {v.step.name.toLowerCase()}: {v.skipped ? 'what it would give' : 'what it gives'}
			</h3>
			<ul class="grid list-disc gap-1 pl-5 text-sm {v.skipped ? 'text-muted-foreground' : ''}">
				{#each v.step.gives as g (g)}
					<li><Rich text={g} /></li>
				{/each}
			</ul>
		</div>
		<p class="text-sm" data-testid="verdict">
			{#if v.skipped}
				<span class="font-semibold text-destructive">
					Skipped. {#if v.hurt}Later, at step {position(v.hurt.id) + 1} ({v.hurt.name.toLowerCase()}):{:else}After the design is done:{/if}
				</span>
				{v.step.skipped}
			{:else}
				<span class="font-semibold text-success">Done.</span>
				{#if position(v.step.id) < steps.length - 1}The next step builds on it. Choose “Skip it” to see what goes wrong without it.{:else}The design is complete
					and its reasons are written down.{/if}
			{/if}
		</p>
	</section>
</div>
