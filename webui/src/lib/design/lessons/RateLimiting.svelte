<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';
	import { buckets, compare, limit, patterns, slotMs, slots, windowSlots } from './rate-limiting.js';

	const pattern = $derived(chosen(patterns, 'pattern', 'edge'));
	const bucket = $derived(chosen(buckets, 'bucket', '5'));
	const rows = $derived(compare(pattern.counts, bucket.size));
	const all = $derived(pattern.counts.reduce((a, b) => a + b, 0));
	const fixed = $derived(rows.find((r) => r.id === 'fixed')!);

	const width = 300;
	const slot = width / slots;
	const gap = 7;
	const height = $derived(Math.max(...pattern.counts) * gap + 6);
	const notes: Record<string, string> = $derived({
		bucket: `Holds up to ${bucket.size} tokens and gets ${limit} a second. Each request takes one.`,
		fixed: `Counts from 0 s to 1 s, 1 s to 2 s and so on: ${limit} in each.`,
		sliding: `Looks back one second from each request: at most ${limit} in it.`
	});
	const seconds = (from: number) => `${((from * slotMs) / 1000).toFixed(1)} s`;
</script>

<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
	<section class="surface grid gap-4 p-4 sm:p-6" aria-label="Controls">
		<Choice label="Requests over three seconds" options={patterns} value={pattern.id} onchoose={(id) => choose({ pattern: id })} />
		<Choice label="Size of the token bucket" options={buckets} value={bucket.id} onchoose={(id) => choose({ bucket: id })} />
		<p class="text-sm text-muted-foreground">
			All three limiters allow {limit} requests a second. Each dot is one request, in steps of {slotMs} ms.
		</p>
	</section>
	<section class="surface-solid grid gap-5 p-4 sm:p-6" aria-label="What follows" data-testid="rate-limiting">
		<p class="text-sm text-muted-foreground">
			{all} requests in three seconds. Filled dots are let through, empty red rings are refused. The shaded part of each row is the second in which it let the most
			through.
		</p>
		{#each rows as r (r.id)}
			<figure class="grid gap-1" data-testid="limiter-{r.id}">
				<figcaption class="flex flex-wrap items-baseline justify-between gap-x-3 text-sm">
					<span class="font-semibold">{r.name}</span>
					<span class="tabular-nums">
						<span class="text-success">{r.passed} let through</span> ·
						<span class={r.refused ? 'text-destructive' : ''}>{r.refused} refused</span> ·
						<span class={r.most.count > limit ? 'font-semibold text-warning' : ''}>at most {r.most.count} in one second</span>
					</span>
				</figcaption>
				<svg
					viewBox="0 0 {width} {height}"
					class="h-auto w-full"
					role="img"
					aria-label="{r.name}: {r.passed} of {all} requests let through, at most {r.most.count} in one second"
				>
					<rect x={r.most.from * slot} y="0" width={Math.min(windowSlots, slots - r.most.from) * slot} {height} class="fill-warning/15" />
					{#each [windowSlots, 2 * windowSlots] as w (w)}
						<line x1={w * slot} x2={w * slot} y1="0" y2={height} class={r.id === 'fixed' ? 'stroke-foreground/60' : 'stroke-border'} stroke-dasharray="3 3" />
					{/each}
					{#each pattern.counts as n, i (i)}
						{#each Array.from({ length: n }, (_, k) => k) as k (k)}
							{@const cx = i * slot + slot / 2}
							{@const cy = height - 5 - k * gap}
							{#if k < r.through[i]!}
								<circle {cx} {cy} r="2.8" class="fill-success" />
							{:else}
								<circle {cx} {cy} r="2.4" class="fill-none stroke-destructive" stroke-width="1.2" />
							{/if}
						{/each}
					{/each}
				</svg>
				<p class="text-xs text-muted-foreground">{notes[r.id]}</p>
			</figure>
		{/each}
		<div class="flex justify-between text-xs text-muted-foreground tabular-nums" aria-hidden="true">
			<span>0 s</span><span>1 s</span><span>2 s</span><span>3 s</span>
		</div>
		<p class="text-sm" data-testid="verdict">
			{#if fixed.most.count > limit}
				<span class="font-semibold text-warning">The fixed window let {fixed.most.count} requests through in one second</span>, from {seconds(fixed.most.from)} to
				{seconds(fixed.most.from + windowSlots)}: the end of one window and the start of the next each allow {limit}. The sliding window never lets more than
				{limit} into any second.
			{:else}
				All three keep to about {limit} a second here. Try a burst at a window edge or spikes to see where they differ.
			{/if}
			The token bucket allows short bursts up to its size and then smooths to {limit} a second.
		</p>
		<details class="text-sm">
			<summary class="cursor-pointer text-muted-foreground">The requests as a table</summary>
			<table class="mt-2 w-full tabular-nums">
				<caption class="mb-1 text-left text-muted-foreground">Each time with requests, and how many of them each limiter lets through.</caption>
				<thead class="text-left text-muted-foreground">
					<tr>
						<th class="py-1 pr-2 font-normal">Time</th>
						<th class="py-1 pr-2 text-right font-normal">Requests</th>
						{#each rows as r (r.id)}
							<th class="py-1 pr-2 text-right font-normal last:pr-0">{r.name}</th>
						{/each}
					</tr>
				</thead>
				<tbody>
					{#each pattern.counts as n, i (i)}
						{#if n}
							<tr class="border-t">
								<td class="py-1 pr-2">{i * slotMs} ms</td>
								<td class="py-1 pr-2 text-right">{n}</td>
								{#each rows as r (r.id)}
									<td class="py-1 pr-2 text-right last:pr-0 {r.through[i]! < n ? 'text-destructive' : ''}">{r.through[i]}</td>
								{/each}
							</tr>
						{/if}
					{/each}
				</tbody>
			</table>
		</details>
	</section>
</div>
