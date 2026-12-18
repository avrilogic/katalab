<script lang="ts">
	import { reporting } from '#lib/report/report.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import { cn } from '#lib/utils.js';

	let { class: className }: { class?: string } = $props();
</script>

{#if session.site?.imprint || session.site?.privacy || reporting.possible}
	<p class={cn('flex flex-wrap gap-x-4 gap-y-1 text-xs text-muted-foreground', className)}>
		{#if session.site?.imprint}<a class="hover:underline" href="/imprint">Imprint</a>{/if}
		{#if session.site?.privacy}<a class="hover:underline" href="/privacy">Privacy</a>{/if}
		{#if reporting.possible}<button type="button" class="cursor-pointer hover:underline" onclick={() => reporting.start()}>Report a problem</button>{/if}
	</p>
{/if}
