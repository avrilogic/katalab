<script lang="ts">
	import Check from '@lucide/svelte/icons/circle-check';
	import Info from '@lucide/svelte/icons/info';
	import { Button } from '#lib/components/ui/button/index.js';
	import { TutorCheck, type TutorChange } from '#lib/gen/katalab/v1/tutor_pb.js';
	import { applyChange, rowsOf } from './change.js';

	let {
		change,
		source,
		ontake,
		onagain
	}: {
		change: TutorChange;
		/** The code in the editor now. */
		source: string;
		/** Gets the new code; without it the change is only shown. */
		ontake?: (source: string) => void;
		/** Asks anew, if that is possible. */
		onagain?: () => void;
	} = $props();

	let decision = $state<'open' | 'taken' | 'declined'>('open');
	const result = $derived(applyChange(source, change.edits));

	function take() {
		if (result === undefined) return;
		decision = 'taken';
		ontake?.(result);
	}
</script>

<section class="w-full overflow-hidden rounded-lg border text-sm" aria-label="Suggested change" data-testid="change">
	<!-- svelte-ignore a11y_no_noninteractive_tabindex (it scrolls) -->
	<div class="overflow-x-auto py-1 font-mono text-[13px] leading-6" tabindex="0" role="group" aria-label="Comparison">
		{#each change.edits as e, i (i)}
			{#if i}<div class="my-1 border-t border-dashed"></div>{/if}
			{#each rowsOf(e) as r, j (j)}
				<div
					class="flex w-max min-w-full whitespace-pre {r.kind === 'old'
						? 'bg-destructive/12'
						: r.kind === 'new'
							? 'bg-success/15'
							: 'text-muted-foreground'}"
				>
					<span class="w-9 shrink-0 pr-2 text-right text-muted-foreground" aria-hidden="true">{r.line ?? ''}</span>
					<span class="w-4 shrink-0" aria-hidden="true">{r.kind === 'old' ? '−' : r.kind === 'new' ? '+' : ''}</span>
					<span class="sr-only">{r.kind === 'old' ? 'removed: ' : r.kind === 'new' ? 'new: ' : ''}</span>
					<span class="pr-3">{r.text}</span>
				</div>
			{/each}
		{/each}
	</div>
	{#if ontake}
		<div class="grid gap-3 border-t p-3">
			{#if change.check === TutorCheck.PASSED}
				<p class="flex items-start gap-2"><Check class="mt-0.5 size-4 shrink-0 text-success" /> It was run: with this the exercise passes.</p>
			{:else if change.check === TutorCheck.FAILED}
				<p class="flex items-start gap-2">
					<Info class="mt-0.5 size-4 shrink-0 text-warning" /> It was run: the exercise does not pass with this alone.
				</p>
			{:else}
				<p class="text-muted-foreground">It could not be run before. Run it yourself after taking it over.</p>
			{/if}
			{#if decision === 'taken'}
				<p role="status">Taken over. Ctrl+Z in the editor takes it back.</p>
			{:else if decision === 'declined'}
				<p class="text-muted-foreground" role="status">Not taken over.</p>
			{:else if result === undefined}
				<div class="flex flex-wrap items-center gap-2">
					<p class="mr-auto">Your code is another one by now at this place.</p>
					{#if onagain}<Button size="sm" variant="outline" onclick={onagain}>Ask anew</Button>{/if}
				</div>
			{:else}
				<div class="flex gap-2">
					<Button size="sm" onclick={take}>Take over</Button>
					<Button size="sm" variant="outline" onclick={() => (decision = 'declined')}>No, thanks</Button>
				</div>
			{/if}
		</div>
	{/if}
</section>
