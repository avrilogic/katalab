<script lang="ts">
	import { heapCode, heapSteps, parseValues } from '#lib/explain/algorithms.js';
	import Code from '#lib/explain/Code.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import Formula from '#lib/math/Formula.svelte';
	import { choose, chosenNumber, chosenText } from '#lib/explain/state.svelte.js';
	import Steps from '#lib/explain/Steps.svelte';
	import ValuesField from '#lib/explain/ValuesField.svelte';

	const parseList = (t: string) => parseValues(t, 10);
	const valuesText = $derived(parseList(chosenText('values', '')) ? chosenText('values', '') : '7, 3, 9, 1, 6, 4, 8');
	const steps = $derived(heapSteps(parseList(valuesText)!));
	const at = $derived(Math.min(chosenNumber('step', 9999, 0), steps.length - 1));
	const s = $derived(steps[at]!);

	// Place i of the list as a node of the tree: its level and its place in it.
	const width = 360;
	const node = (i: number) => {
		const level = Math.floor(Math.log2(i + 1));
		const first = 2 ** level - 1;
		return { x: ((i - first + 0.5) / 2 ** level) * width, y: 26 + level * 58 };
	};
</script>

<Explainer id="heap">
	<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
		<section class="surface-solid grid gap-5 p-4 sm:p-6">
			<ValuesField
				label="Values, pushed one after the other, then all popped"
				value={valuesText}
				parse={parseList}
				onvalid={(t) => choose({ values: t })}
				hint="Up to 10 whole numbers from -99 to 99."
			/>
			<div data-belt="blue">
				<svg viewBox="0 0 {width} 236" class="mx-auto block w-full max-w-lg" role="img" aria-label="The heap as a tree: {s.heap.join(', ') || 'empty'}">
					{#each s.heap as _, i (i)}
						{#if i > 0}
							{@const a = node(Math.floor((i - 1) / 2))}
							{@const b = node(i)}
							<line x1={a.x} y1={a.y} x2={b.x} y2={b.y} class="stroke-border" stroke-width="2" />
						{/if}
					{/each}
					{#each s.heap as v, i (i)}
						{@const p = node(i)}
						{@const marked = s.marked.includes(i)}
						<circle cx={p.x} cy={p.y} r="19" style:fill={marked ? 'var(--silk-core)' : 'var(--card)'} style:stroke="var(--silk-mid)" stroke-width="2.5" />
						<text
							x={p.x}
							y={p.y + 5}
							text-anchor="middle"
							class="font-mono text-[15px] font-semibold"
							style:fill={marked ? 'var(--silk-dot)' : 'var(--foreground)'}>{v}</text
						>
					{/each}
				</svg>
				<p class="mt-2 mb-1 text-sm text-muted-foreground">The same heap as the list it really is</p>
				<ol class="flex flex-wrap gap-1.5" aria-label="The heap as a list">
					{#each s.heap as v, i (i)}
						<li class="grid w-10 justify-items-center gap-0.5">
							<span
								class="grid h-10 w-full place-items-center rounded-lg font-mono font-semibold {s.marked.includes(i)
									? 'bg-(--silk-core) text-(--silk-dot)'
									: 'border bg-card'}"
								data-testid="heap">{v}</span
							>
							<span class="text-xs text-muted-foreground tabular-nums">{i}</span>
						</li>
					{:else}
						<li class="text-sm text-muted-foreground">empty</li>
					{/each}
				</ol>
			</div>
			<p class="text-sm text-muted-foreground">
				Came out: <span class="font-mono font-semibold text-foreground" data-testid="out">{s.out.join(', ') || '–'}</span>
			</p>
			<Steps count={steps.length} step={at} onstep={(n) => choose({ step: String(n) })} says={s.says} />
		</section>
		<section class="surface p-4">
			<h2 class="mb-2 text-sm font-semibold text-muted-foreground">In Python</h2>
			<Code source={heapCode} current={s.line} />
		</section>
	</div>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">Why a heap and not a sorted list?</h2>
		<p class="max-w-3xl">
			A heap promises only one thing: no parent is larger than its children. That is enough to keep the smallest on top, and it is cheap to repair:
			a new value climbs at most the height of the tree, <Formula tex="\log n" /> steps, and so does the value that sinks after a pop. A sorted list would have to
			move up to n values for every insert. Use a heap when you keep taking the smallest (or largest) while new values arrive: the k largest of
			a stream, the next event in time, the nearest unvisited node of Dijkstra. Python's <code class="font-mono text-sm">heapq</code>, Rust's
			<code class="font-mono text-sm">BinaryHeap</code>, Go's <code class="font-mono text-sm">container/heap</code> and C++'s
			<code class="font-mono text-sm">priority_queue</code> are exactly this list.
		</p>
	{/snippet}
</Explainer>
