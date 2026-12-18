<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import { boards, layoutOf, orders, paddingSays, rowsOf, rustSays } from '#lib/explain/memory.js';
	import { example } from '#lib/explain/examples.js';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';

	const order = $derived(chosen(orders, 'order'));
	const board = $derived(chosen(boards, 'machine'));
	const layout = $derived(layoutOf(order.id, board.id));
	const rows = $derived(rowsOf(layout));
	const empty = $derived(layout.size - layout.fields.reduce((sum, f) => sum + f.size, 0));
	// Each field keeps its colour, wherever it lies.
	const belts: Record<string, string> = { kind: 'orange', value: 'blue', flag: 'green', count: 'brown' };
</script>

<Explainer id="padding">
	<div class="flex flex-wrap gap-x-8 gap-y-3">
		<Choice label="Order of the fields" options={orders} value={order.id} onchoose={(id) => choose({ order: id })} />
		<Choice label="Machine" options={boards} value={board.id} onchoose={(id) => choose({ machine: id })} />
	</div>

	<div class="mt-4 grid grid-cols-[minmax(0,1fr)] gap-4 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
		<section class="surface flex flex-col gap-4 p-4 sm:p-5">
			<h2 class="text-lg font-semibold">You write</h2>
			<Code source={example(`padding.${order.id}.c`)} />
			<p class="border-t pt-4 text-lg leading-relaxed" aria-live="polite" data-testid="says">{paddingSays[order.id][board.id]}</p>
		</section>

		<section class="surface-solid p-4 sm:p-5">
			<div class="mb-4 flex flex-wrap items-baseline justify-between gap-x-4">
				<h2 class="text-lg font-semibold">In memory</h2>
				<p class="text-2xl font-semibold" data-testid="size">{layout.size} bytes{empty ? `, ${empty} of them empty` : ''}</p>
			</div>
			<!-- Always three rows high, so that the page does not jump. -->
			<div class="grid min-h-46 content-start gap-2" aria-hidden="true">
				{#each rows as row, r (r)}
					<div class="flex items-center gap-2 sm:gap-3">
						<span class="w-6 text-right font-mono text-sm text-muted-foreground">{r * 8}</span>
						<div class="grid flex-1 grid-cols-8 gap-1">
							{#each row as p (p.at)}
								<span
									data-belt={p.name ? belts[p.name] : undefined}
									style:grid-column="span {p.span}"
									class="grid h-14 place-items-center overflow-hidden rounded-lg font-mono text-xs font-semibold sm:text-sm {p.name
										? 'bg-(--silk-core) text-(--silk-dot)'
										: 'border-2 border-dashed border-input text-muted-foreground'}"
									>{p.name ? (p.rest ? '…' : p.name) : p.span > 1 ? 'empty' : ''}</span
								>
							{/each}
						</div>
					</div>
				{/each}
			</div>
			<table class="mt-4 w-full text-left text-sm">
				<thead class="text-muted-foreground">
					<tr>
						<th class="py-1 font-semibold">Field</th>
						<th class="font-semibold">Begins at</th>
						<th class="font-semibold">Wants a multiple of</th>
					</tr>
				</thead>
				<tbody>
					{#each layout.fields as f (f.name)}
						<tr class="border-t">
							<th class="py-1.5 font-mono font-semibold">{f.name}</th>
							<td class="tabular-nums">{f.at}</td>
							<td class="tabular-nums {f.at % f.align ? 'font-semibold text-destructive' : ''}"
								>{f.align}{f.at % f.align ? ', not met' : ''}</td
							>
						</tr>
					{/each}
				</tbody>
			</table>
		</section>
	</div>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">Why does a field want a place at all?</h2>
		<div class="grid max-w-5xl gap-x-10 gap-y-3 md:grid-cols-2">
			<p>
				A processor fetches memory in pieces: 4 or 8 bytes for a register, often 64 for its cache. A number that lies across the border of two
				pieces can need two accesses. On x86 that is a little slower, on some other processors the program stops, and atomic accesses rely on a
				number lying right.
			</p>
			<p>
				It adds up with many of them. A million of these structs on 64-bit Linux take 24 MB as they came to mind and 16 MB with the biggest
				field first. So more of them fit into the cache, which a loop over all of them can feel.
			</p>
		</div>
		<h2 class="mt-8 mb-2 text-xl font-semibold">And in Rust?</h2>
		<div class="grid max-w-5xl items-start gap-x-10 gap-y-3 md:grid-cols-2">
			<p>
				C has to keep the fields in the order you wrote. Rust may choose it, and does: the same struct, written as it came to mind, is small
				without your help. With <code class="font-mono text-sm">#[repr(C)]</code> it keeps to the rules of C, which you need when both languages
				share it.
			</p>
			<pre class="rounded-lg border bg-card p-3 font-mono text-sm" aria-label="Output of the Rust program">{rustSays}</pre>
		</div>
	{/snippet}
</Explainer>
