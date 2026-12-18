<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';
	import { cuts, modes, nodes, outcome, type Node, type ReadResult, type Side, type WriteResult } from './replication.js';

	const cut = $derived(chosen(cuts, 'cut', 'follower'));
	const mode = $derived(chosen(modes, 'mode', 'cp'));
	const o = $derived(outcome(cut.id, mode.id));

	const place: Record<Node, { x: number; y: number }> = { A: { x: 150, y: 30 }, B: { x: 60, y: 140 }, C: { x: 240, y: 140 } };
	const links: [Node, Node][] = [
		['A', 'B'],
		['A', 'C'],
		['B', 'C']
	];
	const sideOf = (n: Node) => o.sides.find((s) => s.nodes.includes(n))!;
	const broken = (a: Node, b: Node) => sideOf(a) !== sideOf(b);
	const tone = (s: Side) => (s.reads === 'refused' ? 'destructive' : s.reads === 'stale' ? 'warning' : 'success');
	const fill = { success: 'fill-success/25 stroke-success', warning: 'fill-warning/25 stroke-warning', destructive: 'fill-destructive/20 stroke-destructive' };
	const text = { success: 'text-success', warning: 'text-warning', destructive: 'text-destructive' };
	const readText: Record<ReadResult, string> = {
		fresh: 'answered with the latest data',
		stale: 'answered, but may miss what was written on the other side',
		refused: 'refused'
	};
	const writeText: Record<WriteResult, string> = {
		ok: 'accepted once two of three nodes have them',
		merged: 'accepted here, merged with the other side when the network is back',
		refused: 'refused'
	};
	const list = (ns: readonly Node[]) => (ns.length === 1 ? ns[0] : ns.slice(0, -1).join(', ') + ' and ' + ns.at(-1));
	const label = $derived(
		nodes.map((n) => `${n}: ${readText[sideOf(n).reads]}`).join('; ') + (links.some(([a, b]) => broken(a, b)) ? '. Cut links are dashed.' : '.')
	);
</script>

<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
	<section class="surface grid gap-4 p-4 sm:p-6" aria-label="Controls">
		<Choice label="Cut the network" options={cuts} value={cut.id} onchoose={(id) => choose({ cut: id })} />
		<Choice label="Consistency" options={modes} value={mode.id} onchoose={(id) => choose({ mode: id })} />
	</section>
	<section class="surface-solid grid gap-5 p-4 sm:p-6" aria-label="What follows" data-testid="replication">
		<p class="text-sm text-muted-foreground">
			Three nodes keep a copy of the same data, and clients talk to all three.
			{#if mode.id === 'cp'}
				A write counts only once a majority, two of three, has it; the leader orders the writes.
			{:else}
				Each node answers and takes writes on its own, and passes them on to the others.
			{/if}
			Below: what clients of each node get.
		</p>
		<figure class="grid gap-1">
			<svg viewBox="0 0 300 175" class="h-44 w-full" role="img" aria-label={label}>
				{#each links as [a, b] (a + b)}
					{@const cutHere = broken(a, b)}
					<line
						x1={place[a].x}
						y1={place[a].y}
						x2={place[b].x}
						y2={place[b].y}
						class={cutHere ? 'stroke-destructive' : 'stroke-foreground/40'}
						stroke-width="2"
						stroke-dasharray={cutHere ? '5 5' : undefined}
					/>
					{#if cutHere}
						<text x={(place[a].x + place[b].x) / 2} y={(place[a].y + place[b].y) / 2 + 5} text-anchor="middle" class="fill-destructive text-base font-bold"
							>✕</text
						>
					{/if}
				{/each}
				{#each nodes as n (n)}
					{@const s = sideOf(n)}
					<circle cx={place[n].x} cy={place[n].y} r="22" class={fill[tone(s)]} stroke-width="2" />
					<text x={place[n].x} y={place[n].y + 5} text-anchor="middle" class="fill-foreground text-sm font-semibold">{n}</text>
					{#if s.leader === n}
						<text x={place[n].x} y={place[n].y + (n === 'A' ? -27 : 36)} text-anchor="middle" class="fill-muted-foreground text-[10px]">leader</text>
					{/if}
				{/each}
			</svg>
			<figcaption class="text-xs text-muted-foreground">Green: latest data. Yellow: possibly old data. Red: no answer.</figcaption>
		</figure>
		<ul class="grid gap-3">
			{#each o.sides as s (s.nodes.join(''))}
				<li class="grid gap-1 rounded-xl border p-3 text-sm" data-testid="side">
					<p class="font-semibold {text[tone(s)]}">
						{o.sides.length > 1 ? 'Side' : 'Nodes'}
						{list(s.nodes)}
					</p>
					<p><span class="text-muted-foreground">Reads:</span> {readText[s.reads]}.</p>
					<p><span class="text-muted-foreground">Writes:</span> {writeText[s.writes]}.</p>
					{#if s.newLeader}
						<p class="text-xs text-muted-foreground">They no longer hear from A, so they choose {s.leader} as the new leader.</p>
					{:else if mode.id === 'cp' && s.writes === 'refused'}
						<p class="text-xs text-muted-foreground">
							{s.nodes.includes('A') ? 'A cannot reach a majority, so it stops leading.' : 'One node alone is no majority.'} Refusing is better than answering
							with old data.
						</p>
					{/if}
				</li>
			{/each}
		</ul>
		<p class="text-sm" data-testid="verdict">
			{#if o.served === 1 && !o.conflicts}
				<span class="font-semibold text-success">All clients get answers, and all see the same data.</span>
			{:else if o.conflicts}
				<span class="font-semibold text-warning">All clients get answers, but the sides drift apart.</span> Two writes to the same item on different sides
				conflict; when the network is back, one wins (for example the later one) or both are merged.
			{:else if o.served === 0}
				<span class="font-semibold text-destructive">No side has a majority, so no client gets an answer.</span> The data stays right, but the system is down.
			{:else}
				<span class="font-semibold text-destructive">{Math.round((1 - o.served) * 100)} % of the clients get no answer</span>, but no one ever reads old data.
			{/if}
		</p>
	</section>
</div>
