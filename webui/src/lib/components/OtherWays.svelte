<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import { session } from '#lib/session.svelte.js';
	import Or from './Or.svelte';

	/** signup: for a new account. Only an idp that can keep accounts makes some. */
	let { next = '/', signup = false }: { next?: string; signup?: boolean } = $props();
	const query = $derived('?next=' + encodeURIComponent(next));
	const own = $derived(!signup || session.site?.idpAddress ? session.site?.idp : '');
</script>

<!-- Links the router must leave alone: they go to the server, then to the provider. -->
{#if session.site?.google || own}
	<div class="grid gap-2">
		{#if session.site?.google}
			<Button href="/auth/google/start{query}" data-sveltekit-reload variant="outline" class="w-full">Continue with Google</Button>
		{/if}
		{#if own}
			<Button href="/auth/idp/start{query}{signup ? '&signup=1' : ''}" data-sveltekit-reload variant="outline" class="w-full"
				><span class="truncate">Continue with {own}</span></Button
			>
		{/if}
	</div>
	<Or>or</Or>
{/if}
