<script lang="ts">
	import type { ConceptLevel } from '#lib/gen/katalab/v1/practice_pb.js';
	import { certaintyWords, stepWords } from './practice.js';
	import { cn } from '#lib/utils.js';

	let { level, name }: { level: ConceptLevel | undefined; name: string } = $props();
	const percent = $derived(Math.round((level?.value ?? 0) * 100));
	const words = $derived(level ? stepWords[level.step] : 'not practised yet');
</script>

<div class={cn('grid gap-1', level?.fading && 'opacity-60')}>
	<div class="flex items-baseline justify-between gap-3 text-sm">
		<span class="font-medium">{words}{level?.fading ? ', fading' : ''}</span>
		{#if level}<span class="text-xs text-muted-foreground">{certaintyWords[level.certainty]}</span>{/if}
	</div>
	<div
		class="h-2 overflow-hidden rounded-full bg-foreground/10"
		role="meter"
		aria-label="{name}: {words}"
		aria-valuemin={0}
		aria-valuemax={100}
		aria-valuenow={percent}
	>
		<div class="h-full rounded-full bg-primary transition-[width]" style:width="{percent}%"></div>
	</div>
</div>
