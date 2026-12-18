<script lang="ts">
	import { cellName, firstWalls, graphCode, graphSearch, maze, searches } from '#lib/explain/algorithms.js';
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import Formula from '#lib/math/Formula.svelte';
	import { choose, chosen, chosenNumber, chosenText } from '#lib/explain/state.svelte.js';
	import Steps from '#lib/explain/Steps.svelte';

	const total = maze.rows * maze.cols;
	const search = $derived(chosen(searches, 'algorithm'));
	const walls = $derived(
		chosenText('walls', firstWalls.join('.'))
			.split('.')
			.filter((w) => /^\d{1,2}$/.test(w))
			.map(Number)
			.filter((w) => w > 0 && w < total - 1)
	);
	const steps = $derived(graphSearch(search.id, walls));
	const at = $derived(Math.min(chosenNumber('step', 9999, 0), steps.length - 1));
	const s = $derived(steps[at]!);
	const toggle = (cell: number) => {
		const next = walls.includes(cell) ? walls.filter((w) => w !== cell) : [...walls, cell];
		choose({ walls: next.sort((a, b) => a - b).join('.') });
	};
</script>

<Explainer id="graph-search">
	<Choice label="Search" options={searches} value={search.id} onchoose={(id) => choose({ algorithm: id, step: '0' })} />
	<div class="mt-4 grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
		<section class="surface-solid grid gap-5 p-4 sm:p-6">
			<p class="text-sm text-muted-foreground">
				From A1 at the top left to {cellName(total - 1)} at the bottom right. Click a cell to build or remove a wall. The numbers say in which order
				the cells were reached.
			</p>
			<div class="grid max-w-xl gap-1" style:grid-template-columns="repeat({maze.cols}, minmax(0, 1fr))" role="group" aria-label="The maze" data-belt="green">
				{#each { length: total } as _, cell (cell)}
					{@const wall = walls.includes(cell)}
					{@const reached = s.order[cell]! >= 0}
					{@const onPath = s.path.includes(cell)}
					{@const waits = s.waiting.includes(cell)}
					<button
						type="button"
						onclick={() => toggle(cell)}
						disabled={cell === 0 || cell === total - 1}
						aria-pressed={wall}
						aria-label="{cellName(cell)}{cell === 0 ? ', start' : cell === total - 1 ? ', goal' : ''}{wall
							? ', wall'
							: reached && cell !== 0 && cell !== total - 1
								? `, reached as number ${s.order[cell]}`
								: ''}"
						class="grid aspect-square cursor-pointer place-items-center rounded-lg text-xs font-semibold tabular-nums outline-none focus-visible:ring-3 focus-visible:ring-ring/60 disabled:cursor-default sm:text-sm {wall
							? 'bg-foreground/80'
							: onPath
								? 'bg-primary text-primary-foreground'
								: cell === s.cell
									? 'bg-(--silk-core) text-(--silk-dot)'
									: waits
										? 'border-2 border-(--silk-core) bg-card'
										: reached
											? 'bg-(--silk-mid)/35'
											: 'border bg-card'}"
						data-testid={onPath ? 'path' : undefined}
						>{cell === 0 ? 'start' : cell === total - 1 ? 'goal' : !wall && reached ? s.order[cell] : ''}</button
					>
				{/each}
			</div>
			<div>
				<p class="text-sm text-muted-foreground">Waiting in the {search.id === 'bfs' ? 'queue, next first' : 'stack, top first'}</p>
				<p class="mt-1 min-h-7 font-mono font-semibold" data-testid="waiting">{s.waiting.map(cellName).join(' ') || '–'}</p>
			</div>
			<Steps count={steps.length} step={at} onstep={(n) => choose({ step: String(n) })} says={s.says} />
		</section>
		<section class="surface p-4">
			<h2 class="mb-2 text-sm font-semibold text-muted-foreground">In Python</h2>
			<Code source={graphCode[search.id]} current={s.line} />
		</section>
	</div>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">One letter of difference</h2>
		<p class="max-w-3xl">
			The two programs differ in one line: <code class="font-mono text-sm">popleft</code> takes the oldest waiting cell,
			<code class="font-mono text-sm">pop</code> the newest. The queue spreads out in rings, all cells one step away, then all two steps away, so
			the first time it reaches the goal it has a shortest way. The stack runs down one corridor until it ends, which is what you want to find
			every region of a map or to try all choices, but not for distances. Both look at every cell and every edge at most once: <Formula tex="O(\text&#123;cells&#125; + \text&#123;edges&#125;)" />.
			Mark a cell when it enters the waiting line, not when it leaves, or it may wait many times.
		</p>
	{/snippet}
</Explainer>
