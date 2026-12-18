<script lang="ts">
	import Minus from '@lucide/svelte/icons/minus';
	import Plus from '@lucide/svelte/icons/plus';
	import { Button } from '#lib/components/ui/button/index.js';
	import Choice from '#lib/explain/Choice.svelte';
	import { choose, chosen, chosenNumber } from '#lib/explain/state.svelte.js';
	import Meter from '../Meter.svelte';
	import { change, fewest, keyCount, most, points, step } from './consistent-hashing.js';

	const steps = [{ id: 'add' }, { id: 'remove' }] as const;
	const count = $derived(Math.max(fewest, chosenNumber('servers', most, 5)));
	const last = $derived(chosen(steps, 'last', 'add').id);
	const per = $derived(chosen(points, 'points', '8'));
	const servers = $derived(step(count, last));
	const c = $derived(change(servers.before, servers.after, per.count));
	const moved = $derived(c.keys.filter((k) => k.from !== k.to));
	const changed = $derived(last === 'add' ? c.after.at(-1)! : c.before.at(-1)!);

	const size = 240;
	const mid = size / 2;
	const radius = 92;
	// Each server has its own hue; the name stands beside it everywhere, so colour is never the only sign.
	const hue = (server: string) => (Number(server.slice(1)) * 137) % 360;
	const colour = (server: string) => `oklch(0.66 0.15 ${hue(server)})`;
	const xy = (place: number, r: number) => {
		const a = place * 2 * Math.PI - Math.PI / 2;
		return { x: mid + r * Math.cos(a), y: mid + r * Math.sin(a) };
	};
	// The arc that ends at a point belongs to its server: the keys on it go clockwise to that point.
	const arcs = $derived(
		c.ring.map((p, i) => {
			const from = i === 0 ? c.ring.at(-1)!.at - 1 : c.ring[i - 1]!.at;
			const a = xy(from, radius);
			const b = xy(p.at, radius);
			const span = p.at - from;
			const d =
				c.ring.length === 1
					? `M${mid} ${mid - radius} A${radius} ${radius} 0 1 1 ${mid - 0.01} ${mid - radius}`
					: `M${a.x.toFixed(2)} ${a.y.toFixed(2)} A${radius} ${radius} 0 ${span > 0.5 ? 1 : 0} 1 ${b.x.toFixed(2)} ${b.y.toFixed(2)}`;
			return { d, server: p.server };
		})
	);
	const pct = (n: number) => `${Math.round((n / keyCount) * 100)} %`;
</script>

