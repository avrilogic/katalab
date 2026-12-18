<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';
	import Meter from '../Meter.svelte';
	import { databaseLimit, databaseMs, cacheMs, items, outcome, reads, requests, sizes, skews, topShare } from './caching.js';

	const read = $derived(chosen(reads, 'reads', '80'));
	const size = $derived(chosen(sizes, 'cache', '5'));
	const skew = $derived(chosen(skews, 'skew', 'some'));
	const o = $derived(outcome(read.share, size.share, skew.s));
	const pct = (x: number) => `${(x * 100).toFixed(x < 0.1 ? 1 : 0)} %`;
	// The popularity of the items, drawn as a curve: the cached part is filled.
	const curve = $derived.by(() => {
		const points = 60;
		const list = Array.from({ length: points }, (_, i) => {
			const rank = Math.max(1, Math.round((items / points) * i));
			return { x: (i / (points - 1)) * 300, h: rank ** -skew.s };
		});
		const top = list[0]!.h;
		return list.map((p) => ({ x: p.x, y: 90 - (p.h / top) * 80 }));
	});
	const line = $derived(curve.map((p, i) => `${i ? 'L' : 'M'}${p.x.toFixed(1)} ${p.y.toFixed(1)}`).join(' '));
	const cut = $derived(size.share * 300);
	const filled = $derived.by(() => {
		const inside = curve.filter((p) => p.x <= cut);
		return `${inside.map((p, i) => `${i ? 'L' : 'M'}${p.x.toFixed(1)} ${p.y.toFixed(1)}`).join(' ')} L${inside.at(-1)!.x.toFixed(1)} 90 L0 90 Z`;
	});
</script>

<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
	<section class="surface grid gap-4 p-4 sm:p-6" aria-label="Controls">
		<Choice label="Share of requests that are reads" options={reads} value={read.id} onchoose={(id) => choose({ reads: id })} />
		<Choice label="The cache holds, of {items.toLocaleString('en-US')} items" options={sizes} value={size.id} onchoose={(id) => choose({ cache: id })} />
		<Choice label="How the items are asked for" options={skews} value={skew.id} onchoose={(id) => choose({ skew: id })} />
	</section>
	<section class="surface-solid grid gap-5 p-4 sm:p-6" aria-label="What follows" data-testid="caching">
		<p class="text-sm text-muted-foreground">
			{requests.toLocaleString('en-US')} requests a second: {Math.round(o.reads).toLocaleString('en-US')} reads, {Math.round(o.writes).toLocaleString('en-US')}
			writes. Writes always go to the database and delete the item in the cache.
		</p>
		<figure class="grid gap-1">
			<svg viewBox="0 0 300 100" class="h-28 w-full" role="img" aria-label="Popularity of the items, most asked for first; the part in the cache is filled">
				<path d={filled} class="fill-primary/25" />
				<path d={line} class="fill-none stroke-primary" stroke-width="2" />
				<line x1={cut} x2={cut} y1="5" y2="92" class="stroke-foreground/50" stroke-dasharray="3 3" />
				<line x1="0" x2="300" y1="90.5" y2="90.5" class="stroke-border" />
			</svg>
			<figcaption class="text-xs text-muted-foreground">
				Items from the most asked for to the least. The filled part is in the cache and gets {pct(topShare(Math.round(items * size.share), items, skew.s))} of
				the reads.
			</figcaption>
		</figure>
		<Meter label="Hit rate of reads" value={o.hitRate * 100} max={100} text={pct(o.hitRate)} />
		<Meter label="Load on the database" value={o.databaseLoad} max={requests} limit={databaseLimit} unit="requests/s" />
		<p class="text-sm" data-testid="verdict">
			{#if o.overloaded}
				<span class="font-semibold text-destructive">The database is overloaded.</span> It takes {databaseLimit.toLocaleString('en-US')} requests a second;
				{#if o.writes > databaseLimit}the writes alone are more than that, and no cache helps with writes.{:else}a larger cache or more popular items would
					take the rest.{/if}
			{:else}
				<span class="font-semibold text-success">The database copes</span>, with {Math.round(databaseLimit - o.databaseLoad).toLocaleString('en-US')} requests a
				second to spare.
			{/if}
			A read takes {o.readMs.toFixed(1)} ms on average: {cacheMs} ms from the cache, {cacheMs + databaseMs} ms on a miss.
		</p>
	</section>
</div>
