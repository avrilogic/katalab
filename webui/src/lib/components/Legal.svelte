<script lang="ts">
	import { session } from '#lib/session.svelte.js';
	import { cn } from '#lib/utils.js';

	let { class: className }: { class?: string } = $props();
</script>

{#if session.site?.imprint || session.site?.privacy}
	<p class={cn('flex gap-4 text-xs text-muted-foreground', className)}>
		{#if session.site.imprint}<a class="hover:underline" href="/imprint">Imprint</a>{/if}
		{#if session.site.privacy}<a class="hover:underline" href="/privacy">Privacy</a>{/if}
	</p>
{/if}
