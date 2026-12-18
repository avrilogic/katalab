<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';
	import Meter from '../Meter.svelte';
	import { cdns, edgeMs, hitRates, originLimit, origins, outcome, requests } from './cdn.js';

	const origin = $derived(chosen(origins, 'origin', 'eu'));
	const cdn = $derived(chosen(cdns, 'cdn', 'on'));
	const hit = $derived(chosen(hitRates, 'hits', '80'));
	const on = $derived(cdn.id === 'on');
	const o = $derived(outcome(origin.id, on, hit.rate));
	const slowest = $derived(o.regions.reduce((a, b) => (b.ms > a.ms ? b : a)));
</script>

<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
	<section class="surface grid gap-4 p-4 sm:p-6" aria-label="Controls">
		<Choice label="The origin server stands in" options={origins} value={origin.id} onchoose={(id) => choose({ origin: id })} />
		<Choice label="In front of it" options={cdns} value={cdn.id} onchoose={(id) => choose({ cdn: id })} />
		{#if on}
			<Choice label="Share of requests the edge answers itself" options={hitRates} value={hit.id} onchoose={(id) => choose({ hits: id })} />
		{/if}
	</section>
	<section class="surface-solid grid gap-5 p-4 sm:p-6" aria-label="What follows" data-testid="cdn">
		<p class="text-sm text-muted-foreground">
			{requests.toLocaleString('en-US')} requests a second from users in four regions.
			{#if on}
				Each region has an edge server {edgeMs} ms away. It answers a hit itself and asks the origin in {origin.name} on a miss.
			{:else}
				Every request travels to the origin in {origin.name} and back.
			{/if}
			Below: the average time of a request per region.
		</p>
		<ul class="grid gap-4">
			{#each o.regions as r (r.id)}
				<li class="grid gap-1" data-testid="region">
					<Meter label={r.name} value={r.ms} max={340} limit={150} unit="ms" text="{Math.round(r.ms)} ms" />
					{#if on}
						<p class="text-xs text-muted-foreground">
							Without a CDN: {Math.round(r.withoutMs)} ms.
							{#if r.ms > r.withoutMs}A miss here takes a detour through the edge, so the CDN costs a little time.{/if}
						</p>
					{/if}
				</li>
			{/each}
		</ul>
		<Meter label="Load on the origin" value={o.originLoad} max={requests} limit={originLimit} unit="requests/s" />
		<p class="text-sm" data-testid="verdict">
			{#if o.overloaded}
				<span class="font-semibold text-destructive">The origin is overloaded.</span> It takes {originLimit.toLocaleString('en-US')} requests a second;
				{on ? 'a higher hit rate at the edge would take the rest.' : 'a CDN would answer most of them before they reach it.'}
			{:else}
				<span class="font-semibold text-success">The origin copes</span>, with {Math.round(originLimit - o.originLoad).toLocaleString('en-US')} requests a second
				to spare.
			{/if}
			On average a request takes {Math.round(o.averageMs)} ms; users in {slowest.name} wait longest, {Math.round(slowest.ms)} ms.
		</p>
	</section>
</div>
