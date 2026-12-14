<script lang="ts">
	import type { TutorByteRow, TutorBytes } from '#lib/gen/katalab/v1/tutor_pb.js';

	let { bytes }: { bytes: TutorBytes } = $props();

	/** Neighbours of one field, under which its name stands. */
	function runs(row: TutorByteRow) {
		const list: { of: string; cells: string[]; first: number }[] = [];
		row.cells.forEach((c, i) => {
			const last = list.at(-1);
			if (last && last.of === c.of) last.cells.push(c.text);
			else list.push({ of: c.of, cells: [c.text], first: i });
		});
		return list;
	}
	/** The same field has the same look in every row. */
	const fields = $derived([...new Set(bytes.rows.flatMap((r) => r.cells.map((c) => c.of)).filter(Boolean))]);
	const looks = [
		'bg-primary text-primary-foreground',
		'bg-info/25 text-foreground',
		'bg-warning/25 text-foreground',
		'bg-success/25 text-foreground',
		'bg-chart-1/25 text-foreground'
	];
	const look = (of: string) => (of ? looks[fields.indexOf(of) % looks.length] : 'border border-dashed border-input');
	const nameOf = (run: { of: string; cells: string[] }) => run.of || (run.cells.some(Boolean) ? '' : 'empty');
	const words = (n: number) => `${n} byte${n === 1 ? '' : 's'}`;
</script>

<div class="grid gap-4">
	{#each bytes.rows as row, r (r)}
		<div>
			{#if row.label}<p class="mb-1.5 font-mono text-xs font-semibold">{row.label}</p>{/if}
			<div class="flex flex-wrap gap-x-1 gap-y-2" aria-hidden="true">
				{#each runs(row) as run (run.first)}
					<div class="min-w-0">
						<div class="flex flex-wrap gap-0.5">
							{#each run.cells as text, i (i)}
								<span class="grid h-9 min-w-8 place-items-center rounded px-1 font-mono text-xs font-semibold {look(run.of)}">{text}</span>
							{/each}
						</div>
						<p class="mt-0.5 truncate text-center text-xs text-muted-foreground">{nameOf(run)}</p>
					</div>
				{/each}
			</div>
			<p class="sr-only">
				{runs(row)
					.map((x) => `${nameOf(x) || 'no field'}: ${words(x.cells.length)}${x.cells.some(Boolean) ? `, ${x.cells.filter(Boolean).join(' ')}` : ''}`)
					.join('; ')}
			</p>
		</div>
	{/each}
</div>
{#if bytes.note}<p class="mt-3 border-t pt-3 text-sm">{bytes.note}</p>{/if}
