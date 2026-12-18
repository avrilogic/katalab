<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';
	import Meter from '../Meter.svelte';
	import { burstFactor, burstFrom, burstSeconds, limits, patterns, perWorker, rates, run, seconds, workerCounts } from './queues.js';

	const rate = $derived(chosen(rates, 'rate', '100'));
	const pattern = $derived(chosen(patterns, 'pattern', 'burst'));
	const workers = $derived(chosen(workerCounts, 'workers', '4'));
	const limit = $derived(chosen(limits, 'limit', 'none'));
	const burst = $derived(pattern.id === 'burst');
	const r = $derived(run(rate.rate, burst, workers.count, limit.limit));
	const n = (x: number) => Math.round(x).toLocaleString('en-US');

	const width = 300;
	const top = 8;
	const bottom = 104;
	// The top of the chart: a round number above the longest queue (and the limit, if it is near).
	const ceiling = $derived.by(() => {
		const highest = Math.max(50, r.longest, Number.isFinite(limit.limit) && limit.limit < r.longest * 2 ? limit.limit : 0);
		const step = 10 ** Math.floor(Math.log10(highest));
		return ([1, 2, 5, 10].find((m) => m * step >= highest) ?? 10) * step;
	});
	const x = (t: number) => ((t + 1) / seconds) * width;
	const y = (q: number) => bottom - (Math.min(q, ceiling) / ceiling) * (bottom - top);
	const line = $derived(`M0 ${bottom} ` + r.steps.map((s) => `L${x(s.t).toFixed(1)} ${y(s.queue).toFixed(1)}`).join(' '));
	const area = $derived(`${line} L${width} ${bottom} Z`);
	const marks = [0, 10, 20, 30, 40, 50, 60];
</script>

