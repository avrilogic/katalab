<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';
	import Meter from '../Meter.svelte';
	import { ceiling, loads, outcome, readShare, stages } from './scale-out.js';

	const load = $derived(chosen(loads, 'load', '1200'));
	const stage = $derived(chosen(stages, 'stage', 'split'));
	const o = $derived(outcome(stage.id, load.rps));
	const pct = (x: number) => `${Math.round(x * 100)} %`;
	const ms = (x: number) => (Number.isFinite(x) ? `${x < 10 ? x.toFixed(1) : Math.round(x)} ms` : 'no answer');
	const n = (x: number) => Math.round(x).toLocaleString('en-US');
</script>

<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
	<section class="surface grid gap-4 p-4 sm:p-6" aria-label="Controls">
		<Choice label="Requests a second" options={loads} value={load.id} onchoose={(id) => choose({ load: id })} />
		<Choice label="How the system is built" options={stages} value={stage.id} onchoose={(id) => choose({ stage: id })} />
		<p class="text-xs text-muted-foreground">
			An app server takes 500 requests a second, a database 1,500. {Math.round(readShare * 100)} % of requests only read.
		</p>
	</section>
	<section class="surface-solid grid gap-5 p-4 sm:p-6" aria-label="What follows" data-testid="scale-out">
		<p class="text-sm text-muted-foreground">
			{n(load.rps)} requests a second go through these parts, from the client inward. This setup takes up to {n(ceiling(stage.id))} requests a second.
		</p>
		<ol class="flex flex-wrap items-center gap-1.5 text-sm" aria-label="The parts of the system">
			<li class="rounded-lg border px-2.5 py-1">Clients</li>
			{#each o.tiers as t (t.id)}
				<li aria-hidden="true" class="text-muted-foreground">→</li>
				<li class="rounded-lg border px-2.5 py-1 {t.utilisation >= 1 ? 'border-destructive text-destructive' : ''}">
					{t.count > 1 ? `${t.count} × ` : ''}{t.name}
				</li>
			{/each}
		</ol>
		<div class="grid gap-3">
			{#each o.tiers as t (t.id)}
				<Meter
					label="{t.name}: busy, each of {t.count}"
					value={Math.min(t.utilisation, 1.5) * 100}
					max={150}
					limit={100}
					text={t.utilisation >= 1 ? `over full (${pct(t.utilisation)})` : `${pct(t.utilisation)} · ${ms(t.ms)}`}
				/>
			{/each}
		</div>
		<p class="text-sm" data-testid="verdict">
			{#if o.overloaded}
				<span class="font-semibold text-destructive">{o.bottleneck.name} cannot keep up.</span> It gets {n(o.bottleneck.load / o.bottleneck.count)} requests a
				second for each instance and takes {n(o.bottleneck.capacity)}. The queue grows without end, so requests time out.
			{:else}
				<span class="font-semibold text-success">The system copes.</span> A request takes {ms(o.ms)} on average. The busiest part is {o.bottleneck.name.toLowerCase()}
				at {pct(o.bottleneck.utilisation)}: it saturates first.
			{/if}
		</p>
		<p class="text-xs text-muted-foreground">
			Time in a part is its time when idle divided by (1 − how busy it is). At 50 % busy a request takes twice as long, at 90 % ten times.
		</p>
	</section>
</div>
