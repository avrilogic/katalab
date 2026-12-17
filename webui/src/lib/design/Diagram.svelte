<script lang="ts">
	import Link from '@lucide/svelte/icons/link';
	import Plus from '@lucide/svelte/icons/plus';
	import Trash from '@lucide/svelte/icons/trash-2';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { noFill } from '#lib/no-fill.js';
	import KindIcon from './KindIcon.svelte';
	import {
		addBox,
		box,
		canvas,
		changeBox,
		connect,
		curve,
		databases,
		describe,
		disconnect,
		kindName,
		kinds,
		moveBox,
		relabel,
		removeBox,
		type Diagram,
		type Kind
	} from './work.js';

	// The diagram of a design task (spec 010, story 3): boxes of a fixed
	// palette and arrows, drawn by these components only. Mouse and touch drag
	// boxes and pull arrows from a box's handle; the keyboard reaches every box
	// and moves it; the panel edits everything.
	let {
		diagram,
		onchange,
		maxBoxes = 30,
		maxArrows = 50,
		readonly = false,
		label = 'Diagram'
	}: { diagram: Diagram; onchange?: (d: Diagram) => void; maxBoxes?: number; maxArrows?: number; readonly?: boolean; label?: string } = $props();

	let svg = $state<SVGSVGElement>();
	let selected = $state('');
	const chosen = $derived(diagram.boxes.find((b) => b.id === selected));
	/** A box being dragged, or an arrow being pulled. */
	let drag = $state<{ id: string; dx: number; dy: number; x: number; y: number; moved: boolean }>();
	let pull = $state<{ from: string; x: number; y: number }>();
	let target = $state('');
	let arrowLabel = $state('');
	const id = $props.id();
	const describedBy = `${id}-text`;
	const full = $derived(diagram.boxes.length >= maxBoxes);
	const fullArrows = $derived(diagram.arrows.length >= maxArrows);

	const change = (d: Diagram) => onchange?.(d);
	const shown = $derived(drag?.moved ? moveBox(diagram, drag.id, drag.x, drag.y) : diagram);
	const nameOf = (b: { label: string; kind: string }) => b.label || kindName(b.kind);
	/** What fits on a box. */
	const visible = (b: { label: string; kind: string }) => nameOf(b).slice(0, 16);
	const dbName = (id: string) => databases.find((d) => d.id === id)?.name ?? id;

	function point(e: PointerEvent) {
		const m = svg!.getScreenCTM()!.inverse();
		const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(m);
		return { x: p.x, y: p.y };
	}
	function down(e: PointerEvent, boxId: string) {
		if (readonly || e.button !== 0) return;
		const b = diagram.boxes.find((x) => x.id === boxId)!;
		const p = point(e);
		(e.currentTarget as Element).setPointerCapture(e.pointerId);
		drag = { id: boxId, dx: p.x - b.x, dy: p.y - b.y, x: b.x, y: b.y, moved: false };
		selected = boxId;
	}
	function startPull(e: PointerEvent, from: string) {
		if (readonly || e.button !== 0 || fullArrows) return;
		e.stopPropagation();
		(e.currentTarget as Element).setPointerCapture(e.pointerId);
		pull = { from, ...point(e) };
	}
	function move(e: PointerEvent) {
		if (drag) {
			const p = point(e);
			drag = { ...drag, x: p.x - drag.dx, y: p.y - drag.dy, moved: drag.moved || Math.hypot(p.x - drag.dx - drag.x, p.y - drag.dy - drag.y) > 3 };
		} else if (pull) pull = { ...pull, ...point(e) };
	}
	function up() {
		if (drag?.moved) change(moveBox(diagram, drag.id, drag.x, drag.y));
		drag = undefined;
		if (pull) {
			const at = diagram.boxes.find((b) => pull!.x >= b.x && pull!.x <= b.x + box.width && pull!.y >= b.y && pull!.y <= b.y + box.height);
			if (at) change(connect(diagram, pull.from, at.id));
			pull = undefined;
		}
	}
	function key(e: KeyboardEvent, boxId: string) {
		if (readonly) return;
		const b = diagram.boxes.find((x) => x.id === boxId)!;
		const step = e.shiftKey ? 50 : 10;
		const by: Record<string, [number, number]> = { ArrowLeft: [-step, 0], ArrowRight: [step, 0], ArrowUp: [0, -step], ArrowDown: [0, step] };
		if (by[e.key]) {
			e.preventDefault();
			change(moveBox(diagram, boxId, b.x + by[e.key]![0], b.y + by[e.key]![1]));
		} else if (e.key === 'Delete' || e.key === 'Backspace') {
			e.preventDefault();
			remove(boxId);
		} else if (e.key === 'Escape') {
			selected = '';
		} else if (e.key === 'Enter' || e.key === ' ') {
			e.preventDefault();
			selected = boxId;
			requestAnimationFrame(() => document.getElementById(`${id}-label`)?.focus());
		}
	}
	function add(kind: Kind) {
		const next = addBox(diagram, kind);
		change(next);
		selected = next.boxes.at(-1)!.id;
	}
	function remove(boxId: string) {
		change(removeBox(diagram, boxId));
		if (selected === boxId) selected = '';
	}
	function addArrow() {
		if (!chosen || !target) return;
		change(connect(diagram, chosen.id, target, arrowLabel.trim()));
		target = '';
		arrowLabel = '';
	}
	const number = (v: string) => {
		const n = Number(v);
		return Number.isFinite(n) && n > 0 ? Math.round(n) : 0;
	};
