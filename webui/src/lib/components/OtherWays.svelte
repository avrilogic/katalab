<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import { session } from '#lib/session.svelte.js';

	/** idp: the operator's identity provider too. It makes no accounts, so not where people register. */
	let { next = '/', idp = false }: { next?: string; idp?: boolean } = $props();
	const query = $derived('?next=' + encodeURIComponent(next));
	const own = $derived(idp ? session.site?.idp : '');
</script>

<!-- Links the router must leave alone: they go to the server, then to the provider. -->
{#if session.site?.google || own}
	<div class="grid gap-2">
		{#if session.site?.google}
			<Button href="/auth/google/start{query}" data-sveltekit-reload variant="outline" class="w-full">Continue with Google</Button>
		{/if}
		{#if own}
			<Button href="/auth/idp/start{query}" data-sveltekit-reload variant="outline" class="w-full"
				><span class="truncate">Continue with {own}</span></Button
			>
		{/if}
	</div>
	<p class="my-4 flex items-center gap-3 text-xs text-muted-foreground before:h-px before:flex-1 before:bg-border after:h-px after:flex-1 after:bg-border">
		or
	</p>
{/if}
