<script lang="ts" generics="T extends { id: string; name: string; note?: string }">
	import { noFill } from '#lib/no-fill.js';

	// The one control of the explainers: pick one of a few. Radio buttons, so
	// that the arrow keys work.
	let { label, options, value, onchoose }: { label: string; options: readonly T[]; value: string; onchoose: (id: string) => void } =
		$props();
	const name = $props.id();
</script>

<fieldset>
	<legend class="mb-1.5 text-sm text-muted-foreground">{label}</legend>
	<div class="flex flex-wrap gap-1.5">
		{#each options as o (o.id)}
			<label
				class="flex min-h-10 cursor-pointer items-center gap-2 rounded-xl border bg-card px-3.5 py-1.5 text-sm font-semibold transition-colors hover:border-ring has-checked:border-primary has-checked:bg-primary has-checked:text-primary-foreground has-focus-visible:ring-3 has-focus-visible:ring-ring/60"
			>
				<input
					type="radio"
					{name}
					value={o.id}
					checked={o.id === value}
					onchange={() => onchoose(o.id)}
					class="sr-only"
					{...noFill({ type: 'radio' })}
				/>
				{o.name}
				{#if o.note}<span class="font-normal">{o.note}</span>{/if}
			</label>
		{/each}
	</div>
</fieldset>
