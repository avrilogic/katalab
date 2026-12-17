<script lang="ts">
	// A bar with a number: how full something is. Over the limit it turns red.
	let {
		label,
		value,
		max,
		unit = '',
		limit = Infinity,
		text
	}: { label: string; value: number; max: number; unit?: string; limit?: number; text?: string } = $props();
	const over = $derived(value > limit);
	const share = $derived(Math.max(0, Math.min(1, max > 0 ? value / max : 0)));
</script>

<div class="grid gap-1" data-testid="meter" data-over={over}>
	<div class="flex items-baseline justify-between gap-2 text-sm">
		<span class="text-muted-foreground">{label}</span>
		<span class="font-mono font-semibold tabular-nums {over ? 'text-destructive' : ''}" data-testid="meter-value"
			>{text ?? `${Math.round(value).toLocaleString('en-US')}${unit ? ' ' + unit : ''}`}</span
		>
	</div>
	<div class="relative h-3 overflow-hidden rounded-full bg-muted" role="meter" aria-label={label} aria-valuemin={0} aria-valuemax={max} aria-valuenow={Math.round(value)}>
		<div class="h-full rounded-full transition-all duration-300 {over ? 'bg-destructive' : 'bg-primary'}" style:width="{share * 100}%"></div>
		{#if Number.isFinite(limit) && limit < max}
			<div class="absolute inset-y-0 w-0.5 bg-foreground/60" style:left="{(limit / max) * 100}%" title="limit"></div>
		{/if}
	</div>
</div>
