<script lang="ts">
	import type { TutorFlow } from '#lib/gen/katalab/v1/tutor_pb.js';
	import { layoutOf, type Way } from './flow.js';

	let { flow }: { flow: TutorFlow } = $props();
	const id = $props.id();

	const d = $derived(layoutOf(flow));
	const box = 52; // px
	const gap = 44;
	/** Room for ways back above the first row and below the last one. */
	const edge = $derived(d.ways.some((w) => w.back) ? 20 : 0);
	const height = $derived(d.rows * box + (d.rows - 1) * gap + 2 * edge);
	let width = $state(480);
	/** Room at the side for the ways back. */
	const side = $derived(d.ways.some((w) => w.back) ? 28 : 0);
	const column = $derived((width - side) / d.columns);
	const boxWidth = $derived(Math.min(column - 12, 210));
	const x = (n: number) => d.places[n]!.x * column;
	const rowTop = (r: number) => r * (box + gap) + edge;
	const top = (n: number) => rowTop(d.places[n]!.row);

	function path(w: Way): string {
		if (w.back) {
			// Out at the bottom, around all others, in at the top beside the ways that come down.
			const [a, b] = [x(w.from) + 18, x(w.to) + 18];
			const [under, over] = [top(w.from) + box + 13, top(w.to) - 14];
			const right = width - 8;
			return `M${a} ${top(w.from) + box}V${under}H${right}V${over}H${b}V${top(w.to) - 6}`;
		}
		let line = `M${x(w.from)} ${top(w.from) + box}`;
		let [fromX, fromY] = [x(w.from), top(w.from) + box];
		const bend = (toX: number, toY: number) => {
			const middle = (fromY + toY) / 2;
			line += `C${fromX} ${middle} ${toX} ${middle} ${toX} ${toY}`;
		};
		for (const v of w.via) {
			bend(v.x * column, rowTop(v.row));
			[fromX, fromY] = [v.x * column, rowTop(v.row) + box];
			line += `V${fromY}`;
		}
		bend(x(w.to), top(w.to) - 6);
		return line;
	}
	/** Near the node it leads to, where ways from one choice are apart. */
	const labelAt = (w: Way) => {
		const next = w.via[0] ?? d.places[w.to]!;
		return w.back
			? { x: width - 12, y: (top(w.from) + top(w.to) + box) / 2, anchor: 'end' }
			: { x: x(w.from) * 0.35 + next.x * column * 0.65, y: rowTop(next.row) - gap / 2 + 2, anchor: 'middle' };
	};
</script>

<div bind:clientWidth={width} class="relative w-full" style:height="{height}px" aria-hidden="true">
	<svg class="absolute inset-0 overflow-visible" {width} {height} fill="none">
		<defs>
			<marker id="{id}-tip" viewBox="0 0 8 8" refX="5" refY="4" markerWidth="5" markerHeight="5" orient="auto">
				<path d="M0 0L8 4L0 8Z" class="fill-primary" />
			</marker>
		</defs>
		{#each d.ways as w, i (i)}<path d={path(w)} class="stroke-primary" stroke-width="2" marker-end="url(#{id}-tip)" />{/each}
	</svg>
	{#each d.places as p, n (n)}
		<div
			class="absolute grid place-items-center overflow-hidden px-2 text-center text-xs leading-tight {p.choice
				? 'rounded-full border-2 border-primary bg-card font-semibold'
				: 'rounded-lg bg-muted'}"
			style:left="{x(n) - boxWidth / 2}px"
			style:top="{top(n)}px"
			style:width="{boxWidth}px"
			style:height="{box}px"
		>
			<span class="line-clamp-3 wrap-anywhere">{p.text}</span>
		</div>
	{/each}
	{#each d.ways as w, i (i)}
		{#if w.text}
			{@const at = labelAt(w)}
			<span
				class="absolute max-w-28 truncate rounded bg-card px-1 text-xs font-medium {at.anchor === 'end' ? '-translate-x-full' : '-translate-x-1/2'} -translate-y-1/2"
				style:left="{at.x}px"
				style:top="{at.y}px">{w.text}</span
			>
		{/if}
	{/each}
</div>
<ul class="sr-only">
	{#each flow.edges as e, i (i)}
		<li>{flow.nodes[e.from]?.text} {e.text ? `, ${e.text}: ` : ' → '} {flow.nodes[e.to]?.text}</li>
	{/each}
</ul>
