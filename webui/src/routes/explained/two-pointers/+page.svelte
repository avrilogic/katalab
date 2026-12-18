<script lang="ts">
	import { closestPair, parseValues, twoPointersCode } from '#lib/explain/algorithms.js';
	import Code from '#lib/explain/Code.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import Formula from '#lib/math/Formula.svelte';
	import { choose, chosenNumber, chosenText } from '#lib/explain/state.svelte.js';
	import Steps from '#lib/explain/Steps.svelte';
	import ValuesField from '#lib/explain/ValuesField.svelte';

	const parseList = (t: string) => parseValues(t, 12);
	const parseTarget = (t: string) => parseValues(t, 1, -198, 198);
	const valuesText = $derived(parseList(chosenText('values', '')) ? chosenText('values', '') : '12, 3, 9, 17, 5, 21, 8');
	const targetText = $derived(parseTarget(chosenText('target', '')) ? chosenText('target', '') : '25');
	const steps = $derived(closestPair(parseList(valuesText)!, parseTarget(targetText)![0]!));
	const at = $derived(Math.min(chosenNumber('step', 9999, 0), steps.length - 1));
	const s = $derived(steps[at]!);
</script>

<Explainer id="two-pointers">
	<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
		<section class="surface-solid grid gap-5 p-4 sm:p-6">
			<div class="flex flex-wrap gap-4">
				<ValuesField
					label="Values"
					value={valuesText}
					parse={parseList}
					onvalid={(t) => choose({ values: t })}
					hint="Up to 12 whole numbers from -99 to 99."
					class="min-w-56 grow"
				/>
				<ValuesField label="Target" value={targetText} parse={parseTarget} onvalid={(t) => choose({ target: t })} hint="One number." class="w-28" />
			</div>
			<ol class="flex flex-wrap gap-1.5 sm:gap-2" aria-label="The sorted values" data-belt="blue">
				{#each s.values as v, i (i)}
					{@const inside = i >= s.left && i <= s.right}
					{@const pointed = i === s.left || i === s.right}
					<li class="grid w-12 justify-items-center gap-1 sm:w-14">
						<span
							class="grid h-12 w-full place-items-center rounded-xl font-mono text-lg font-semibold transition-all sm:h-14 {pointed
								? 'bg-(--silk-core) text-(--silk-dot)'
								: inside
									? 'border-2 border-(--silk-mid) bg-card'
									: 'bg-muted text-muted-foreground line-through'}"
							data-testid="value">{v}</span
						>
						<span class="h-5 text-xs font-semibold" data-testid={pointed ? 'pointer' : undefined}
							>{i === s.left && i === s.right ? 'both' : i === s.left ? 'left' : i === s.right ? 'right' : ''}</span
						>
					</li>
				{/each}
			</ol>
			<p class="text-sm text-muted-foreground">
				Best sum so far: <span class="font-mono text-xl font-semibold text-foreground" data-testid="best">{s.best ?? '–'}</span>
			</p>
			<Steps count={steps.length} step={at} onstep={(n) => choose({ step: String(n) })} says={s.says} />
		</section>
		<section class="surface p-4">
			<h2 class="mb-2 text-sm font-semibold text-muted-foreground">In Python</h2>
			<Code source={twoPointersCode} current={s.line} />
		</section>
	</div>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">Why is nothing missed?</h2>
		<p class="max-w-3xl">
			Trying every pair takes about <Formula tex="\frac&#123;n^2&#125;&#123;2&#125;" /> sums. The pointers need at most <Formula tex="n - 1" />, because each step rules out a whole row of pairs at once: when the
			sum is too small, the smallest value cannot reach the target even with the largest partner left, so no pair with it is worth trying. That
			only holds because the values are sorted; sorting costs <Formula tex="n \log n" />, and still beats <Formula tex="n^2" /> by far.
		</p>
	{/snippet}
</Explainer>
