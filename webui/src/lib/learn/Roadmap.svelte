<script lang="ts">
	// The patterns of a problems course as a calm graph (spec 009, story 4).
	import type { Lesson } from './learn.svelte.js';
	import { box, roadmap, type PatternState } from './roadmap.js';

	let { lessons, selected, onselect }: { lessons: Lesson[]; selected: string; onselect: (id: string) => void } = $props();
	const map = $derived(roadmap(lessons));
	const words: Record<PatternState, string> = { done: 'finished', next: 'next', started: 'started', open: 'open' };
	const ring = 2 * Math.PI * 9;
</script>

<div class="overflow-x-auto" data-testid="roadmap">
	<svg
		viewBox="-4 -4 {map.width + 8} {map.height + 8}"
		width={map.width + 8}
		class="mx-auto block max-w-none"
		role="group"
		aria-label="Roadmap of the patterns"
	>
		{#each map.edges as [a, b] (a.lesson.id + b.lesson.id)}
			<path
				d="M {a.x + box.width / 2} {a.y + box.height} C {a.x + box.width / 2} {a.y + box.height + box.gapY / 2}, {b.x + box.width / 2} {b.y -
					box.gapY / 2}, {b.x + box.width / 2} {b.y}"
				class="fill-none stroke-border"
				stroke-width="1.5"
			/>
		{/each}
		{#each map.nodes as n (n.lesson.id)}
			{@const total = n.lesson.exercises.length}
			<a
				href="?pattern={n.lesson.id}"
				onclick={(e) => {
					e.preventDefault();
					onselect(n.lesson.id);
				}}
				aria-current={selected === n.lesson.id ? 'true' : undefined}
				data-state={n.state}
			>
				<rect
					x={n.x}
					y={n.y}
					width={box.width}
					height={box.height}
					rx="14"
					class={[
						'stroke-[1.5]',
						n.state === 'done' ? 'fill-success/10 stroke-success' : n.state === 'next' ? 'fill-card stroke-primary' : 'fill-card stroke-border',
						selected === n.lesson.id && 'stroke-[3]'
					]}
					style:filter={n.state === 'next' ? 'drop-shadow(0 0 8px color-mix(in oklab, var(--primary) 35%, transparent))' : undefined}
				/>
				<circle cx={n.x + 24} cy={n.y + box.height / 2} r="9" class="fill-none stroke-muted" stroke-width="3" />
				<circle
					cx={n.x + 24}
					cy={n.y + box.height / 2}
					r="9"
					class="fill-none {n.state === 'done' ? 'stroke-success' : 'stroke-primary'}"
					stroke-width="3"
					stroke-dasharray="{(ring * n.solved) / Math.max(total, 1)} {ring}"
					transform="rotate(-90 {n.x + 24} {n.y + box.height / 2})"
				/>
				<text x={n.x + 42} y={n.y + box.height / 2 - 4} class="fill-foreground text-[12px] font-semibold">{n.lesson.name}</text>
				<text x={n.x + 42} y={n.y + box.height / 2 + 13} class="fill-muted-foreground text-[11px]">{n.solved} of {total} · {words[n.state]}</text>
			</a>
		{/each}
	</svg>
</div>
