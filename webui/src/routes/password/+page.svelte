<script lang="ts">
	import { onMount } from 'svelte';
	import Bare from '#lib/components/Bare.svelte';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { accounts, errorText } from '#lib/api.js';

	// Without a token: ask for a link. With one, out of the mail: set it.
	let token = $state('');
	let email = $state('');
	let password = $state('');
	let error = $state('');
	let busy = $state(false);
	let sent = $state(false);

	onMount(() => {
		token = location.hash.slice(1);
		history.replaceState(history.state, '', '/password');
	});

	async function attempt(e: SubmitEvent, call: () => Promise<unknown>) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			await call();
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
		}
	}
	const ask = (e: SubmitEvent) =>
		attempt(e, async () => {
			await accounts.requestPassword({ email });
			sent = true;
		});
	const set = (e: SubmitEvent) =>
		attempt(e, async () => {
			await accounts.resetPassword({ token, newPassword: password });
			location.assign('/');
		});
</script>

{#snippet problem()}
	{#if error}
		<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
	{/if}
{/snippet}

{#if token}
	<Bare title="New password" description="Every other browser is signed out.">
		{@render problem()}
		<form class="grid gap-4" onsubmit={set}>
			<div class="grid gap-2">
				<Label for="password">New password (at least 12 characters)</Label>
				<Input id="password" type="password" required minlength={12} maxlength={200} bind:value={password} />
			</div>
			<Button type="submit" disabled={busy}>Set password</Button>
			{#if error}<Button href="/password" data-sveltekit-reload variant="outline">Get a new link</Button>{/if}
		</form>
	</Bare>
{:else if sent}
	<Bare title="Look into your mailbox">
		<p class="text-sm">We have sent a mail to <strong>{email}</strong>. The link in it works for one hour.</p>
		<Button href="/login" variant="outline" class="mt-4">Back to signing in</Button>
	</Bare>
{:else}
	<Bare title="Forgot password" description="You get a link by mail to choose a new one.">
		{@render problem()}
		<form class="grid gap-4" onsubmit={ask}>
			<div class="grid gap-2">
				<Label for="email">E-mail</Label>
				<Input id="email" type="email" autocomplete="username" required bind:value={email} />
			</div>
			<Button type="submit" disabled={busy}>{busy ? 'Sending the mail…' : 'Send the link'}</Button>
		</form>
		<p class="mt-4 text-sm text-muted-foreground"><a class="underline underline-offset-4" href="/login">Back to signing in</a></p>
	</Bare>
{/if}
