<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import type { TutorDiagram } from '#lib/gen/katalab/v1/tutor_pb.js';
	import { differ, kindName, noDifference, readDesign, type Diagram, type Kind } from './work.js';

	// A diagram the tutor suggests, as a difference to the learner's; they take
	// it over or not (spec 010, story 4.4).
	let { suggested, current, ontake }: { suggested: TutorDiagram; current: Diagram; ontake: (d: Diagram) => void } = $props();
	// Through the same reader as a saved design, so that nothing odd gets in.
	const after = $derived(
		readDesign(
			JSON.stringify({
				diagram: {
					boxes: suggested.boxes.map((b) => ({ id: b.id, kind: b.kind as Kind, label: b.label, db: b.db, x: b.x, y: b.y, capacity: b.capacity, latency: b.latency })),
					arrows: suggested.arrows.map((a) => ({ from: a.from, to: a.to, label: a.label }))
				}
			})
		).diagram
	);
	const d = $derived(differ(current, after));
	const name = (id: string, list: Diagram) => {
		const b = list.boxes.find((x) => x.id === id);
		return b ? b.label || kindName(b.kind) : id;
	};
	/** The learner's diagram before taking it over, to go back to. */
	let before = $state.raw<Diagram>();
</script>

<div class="mt-3 grid gap-2 rounded-lg border p-3 text-sm" data-testid="diagram-change">
	<p class="font-semibold">A changed diagram</p>
	{#if noDifference(d) && !before}
		<p class="text-muted-foreground">It is the same as yours.</p>
	{:else}
		<ul class="grid gap-0.5">
			{#each d.added as b (b.id)}<li class="text-success">+ box "{b.label || kindName(b.kind)}" ({kindName(b.kind)})</li>{/each}
			{#each d.changed as c (c.after.id)}<li class="text-warning">~ "{c.before.label}" becomes "{c.after.label}" ({kindName(c.after.kind)})</li>{/each}
			{#each d.removed as b (b.id)}<li class="text-destructive">− box "{b.label || kindName(b.kind)}"</li>{/each}
			{#each d.addedArrows as a (`${a.from}>${a.to}`)}<li class="text-success">+ arrow "{name(a.from, after)}" → "{name(a.to, after)}"{a.label ? `: ${a.label}` : ''}</li>{/each}
			{#each d.removedArrows as a (`${a.from}>${a.to}`)}<li class="text-destructive">− arrow "{name(a.from, current)}" → "{name(a.to, current)}"</li>{/each}
		</ul>
		<div>
			{#if before}
				<Button
					size="sm"
					variant="outline"
					onclick={() => {
						ontake(before!);
						before = undefined;
					}}>Undo</Button
				>
			{:else}
				<Button
					size="sm"
					onclick={() => {
						before = current;
						ontake(after);
					}}>Take it over</Button
				>
			{/if}
		</div>
	{/if}
</div>