</script>

<div class="grid gap-3" data-testid="diagram">
	<!-- On a phone the canvas keeps a readable size and scrolls sideways. -->
	<div class="relative overflow-x-auto rounded-xl border bg-card">
		<svg
			bind:this={svg}
			viewBox="0 0 {canvas.width} {canvas.height}"
			class="block w-full min-w-[600px] select-none"
			role="group"
			aria-label={label}
			aria-describedby={describedBy}
			onpointermove={move}
			onpointerup={up}
			onpointercancel={up}
		>
			<defs>
				<pattern id="{id}-dots" width="20" height="20" patternUnits="userSpaceOnUse">
					<circle cx="1" cy="1" r="1" class="fill-muted-foreground/25" />
				</pattern>
				<marker id="{id}-head" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
					<path d="M0 0 L10 5 L0 10 z" class="fill-muted-foreground" />
				</marker>
			</defs>
			<!-- svelte-ignore a11y_no_static_element_interactions (a click beside the boxes; Escape does the same by keyboard) -->
			<rect width={canvas.width} height={canvas.height} fill="url(#{id}-dots)" onpointerdown={() => (selected = '')} />
			{#each shown.arrows as a (`${a.from}>${a.to}`)}
				{@const from = shown.boxes.find((b) => b.id === a.from)}
				{@const to = shown.boxes.find((b) => b.id === a.to)}
				{#if from && to}
					{@const c = curve(from, to)}
					<g data-testid="arrow" aria-hidden="true">
						<path d={c.path} fill="none" class="stroke-muted-foreground" stroke-width="2" marker-end="url(#{id}-head)" />
						{#if a.label}
							<text x={c.mid.x} y={c.mid.y - 6} text-anchor="middle" class="fill-foreground text-[13px]" paint-order="stroke" stroke="var(--card)" stroke-width="4"
								>{a.label}</text
							>
						{/if}
					</g>
				{/if}
			{/each}
			{#if pull}
				{@const from = shown.boxes.find((b) => b.id === pull!.from)}
				{#if from}
					<line x1={from.x + box.width} y1={from.y + box.height / 2} x2={pull.x} y2={pull.y} class="stroke-primary" stroke-width="2" stroke-dasharray="6 4" />
				{/if}
			{/if}
			{#each shown.boxes as b (b.id)}
				<!-- svelte-ignore a11y_no_noninteractive_tabindex (a button unless the diagram is only shown) -->
				<g
					transform="translate({b.x} {b.y})"
					class="cursor-grab touch-none outline-none focus-visible:[&>rect]:stroke-ring {selected === b.id ? '[&>rect]:stroke-primary' : ''}"
					role={readonly ? 'img' : 'button'}
					tabindex={readonly ? -1 : 0}
					aria-label="{visible(b)}{b.db ? ` ${dbName(b.db)}` : ''}, {kindName(b.kind)}{readonly ? '' : '. Arrow keys move it, Delete removes it, Enter edits it.'}"
					aria-pressed={readonly ? undefined : selected === b.id}
					data-testid="box"
					data-kind={b.kind}
					onpointerdown={(e) => down(e, b.id)}
					onkeydown={(e) => key(e, b.id)}
					onfocus={() => (selected = b.id)}
				>
					<rect width={box.width} height={box.height} rx="14" class="fill-background stroke-border" stroke-width="2" />
					<KindIcon kind={b.kind} x={12} y={18} size={24} class="text-primary" />
					<!-- One text, so that what is seen is where the name begins (WCAG 2.5.3). -->
					<text x="44" y={b.db ? 28 : 35} class="fill-foreground text-[14px] font-semibold"
						>{visible(b)}{#if b.db}<tspan x="44" dy="17" class="fill-muted-foreground text-[11px] font-normal">{` ${dbName(b.db)}`}</tspan>{/if}</text
					>
					{#if !readonly && !fullArrows}
						<!-- svelte-ignore a11y_no_static_element_interactions (pulling an arrow by pointer; the panel adds arrows by keyboard) -->
						<circle
							cx={box.width}
							cy={box.height / 2}
							r="8"
							class="cursor-crosshair touch-none fill-primary stroke-background"
							stroke-width="2"
							onpointerdown={(e) => startPull(e, b.id)}
							data-testid="handle"
							aria-hidden="true"
						/>
					{/if}
				</g>
			{/each}
		</svg>
		{#if !diagram.boxes.length}
			<p class="pointer-events-none absolute inset-0 grid place-content-center p-6 text-center text-sm text-muted-foreground">
				{readonly ? 'Nothing drawn.' : 'Add building blocks from the palette, then pull arrows from the dot on a box to another box.'}
			</p>
		{/if}
	</div>

	<details class="text-sm">
		<summary class="cursor-pointer text-muted-foreground">The diagram as text</summary>
		<ul id={describedBy} class="mt-2 grid gap-0.5" data-testid="diagram-text">
			{#each describe(diagram) as line, i (i)}<li>{line}</li>{/each}
		</ul>
	</details>

	{#if !readonly}
		<section class="grid gap-2" aria-label="Palette">
			<p class="text-xs text-muted-foreground">
				Add a building block ({diagram.boxes.length} of {maxBoxes} boxes, {diagram.arrows.length} of {maxArrows} arrows). Pull an arrow from the dot on a box to another box.
			</p>
			<div class="flex flex-wrap gap-1.5">
				{#each kinds as k (k.id)}
					<Button variant="outline" size="sm" disabled={full} onclick={() => add(k.id)} data-testid="add-{k.id}"
						><KindIcon kind={k.id} class="size-4" /> {k.name}</Button
					>
				{/each}
			</div>
		</section>

		{#if chosen}
			{@const outgoing = diagram.arrows.map((a, i) => ({ a, i })).filter(({ a }) => a.from === chosen.id || a.to === chosen.id)}
			<section class="surface-solid grid gap-3 p-3" aria-label="The selected box" data-testid="box-panel">
				<div class="flex flex-wrap items-end gap-2">
					<label class="grid min-w-40 grow gap-1 text-xs">
						<span class="text-muted-foreground">Label</span>
						<Input
							id="{id}-label"
							value={chosen.label}
							maxlength={40}
							oninput={(e) => change(changeBox(diagram, chosen.id, { label: e.currentTarget.value }))}
							{...noFill()}
						/>
					</label>
					<label class="grid gap-1 text-xs">
						<span class="text-muted-foreground">Kind</span>
						<select
							class="h-9 rounded-md border bg-background px-2 text-sm"
							value={chosen.kind}
							{...noFill()}
							onchange={(e) => change(changeBox(diagram, chosen.id, { kind: e.currentTarget.value as Kind }))}
						>
							{#each kinds as k (k.id)}<option value={k.id}>{k.name}</option>{/each}
						</select>
					</label>
					{#if chosen.kind === 'database'}
						<label class="grid gap-1 text-xs">
							<span class="text-muted-foreground">Kind of database</span>
							<select
								class="h-9 rounded-md border bg-background px-2 text-sm"
								value={chosen.db ?? ''}
								{...noFill()}
								onchange={(e) => change(changeBox(diagram, chosen.id, { db: e.currentTarget.value }))}
							>
								{#each databases as d (d.id)}<option value={d.id}>{d.name}</option>{/each}
							</select>
						</label>
					{/if}
				</div>
				<div class="flex flex-wrap items-end gap-2">
					<label class="grid w-36 gap-1 text-xs">
						<span class="text-muted-foreground">Requests a second</span>
						<Input
							type="number"
							min={0}
							value={chosen.capacity ?? ''}
							oninput={(e) => change(changeBox(diagram, chosen.id, { capacity: number(e.currentTarget.value) }))}
							{...noFill({ type: 'number' })}
						/>
					</label>
					<label class="grid w-28 gap-1 text-xs">
						<span class="text-muted-foreground">Latency, ms</span>
						<Input
							type="number"
							min={0}
							value={chosen.latency ?? ''}
							oninput={(e) => change(changeBox(diagram, chosen.id, { latency: number(e.currentTarget.value) }))}
							{...noFill({ type: 'number' })}
						/>
					</label>
					<Button variant="outline" size="sm" class="ml-auto" onclick={() => remove(chosen.id)}><Trash /> Remove box</Button>
				</div>
				<div class="flex flex-wrap items-end gap-2 border-t pt-3">
					<label class="grid gap-1 text-xs">
						<span class="text-muted-foreground">Arrow to</span>
						<select class="h-9 rounded-md border bg-background px-2 text-sm" bind:value={target} {...noFill()}>
							<option value="">choose a box</option>
							{#each diagram.boxes.filter((b) => b.id !== chosen.id) as b (b.id)}<option value={b.id}>{nameOf(b)}</option>{/each}
						</select>
					</label>
					<label class="grid min-w-32 grow gap-1 text-xs">
						<span class="text-muted-foreground">Arrow label</span>
						<Input bind:value={arrowLabel} maxlength={40} placeholder="for example: reads" {...noFill()} />
					</label>
					<Button size="sm" disabled={!target || fullArrows} onclick={addArrow}><Link /> Add arrow</Button>
				</div>
				{#if outgoing.length}
					<ul class="grid gap-1.5" aria-label="Arrows of this box">
						{#each outgoing as { a, i } (`${a.from}>${a.to}`)}
							{@const from = diagram.boxes.find((b) => b.id === a.from)!}
							{@const to = diagram.boxes.find((b) => b.id === a.to)!}
							<li class="flex flex-wrap items-center gap-2 text-sm">
								<span class="min-w-0 truncate">{nameOf(from)} → {nameOf(to)}</span>
								<Input
									class="h-8 w-40"
									value={a.label ?? ''}
									maxlength={40}
									aria-label="Label of the arrow from {nameOf(from)} to {nameOf(to)}"
									oninput={(e) => change(relabel(diagram, i, e.currentTarget.value))}
									{...noFill()}
								/>
								<Button variant="ghost" size="icon-sm" aria-label="Remove the arrow from {nameOf(from)} to {nameOf(to)}" onclick={() => change(disconnect(diagram, i))}
									><Trash /></Button
								>
							</li>
						{/each}
					</ul>
				{/if}
			</section>
		{:else if diagram.boxes.length}
			<p class="text-xs text-muted-foreground"><Plus class="inline size-3" /> Select a box, or Tab to it, to label it, connect it or remove it.</p>
		{/if}
	{/if}
</div>
