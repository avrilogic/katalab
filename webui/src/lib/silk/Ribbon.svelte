<script lang="ts" module>
	export interface Stop {
		id: string;
		name: string;
		/** How far, in words: "4 of 6". */
		progress: string;
		href: string;
		state: 'done' | 'current' | 'open';
	}
</script>

<script lang="ts">
	import { tick } from 'svelte';
	import { lessons, points, size, threads, veil } from './silk.js';

	// The ribbon with the lessons of a course on it (docu/design.md).
	let { stops, belt, label }: { stops: Stop[]; belt: string; label: string } = $props();

	const least = 42; // px from one point to the next
	let outer = $state(0);
	let frame = $state<HTMLElement>();
	const margin = $derived(outer < 640 ? 40 : 64);
	const width = $derived(Math.max(outer, (stops.length - 1) * least + 2 * margin));
	const cloth = $derived(threads(lessons, width / size.width));
	const pale = $derived(threads(veil, width / size.width, 48));
	const places = $derived(points(lessons, width, stops.length, margin));
	const current = $derived(stops.findIndex((s) => s.state === 'current'));

	let pointed = $state<number>();
	const named = $derived(pointed ?? (current >= 0 ? current : undefined));
	// Names near the edge must not be cut off.
	const nudge = (x: number) => Math.min(Math.max(x, 96), width - 96);

	// A window that is too narrow begins at the current lesson.
	$effect(() => {
		const at = places[Math.max(current, 0)];
		const left = at && width > outer ? at.x - outer / 2 : 0;
		// The ribbon has its width only after this change is on the page.
		void tick().then(() => frame?.scrollTo({ left }));
	});
</script>

<nav aria-label={label} data-belt={belt} bind:this={frame} bind:clientWidth={outer} class="frame relative overflow-x-auto overflow-y-hidden">
	{#if outer}
		<div class="relative" style:width="{width}px" style:height="{size.height}px">
			<svg width={width} height={size.height} fill="none" aria-hidden="true" class="silk absolute inset-0">
				<g class="opacity-20">
					{#each pale as t (t.path)}<path d={t.path} style:--shade={t.shade} />{/each}
				</g>
				{#each cloth as t (t.path)}<path d={t.path} style:--shade={t.shade} />{/each}
			</svg>
			<ol>
				{#each stops as s, i (s.id)}
					{@const p = places[i]!}
					<li>
						<a
							href={s.href}
							aria-label="{s.name}, {s.progress} solved"
							aria-current={s.state === 'current' ? 'step' : undefined}
							class="stop {s.state}"
							style:left="{p.x}px"
							style:top="{p.y}px"
							onpointerenter={() => (pointed = i)}
							onpointerleave={() => (pointed = undefined)}
							onfocus={() => (pointed = i)}
							onblur={() => (pointed = undefined)}
						></a>
					</li>
				{/each}
			</ol>
			{#if named !== undefined && places[named]}
				{@const s = stops[named]!}
				<p
					class="pointer-events-none absolute z-10 -translate-x-1/2 -translate-y-full rounded-lg border border-(--edge) bg-card px-3 py-1 text-sm whitespace-nowrap shadow-md"
					style:left="{nudge(places[named]!.x)}px"
					style:top="{places[named]!.y - 24}px"
					aria-hidden="true"
				>
					<span class="font-semibold">{s.name}</span> <span class="text-muted-foreground">{s.progress}</span>
				</p>
			{/if}
		</div>
	{/if}
</nav>

<style>
	.frame {
		min-height: 320px;
		scrollbar-width: none;
	}
	.stop {
		position: absolute;
		display: grid;
		place-items: center;
		width: 36px;
		height: 44px;
		transform: translate(-50%, -50%);
		border-radius: 12px;
		outline-offset: -2px;
	}
	.stop:focus-visible {
		outline: 2px solid var(--silk-dot);
	}
	/* The ring in the colour of the cloth keeps a point visible where the cloth is thin. */
	.stop::before {
		content: '';
		width: 12px;
		height: 12px;
		border: 2px solid var(--silk-dot);
		border-radius: 50%;
		background: var(--silk-core);
		box-shadow: 0 0 0 3px var(--silk-core);
		transition: transform 0.15s;
	}
	.stop.done::before {
		background: var(--silk-dot);
	}
	.stop.current::before {
		width: 24px;
		height: 24px;
		border-width: 7px;
	}
	.stop:hover::before {
		transform: scale(1.25);
	}
</style>
