<script lang="ts">
	import Check from '@lucide/svelte/icons/circle-check';
	import Circle from '@lucide/svelte/icons/circle';
	import Dot from '@lucide/svelte/icons/circle-dot';
	import { WorkState } from '#lib/gen/katalab/v1/course_pb.js';

	let { state }: { state: WorkState } = $props();
</script>

{#if state === WorkState.SOLVED}
	<Check class="size-4 shrink-0 text-success" aria-label="solved" />
{:else if state === WorkState.STARTED}
	<Dot class="size-4 shrink-0 text-warning" aria-label="started" />
{:else}
	<Circle class="size-4 shrink-0 text-muted-foreground/50" aria-label="not started" />
{/if}
