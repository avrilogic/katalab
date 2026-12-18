<script lang="ts">
	import { firstAtLeast, parseValues, searchCode } from '#lib/explain/algorithms.js';
	import Code from '#lib/explain/Code.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { choose, chosenNumber, chosenText } from '#lib/explain/state.svelte.js';
	import Steps from '#lib/explain/Steps.svelte';
	import ValuesField from '#lib/explain/ValuesField.svelte';

	const parseList = (t: string) => parseValues(t, 15);
	const parseTarget = (t: string) => parseValues(t, 1);
	const valuesText = $derived(parseList(chosenText('values', '')) ? chosenText('values', '') : '3, 7, 8, 12, 15, 15, 20, 26, 31, 40, 44');
	const targetText = $derived(parseTarget(chosenText('target', '')) ? chosenText('target', '') : '15');
	const steps = $derived(firstAtLeast(parseList(valuesText)!, parseTarget(targetText)![0]!));
	const at = $derived(Math.min(chosenNumber('step', 9999, 0), steps.length - 1));
	const s = $derived(steps[at]!);
	const done = $derived(at === steps.length - 1);
</script>

<Explainer id="binary-search">
	<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
		<section class="surface-solid grid gap-5 p-4 sm:p-6">
			<div class="flex flex-wrap gap-4">
				<ValuesField
					label="Values"
					value={valuesText}
					parse={parseList}
					onvalid={(t) => choose({ values: t })}
					hint="Up to 15 whole numbers from -99 to 99; they are sorted for you."
					class="min-w-56 grow"
				/>
				<ValuesField label="Looking for" value={targetText} parse={parseTarget} onvalid={(t) => choose({ target: t })} hint="One number." class="w-28" />
			</div>
			<ol class="flex flex-wrap gap-1.5 sm:gap-2" aria-label="The sorted values" data-belt="orange">
				{#each [...s.values, null] as v, i (i)}
					{@const inside = i >= s.lo && i <= s.hi}
					{@const found = done && i === s.lo}
					<li class="grid w-11 justify-items-center gap-1 sm:w-12">
						<span
							class="grid h-12 w-full place-items-center rounded-xl font-mono text-lg font-semibold transition-all {found
								? 'bg-primary text-primary-foreground'
								: i === s.mid
									? 'bg-(--silk-core) text-(--silk-dot)'
									: inside
										? 'border-2 border-(--silk-mid) bg-card'
										: 'bg-muted text-muted-foreground line-through'} {v === null ? 'border-dashed text-sm' : ''}"
							data-testid={found ? 'found' : i === s.mid ? 'mid' : undefined}>{v ?? 'end'}</span
						>
						<span class="text-xs text-muted-foreground tabular-nums">{i}</span>
					</li>
				{/each}
			</ol>
			<p class="text-sm text-muted-foreground">
				Still possible: <span class="font-semibold text-foreground" data-testid="left">{s.hi - s.lo + 1} of {s.values.length + 1} places</span>
			</p>
			<Steps count={steps.length} step={at} onstep={(n) => choose({ step: String(n) })} says={s.says} />
		</section>
		<section class="surface p-4">
			<h2 class="mb-2 text-sm font-semibold text-muted-foreground">In Python</h2>
			<Code source={searchCode} current={s.line} />
		</section>
	</div>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">Halving adds up</h2>
		<p class="max-w-3xl">
			Each look throws away half of what is left, so a million sorted values need about 20 looks, a billion about 30. The same idea works far from
			lists: whenever a yes-or-no question flips from no to yes exactly once ("is this speed fast enough?", "does a ship of this size carry
			everything in time?"), binary search finds the place where it flips. Watch the boundaries: <code class="font-mono text-sm">hi</code> starts
			after the end, and <code class="font-mono text-sm">lo = mid + 1</code> is what makes the loop end.
		</p>
	{/snippet}
</Explainer>
