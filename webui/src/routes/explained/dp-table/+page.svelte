<script lang="ts">
	import { coinWays, parseValues, tableCode } from '#lib/explain/algorithms.js';
	import Code from '#lib/explain/Code.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import Formula from '#lib/math/Formula.svelte';
	import { choose, chosenNumber, chosenText } from '#lib/explain/state.svelte.js';
	import Steps from '#lib/explain/Steps.svelte';
	import ValuesField from '#lib/explain/ValuesField.svelte';

	const parseCoins = (t: string) => {
		const coins = parseValues(t, 4, 1, 20);
		return coins && new Set(coins).size === coins.length ? coins : undefined;
	};
	const parseAmount = (t: string) => parseValues(t, 1, 0, 12);
	const coinsText = $derived(parseCoins(chosenText('coins', '')) ? chosenText('coins', '') : '1, 2, 5');
	const amountText = $derived(parseAmount(chosenText('amount', '')) ? chosenText('amount', '') : '7');
	const coins = $derived(parseCoins(coinsText)!);
	const amount = $derived(parseAmount(amountText)![0]!);
	const steps = $derived(coinWays(coins, amount));
	const at = $derived(Math.min(chosenNumber('step', 9999, 0), steps.length - 1));
	const s = $derived(steps[at]!);
	const is = (cell: [number, number] | undefined, r: number, c: number) => !!cell && cell[0] === r && cell[1] === c;
</script>

<Explainer id="dp-table">
	<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
		<section class="surface-solid grid min-w-0 gap-5 p-4 sm:p-6">
			<div class="flex flex-wrap gap-4">
				<ValuesField
					label="Coins"
					value={coinsText}
					parse={parseCoins}
					onvalid={(t) => choose({ coins: t })}
					hint="Up to 4 different values from 1 to 20."
					class="min-w-44 grow"
				/>
				<ValuesField label="Amount" value={amountText} parse={parseAmount} onvalid={(t) => choose({ amount: t })} hint="0 to 12." class="w-28" />
			</div>
			<div class="overflow-x-auto" data-belt="orange">
				<table class="border-separate border-spacing-1 font-mono text-sm">
					<caption class="mb-1 text-left font-sans text-sm text-muted-foreground">Ways to pay each amount with the coins of the row and those above</caption>
					<thead>
						<tr>
							<th class="px-2 text-left font-sans text-xs font-normal text-muted-foreground">coins</th>
							{#each { length: amount + 1 } as _, a (a)}
								<th class="w-9 text-center text-xs font-normal text-muted-foreground" scope="col">{a}</th>
							{/each}
						</tr>
					</thead>
					<tbody>
						{#each s.table as row, r (r)}
							<tr>
								<th scope="row" class="px-2 text-left font-sans text-xs font-semibold whitespace-nowrap">{r === 0 ? 'none' : `+ ${coins[r - 1]}`}</th>
								{#each row as v, c (c)}
									{@const current = is(s.cell, r, c)}
									{@const from = s.from.some(([fr, fc]) => fr === r && fc === c)}
									<td
										class="h-9 w-9 rounded-lg text-center font-semibold transition-colors {current
											? 'bg-(--silk-core) text-(--silk-dot)'
											: from
												? 'border-2 border-(--silk-core) bg-card'
												: v === undefined
													? 'bg-muted'
													: 'bg-card'}"
										data-testid={current ? 'current' : undefined}>{v ?? ''}</td
									>
								{/each}
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Steps count={steps.length} step={at} onstep={(n) => choose({ step: String(n) })} says={s.says} />
		</section>
		<section class="surface p-4">
			<h2 class="mb-2 text-sm font-semibold text-muted-foreground">In Python</h2>
			<Code source={tableCode} current={s.line} />
		</section>
	</div>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">The same question, asked once</h2>
		<p class="max-w-3xl">
			Trying every mix of coins asks the same small questions again and again: "how many ways to pay 3 with 1 and 2?" comes up in every mix that
			ends with 4 left over. Dynamic programming gives each small question one cell and answers it once, from cells that are already filled.
			The art is in choosing the cells: here a row stands for the coins allowed so far, so that every mix is counted once, never in two orders.
			Rows × columns cells, each in constant time: <Formula tex="O(\text&#123;coins&#125; \times \text&#123;amount&#125;)" />, and since a row only reads itself and the row above, one row of memory is
			enough.
		</p>
	{/snippet}
</Explainer>
