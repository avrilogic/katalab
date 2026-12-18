<script lang="ts">
	import { longestWithin, parseValues, windowCode } from '#lib/explain/algorithms.js';
	import Code from '#lib/explain/Code.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import Formula from '#lib/math/Formula.svelte';
	import { choose, chosenNumber, chosenText } from '#lib/explain/state.svelte.js';
	import Steps from '#lib/explain/Steps.svelte';
	import ValuesField from '#lib/explain/ValuesField.svelte';

	const parseList = (t: string) => parseValues(t, 16, 0, 99);
	const parseBudget = (t: string) => parseValues(t, 1, 0, 999);
	const valuesText = $derived(parseList(chosenText('values', '')) ? chosenText('values', '') : '4, 2, 7, 1, 1, 3, 6, 2, 1, 5');
	const budgetText = $derived(parseBudget(chosenText('budget', '')) ? chosenText('budget', '') : '10');
	const values = $derived(parseList(valuesText)!);
	const steps = $derived(longestWithin(values, parseBudget(budgetText)![0]!));
	const at = $derived(Math.min(chosenNumber('step', 9999, 0), steps.length - 1));
	const s = $derived(steps[at]!);
</script>

<Explainer id="sliding-window">
	<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
		<section class="surface-solid grid gap-5 p-4 sm:p-6">
			<div class="flex flex-wrap gap-4">
				<ValuesField
					label="Values"
					value={valuesText}
					parse={parseList}
					onvalid={(t) => choose({ values: t })}
					hint="Up to 16 whole numbers from 0 to 99."
					class="min-w-56 grow"
				/>
				<ValuesField label="Budget" value={budgetText} parse={parseBudget} onvalid={(t) => choose({ budget: t })} hint="0 to 999." class="w-28" />
			</div>
			<div class="grid gap-2">
				<ol class="flex flex-wrap gap-1.5 sm:gap-2" aria-label="The values" data-belt="green">
					{#each values as v, i (i)}
						{@const inside = i >= s.left && i <= s.right}
						{@const best = s.best > 0 && i >= s.bestLeft && i < s.bestLeft + s.best}
						<li class="grid w-11 justify-items-center gap-1 sm:w-12">
							<span
								class="grid h-12 w-full place-items-center rounded-xl font-mono text-lg font-semibold transition-all {inside
									? 'bg-(--silk-core) text-(--silk-dot)'
									: i > s.right
										? 'border bg-card text-muted-foreground'
										: 'bg-muted text-muted-foreground line-through'}"
								data-testid={inside ? 'inside' : undefined}>{v}</span
							>
							<span class="h-1.5 w-full rounded-full {best ? 'bg-primary' : ''}" aria-hidden="true"></span>
						</li>
					{/each}
				</ol>
				<p class="text-xs text-muted-foreground">The line below marks the longest window found so far.</p>
			</div>
			<dl class="flex flex-wrap gap-x-8 gap-y-2">
				<div>
					<dt class="text-sm text-muted-foreground">In the window</dt>
					<dd class="font-mono text-xl font-semibold" data-testid="total">{s.total}</dd>
				</div>
				<div>
					<dt class="text-sm text-muted-foreground">Longest so far</dt>
					<dd class="font-mono text-xl font-semibold" data-testid="best">{s.best}</dd>
				</div>
			</dl>
			<Steps count={steps.length} step={at} onstep={(n) => choose({ step: String(n) })} says={s.says} />
		</section>
		<section class="surface p-4">
			<h2 class="mb-2 text-sm font-semibold text-muted-foreground">In Python</h2>
			<Code source={windowCode} current={s.line} />
		</section>
	</div>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">Why is it fast?</h2>
		<p class="max-w-3xl">
			Every value enters the window once on the right and leaves it at most once on the left, so the work is about <Formula tex="2n" />, not the <Formula tex="n^2" /> of trying every
			start and end. It works because the values are not negative: a window that is over the budget only gets worse when it grows, so its left
			end can safely move on. With negative values a longer window could become cheaper again, and the window would need another idea, such as
			prefix sums.
		</p>
	{/snippet}
</Explainer>
