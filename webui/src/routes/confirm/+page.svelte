<script lang="ts">
	import { onMount } from 'svelte';
	import Bare from '#lib/components/Bare.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { accounts, errorText } from '#lib/api.js';

	let error = $state('');

	onMount(async () => {
		// Behind the #, so that it reaches the server only in this call.
		const token = location.hash.slice(1);
		history.replaceState(history.state, '', '/confirm');
		try {
			await accounts.confirmRegistration({ token });
			location.assign('/');
		} catch (err) {
			error = errorText(err);
		}
	});
</script>

{#if error}
	<Bare title="That did not work">
		<p class="text-sm">{error}.</p>
		<p class="mt-2 text-sm text-muted-foreground">If you have confirmed your address already, just sign in.</p>
		<div class="mt-4 flex gap-2">
			<Button href="/login">Sign in</Button>
			<Button href="/register" variant="outline">Register again</Button>
		</div>
	</Bare>
{:else}
	<Bare title="One moment"><p class="text-sm text-muted-foreground">Your account is being made…</p></Bare>
{/if}
