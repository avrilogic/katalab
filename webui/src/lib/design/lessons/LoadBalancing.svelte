<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';
	import Meter from '../Meter.svelte';
	import { algorithms, checks, downs, load, outcome, servers } from './load-balancing.js';

	const algorithm = $derived(chosen(algorithms, 'algorithm', 'round-robin'));
	const down = $derived(chosen(downs, 'down', 'none'));
	const health = $derived(chosen(checks, 'health', 'on'));
	const o = $derived(outcome(algorithm.id, down.id, health.id === 'on'));
	const ms = (x: number) => (Number.isFinite(x) ? `${Math.round(x)} ms` : 'no end');
	const overloaded = $derived(o.servers.filter((s) => s.overloaded).map((s) => s.id));
</script>

<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
	<section class="surface grid gap-4 p-4 sm:p-6" aria-label="Controls">
		<Choice label="How the balancer picks a server" options={algorithms} value={algorithm.id} onchoose={(id) => choose({ algorithm: id })} />
		<Choice label="Servers" options={downs} value={down.id} onchoose={(id) => choose({ down: id })} />
		<Choice label="Health checks" options={checks} value={health.id} onchoose={(id) => choose({ health: id })} />
	</section>
	<section class="surface-solid grid gap-5 p-4 sm:p-6" aria-label="What follows" data-testid="load-balancing">
		<p class="text-sm text-muted-foreground">
			{load} requests a second from 8 clients go to four servers. A is the fastest and takes {servers[0].capacity} a second, D the slowest and takes
			{servers[3].capacity}. Below: how full each server is.
		</p>
		<ul class="grid gap-4">
			{#each o.servers as s (s.id)}
				<li class="grid gap-1" data-testid="server">
					{#if s.up}
						<Meter label="Server {s.id}, takes {s.capacity}/s" value={s.utilisation * 100} max={150} limit={100} text="{Math.round(s.load)}/s · {Math.round(s.utilisation * 100)} %" />
						<p class="text-xs text-muted-foreground">
							{#if s.overloaded}
								<span class="font-semibold text-destructive">Overloaded: the queue grows without end.</span>
							{:else}
								About {s.queue.toFixed(1)} requests waiting or in work, a response takes {ms(s.responseMs)}.
							{/if}
						</p>
					{:else}
						<div class="flex items-baseline justify-between gap-2 text-sm">
							<span class="text-muted-foreground">Server {s.id}, takes {s.capacity}/s</span>
							<span class="font-mono font-semibold {s.load > 0 ? 'text-destructive' : 'text-muted-foreground'}">down</span>
						</div>
						<div class="h-3 rounded-full border border-dashed {s.load > 0 ? 'border-destructive bg-destructive/20' : 'bg-muted'}" aria-hidden="true"></div>
						<p class="text-xs text-muted-foreground">
							{#if s.load > 0}
								<span class="font-semibold text-destructive">The balancer still sends it {Math.round(s.load)} requests a second, and they all fail.</span>
							{:else}
								The health checks found it down: the balancer sends it nothing.
							{/if}
						</p>
					{/if}
				</li>
			{/each}
		</ul>
		<p class="text-sm" data-testid="verdict">
			{#if o.failed > 0}
				<span class="font-semibold text-destructive">{Math.round(o.failedShare * 100)} % of the requests fail.</span>
			{/if}
			{#if overloaded.length}
				<span class="font-semibold text-destructive">Server {overloaded.join(' and ')} cannot keep up</span>: its users wait longer and longer, while
				{o.servers.some((s) => s.up && !s.overloaded) ? 'other servers still have room.' : 'there is no room left anywhere.'}
			{:else if o.failed === 0}
				<span class="font-semibold text-success">Every request is answered.</span> The slowest server answers in {ms(o.slowestMs)} on average.
			{:else}
				The servers that are up answer, the slowest in {ms(o.slowestMs)}.
			{/if}
		</p>
	</section>
</div>