<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
	<section class="surface grid gap-4 p-4 sm:p-6" aria-label="Controls">
		<div class="grid gap-1.5">
			<p class="text-sm text-muted-foreground">Servers on the ring: {count}</p>
			<div class="flex flex-wrap gap-2">
				<Button variant="outline" disabled={count >= most} onclick={() => choose({ servers: String(count + 1), last: 'add' })}>
					<Plus class="size-4" /> Add a server
				</Button>
				<Button variant="outline" disabled={count <= fewest} onclick={() => choose({ servers: String(count - 1), last: 'remove' })}>
					<Minus class="size-4" /> Remove a server
				</Button>
			</div>
		</div>
		<Choice label="Points on the ring per server" options={points} value={per.id} onchoose={(id) => choose({ points: id })} />
		<p class="text-sm text-muted-foreground">
			{keyCount} keys, k1 to k{keyCount}. A key goes clockwise to the next point of a server. Plain modulo sends it to server number hash mod n instead.
		</p>
	</section>
	<section class="surface-solid grid gap-5 p-4 sm:p-6" aria-label="What follows" data-testid="consistent-hashing">
		<p class="text-sm" data-testid="step">
			{#if last === 'add'}{changed} joined: {c.before.length} servers became {c.after.length}.{:else}{changed} left: {c.before.length} servers became
				{c.after.length}.{/if}
		</p>
		<figure class="grid justify-items-center gap-1">
			<svg
				viewBox="0 0 {size} {size}"
				class="h-auto w-full max-w-72"
				role="img"
				aria-label="The ring with {c.after.length} servers and {keyCount} keys; {c.movedRing} keys moved, marked larger"
			>
				<circle cx={mid} cy={mid} r={radius} class="fill-none stroke-muted" stroke-width="10" />
				{#each arcs as a, i (i)}
					<path d={a.d} fill="none" stroke={colour(a.server)} stroke-width="10" />
				{/each}
				{#each c.ring as p, i (i)}
					{@const o = xy(p.at, radius)}
					<circle cx={o.x} cy={o.y} r="4" fill={colour(p.server)} class="stroke-background" stroke-width="1.5" />
					{#if per.count === 1}
						{@const t = xy(p.at, radius + 17)}
						<text x={t.x} y={t.y} text-anchor="middle" dominant-baseline="middle" class="fill-foreground text-[11px] font-semibold">{p.server}</text>
					{/if}
				{/each}
				{#each c.keys as k (k.key)}
					{@const o = xy(k.at, radius - 16)}
					{#if k.from !== k.to}
						<circle cx={o.x} cy={o.y} r="4" class="fill-warning stroke-foreground" stroke-width="1" />
					{:else}
						<circle cx={o.x} cy={o.y} r="2" class="fill-muted-foreground/60" />
					{/if}
				{/each}
				<text x={mid} y={mid - 6} text-anchor="middle" class="fill-foreground text-[20px] font-semibold">{c.movedRing}</text>
				<text x={mid} y={mid + 12} text-anchor="middle" class="fill-muted-foreground text-[10px]">keys moved</text>
			</svg>
			<figcaption class="text-center text-xs text-muted-foreground">
				Coloured arcs: the part of the ring each server owns. Dots inside: the keys; the large yellow ones moved.
			</figcaption>
		</figure>
		<Meter label="Keys that move on the ring" value={c.movedRing} max={keyCount} text="{c.movedRing} of {keyCount} ({pct(c.movedRing)})" />
		<Meter label="Keys that move with hash mod n" value={c.movedModulo} max={keyCount} text="{c.movedModulo} of {keyCount} ({pct(c.movedModulo)})" />
		<p class="text-sm" data-testid="verdict">
			{#if c.movedRing < c.movedModulo}
				<span class="font-semibold text-success">The ring moves {c.movedModulo - c.movedRing} keys fewer.</span>
				{#if last === 'add'}Only keys that now belong to {changed} move; all others stay.{:else}Only the keys of {changed} move, to its neighbours on the ring.{/if}
			{:else}
				<span class="font-semibold text-warning">This time the ring moves as many keys as modulo.</span> With one point, {changed} happens to own a large arc. More
				points per server even this out.
			{/if}
			With modulo, a key stays only if hash mod {c.before.length} and hash mod {c.after.length} name the same server.
		</p>
		<div class="overflow-x-auto">
			<table class="w-full text-sm tabular-nums" data-testid="servers">
				<caption class="mb-1 text-left text-muted-foreground">
					Keys per server. A fair share is {(keyCount / c.after.length).toFixed(0)}; the fullest server has {c.imbalance.toFixed(1)} times that.
				</caption>
				<thead class="text-left text-muted-foreground">
					<tr>
						<th class="py-1 pr-2 font-normal">Server</th>
						<th class="py-1 pr-2 text-right font-normal">Ring</th>
						<th class="py-1 pr-2 text-right font-normal">Before</th>
						<th class="py-1 pr-2 text-right font-normal">Now</th>
						<th class="py-1 text-right font-normal">Moved</th>
					</tr>
				</thead>
				<tbody>
					{#each c.rows as r (r.server)}
						<tr class="border-t">
							<td class="py-1 pr-2 font-semibold">
								<span class="mr-1 inline-block size-2.5 rounded-full" style:background={colour(r.server)}></span>{r.server}
								{#if r.server === changed}<span class="font-normal text-muted-foreground">{last === 'add' ? 'new' : 'gone'}</span>{/if}
							</td>
							<td class="py-1 pr-2 text-right">{Math.round(r.share * 100)} %</td>
							<td class="py-1 pr-2 text-right">{r.before}</td>
							<td class="py-1 pr-2 text-right font-semibold">{r.after}</td>
							<td class="py-1 text-right">
								{#if r.movedIn}+{r.movedIn}{/if}{#if r.movedOut}−{r.movedOut}{/if}{#if !r.movedIn && !r.movedOut}0{/if}
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<div class="grid gap-1.5 text-sm">
			<p class="text-muted-foreground">Keys that moved on the ring</p>
			{#if moved.length}
				<ul class="flex flex-wrap gap-1.5" data-testid="moved">
					{#each moved as k (k.key)}
						<li class="rounded-md bg-warning/15 px-1.5 py-0.5 font-mono text-xs">{k.key} {k.from} → {k.to}</li>
					{/each}
				</ul>
			{:else}
				<p>None.</p>
			{/if}
		</div>
	</section>
</div>
