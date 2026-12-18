<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';
	import { calls, logPosition, noticeMs, outcome, sources, steps, time } from './latency.js';

	const source = $derived(chosen(sources, 'from', 'far'));
	const call = $derived(chosen(calls, 'calls', '5'));
	const o = $derived(outcome(source.id, call.n));
	const used = $derived(new Map(o.uses.map((u) => [u.id, u])));
	const marks = [1e3, 1e6, 1e9];
</script>

<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
	<section class="surface grid gap-4 p-4 sm:p-6" aria-label="Controls">
		<Choice label="Where the data of a call is" options={sources} value={source.id} onchoose={(id) => choose({ from: id })} />
		<Choice label="Calls a page makes, one after another" options={calls} value={call.id} onchoose={(id) => choose({ calls: id })} />
		<p class="text-xs text-muted-foreground">The times are rough orders of magnitude. Real hardware is faster or slower by a factor of a few.</p>
	</section>
	<section class="surface-solid grid gap-5 p-4 sm:p-6" aria-label="What follows" data-testid="latency">
		<p class="text-sm text-muted-foreground">
			How long each step takes, on a scale where every mark is a thousand times the one before. The steps this page takes are coloured.
		</p>
		<div class="grid gap-2">
			<div class="relative ml-auto h-4 w-full text-[0.65rem] text-muted-foreground" aria-hidden="true">
				{#each marks as m (m)}
					<span class="absolute -translate-x-1/2 last:-translate-x-full" style:left="{logPosition(m) * 100}%">{time(m)}</span>
				{/each}
			</div>
			<ul class="grid gap-2.5" aria-label="Steps and their times">
				{#each steps as s (s.id)}
					{@const u = used.get(s.id)}
					<li class="grid gap-1">
						<div class="flex items-baseline justify-between gap-2 text-sm">
							<span class={u ? 'font-semibold' : 'text-muted-foreground'}>{s.name}</span>
							<span class="font-mono tabular-nums {u ? 'font-semibold' : 'text-muted-foreground'}"
								>{time(s.ns)}{#if u}<span class="font-normal"> × {u.times}</span>{/if}</span
							>
						</div>
						<div class="h-2 overflow-hidden rounded-full bg-muted" aria-hidden="true">
							<div class="h-full rounded-full {u ? 'bg-primary' : 'bg-foreground/25'}" style:width="{Math.max(2, logPosition(s.ns) * 100)}%"></div>
						</div>
					</li>
				{/each}
			</ul>
		</div>
		<p class="text-sm" data-testid="verdict">
			One call takes {time(o.callNs)}. With {call.n}
			{call.n === 1 ? 'call' : 'calls one after another'} the page waits
			<span class="font-semibold {o.noticed ? 'text-destructive' : 'text-success'}">{time(o.totalNs)}</span>.
			{#if o.noticed}
				That is more than the {noticeMs} ms where people start to notice a wait.
				{#if o.uses[0]}The biggest part is “{o.uses.reduce((a, b) => (b.totalNs > a.totalNs ? b : a)).name.toLowerCase()}”.{/if}
			{:else}
				That is well below the {noticeMs} ms where people start to notice a wait.
			{/if}
		</p>
	</section>
</div>
