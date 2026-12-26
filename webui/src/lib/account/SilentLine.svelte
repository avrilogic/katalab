<script lang="ts">
	// On top of every page while idp was not heard for a quarter of an hour: else admins
	// wonder where the administration is.
	import Unplug from '@lucide/svelte/icons/unplug';
	import { session } from '#lib/session.svelte.js';

	$effect(() => {
		if (!session.silent) return;
		const timer = setInterval(() => void session.load().catch(() => {}), 30_000);
		return () => clearInterval(timer);
	});
</script>

{#if session.silent}
	<div class="border-b bg-warning/15" role="status">
		<div class="mx-auto flex max-w-7xl items-center gap-3 px-4 py-1.5 text-sm sm:px-8">
			<Unplug class="size-4 shrink-0" aria-hidden="true" />
			<p>
				<strong class="font-medium">{session.silent}</strong> has not answered for a while. You can go on learning{session.me?.isAdmin
					? '; the administration waits until it is back'
					: ''}.
			</p>
		</div>
	</div>
{/if}
