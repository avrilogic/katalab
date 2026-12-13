<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import { session } from '#lib/session.svelte.js';

	let { next = '/' }: { next?: string } = $props();
</script>

{#if session.site?.google}
	<!-- A link the router must leave alone: it goes to the server, then to Google. -->
	<Button href="/auth/google/start?next={encodeURIComponent(next)}" data-sveltekit-reload variant="outline" class="w-full"
		>Continue with Google</Button
	>
	<p class="my-4 flex items-center gap-3 text-xs text-muted-foreground before:h-px before:flex-1 before:bg-border after:h-px after:flex-1 after:bg-border">
		or
	</p>
{/if}
