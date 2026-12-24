<script lang="ts">
	import { onMount } from 'svelte';
	import Bare from '#lib/components/Bare.svelte';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { accounts, errorText } from '#lib/api.js';

	let token = '';
	let error = $state('');
	let busy = $state(false);
	let done = $state(false);

	onMount(() => {
		// Behind the #, so that it reaches the server only in the call.
		token = location.hash.slice(1);
		history.replaceState(history.state, '', '/google/undo');
	});

	async function undo() {
		busy = true;
		error = '';
		try {
			await accounts.disconnectGoogle({ token });
			done = true;
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
		}
	}
</script>

{#if done}
	<Bare title="Google is disconnected">
		<p class="text-sm">
			Every browser is signed out. Sign in with your password; if somebody else may know it, choose a new one.
		</p>
		<div class="mt-4 flex gap-2">
			<!-- A fresh page: this browser may have been signed in. -->
			<Button href="/login" data-sveltekit-reload>Sign in</Button>
			<Button href="/password" data-sveltekit-reload variant="outline">New password</Button>
		</div>
	</Bare>
{:else}
	<Bare title="Disconnect Google?" description="Your password and your work stay as they are.">
		{#if error}
			<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
		{/if}
		<p class="text-sm">The Google account can no longer sign in to your KataLab account, and every browser is signed out.</p>
		<Button class="mt-4 w-full" variant="destructive" disabled={busy} onclick={undo}>Disconnect Google</Button>
	</Bare>
{/if}