<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
	<section class="surface grid gap-4 p-4 sm:p-6" aria-label="Controls">
		<Choice label="Messages the producers send" options={rates} value={rate.id} onchoose={(id) => choose({ rate: id })} />
		<Choice label="Over time" options={patterns} value={pattern.id} onchoose={(id) => choose({ pattern: id })} />
		<Choice label="Workers, {perWorker} messages a second each" options={workerCounts} value={workers.id} onchoose={(id) => choose({ workers: id })} />
		<Choice label="Most messages the queue holds" options={limits} value={limit.id} onchoose={(id) => choose({ limit: id })} />
	</section>
	<section class="surface-solid grid gap-5 p-4 sm:p-6" aria-label="What follows" data-testid="queues">
		<p class="text-sm text-muted-foreground">
			{rate.rate} messages a second come in{#if burst}, and {rate.rate * burstFactor} a second from {burstFrom} s to {burstFrom + burstSeconds} s{/if}.
			{workers.count} workers handle {r.capacity} a second together.
		</p>
		<figure class="grid gap-1">
			<svg
				viewBox="0 0 {width} 120"
				class="h-40 w-full"
				role="img"
				aria-label="Messages waiting in the queue over {seconds} seconds; the longest queue is {n(r.longest)}"
			>
				{#if burst}
					<rect x={x(burstFrom - 1)} y={top} width={x(burstSeconds - 1)} height={bottom - top} class="fill-warning/15" />
				{/if}
				<line x1="0" x2={width} y1={top} y2={top} class="stroke-border" stroke-dasharray="2 3" />
				<path d={area} class="fill-primary/20" />
				<path d={line} class="fill-none stroke-primary" stroke-width="2" />
				{#if Number.isFinite(limit.limit) && limit.limit <= ceiling}
					<line x1="0" x2={width} y1={y(limit.limit)} y2={y(limit.limit)} class="stroke-destructive" stroke-dasharray="4 3" />
				{/if}
				{#each r.steps as s (s.t)}
					{#if s.dropped > 0}
						<rect x={x(s.t) - 4} y={bottom + 2} width="4" height="4" class="fill-destructive" />
					{/if}
				{/each}
				<line x1="0" x2={width} y1={bottom + 0.5} y2={bottom + 0.5} class="stroke-border" />
				{#each marks as m (m)}
					<text x={Math.min(width - 6, Math.max(4, (m / seconds) * width))} y="118" text-anchor="middle" class="fill-muted-foreground text-[8px]">{m} s</text>
				{/each}
				<text x="2" y={top + 8} class="fill-muted-foreground text-[8px]">{n(ceiling)}</text>
			</svg>
			<figcaption class="text-xs text-muted-foreground">
				Messages waiting at the end of each second.
				{#if burst}The yellow band is the burst.{/if}
				{#if Number.isFinite(limit.limit)}The red dashed line is the limit; red squares below mark seconds in which messages were dropped.{/if}
			</figcaption>
		</figure>
		<Meter label="Load on the workers" value={rate.rate} max={Math.max(rate.rate, r.capacity) * 1.25} limit={r.capacity} unit="messages/s" />
		<dl class="grid grid-cols-2 gap-3 text-sm sm:grid-cols-4">
			<div>
				<dt class="text-muted-foreground">Longest queue</dt>
				<dd class="font-mono font-semibold tabular-nums" data-testid="longest">{n(r.longest)}</dd>
			</div>
			<div>
				<dt class="text-muted-foreground">Longest wait</dt>
				<dd class="font-mono font-semibold tabular-nums">{r.longestWait.toFixed(1)} s</dd>
			</div>
			<div>
				<dt class="text-muted-foreground">Average wait</dt>
				<dd class="font-mono font-semibold tabular-nums">{r.averageWait.toFixed(1)} s</dd>
			</div>
			<div>
				<dt class="text-muted-foreground">Dropped</dt>
				<dd class="font-mono font-semibold tabular-nums {r.dropped ? 'text-destructive' : ''}" data-testid="dropped">{n(r.dropped)}</dd>
			</div>
		</dl>
		<p class="text-sm" data-testid="verdict">
			{#if r.growing}
				<span class="font-semibold text-destructive">The workers fall behind.</span>
				{rate.rate - r.capacity} more messages arrive each second than they handle.
				{#if Number.isFinite(limit.limit)}The queue fills up to its limit, and from then on new messages are dropped.{:else}The queue grows without end, and so
					does the wait: {n(r.final)} messages wait after a minute.{/if}
			{:else if r.dropped}
				<span class="font-semibold text-warning">The burst did not fit.</span> The queue was full, so {n(r.dropped)} messages were dropped. A larger queue or more
				workers would keep them.
			{:else if r.longest}
				<span class="font-semibold text-success">The queue takes the burst.</span> The workers keep their pace and work off the queue with the
				{r.capacity - rate.rate} messages a second they have to spare{#if r.final}; {n(r.final)} still wait after a minute{:else}; it is empty again at
					{r.steps.findIndex((s, i) => i > r.longestAt && s.queue === 0) + 1} s{/if}.
			{:else}
				<span class="font-semibold text-success">The workers keep up.</span> Every message is handled in the second it arrives, and the queue stays empty.
			{/if}
		</p>
		<details class="text-sm">
			<summary class="cursor-pointer text-muted-foreground">The queue as a table</summary>
			<table class="mt-2 w-full tabular-nums">
				<caption class="mb-1 text-left text-muted-foreground">
					Every fifth second: what came in, was handled and dropped in that second, and what waits at its end.
				</caption>
				<thead class="text-left text-muted-foreground">
					<tr>
						<th class="py-1 pr-2 font-normal">Time</th>
						<th class="py-1 pr-2 text-right font-normal">Came in</th>
						<th class="py-1 pr-2 text-right font-normal">Handled</th>
						<th class="py-1 pr-2 text-right font-normal">Dropped</th>
						<th class="py-1 text-right font-normal">Waiting</th>
					</tr>
				</thead>
				<tbody>
					{#each r.steps.filter((s) => s.t % 5 === 4) as s (s.t)}
						<tr class="border-t">
							<td class="py-1 pr-2">{s.t + 1} s</td>
							<td class="py-1 pr-2 text-right">{n(s.arrived)}</td>
							<td class="py-1 pr-2 text-right">{n(s.done)}</td>
							<td class="py-1 pr-2 text-right">{n(s.dropped)}</td>
							<td class="py-1 text-right">{n(s.queue)}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</details>
	</section>
</div>
