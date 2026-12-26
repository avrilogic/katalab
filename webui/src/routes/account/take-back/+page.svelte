<script lang="ts">
	// They were at idp and said that they want their account here again. Until there is a
	// password for here nothing has changed, and they can leave this page.
	import { onMount } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { goto } from '$app/navigation';
	import Bare from '#lib/components/Bare.svelte';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { accounts, errorText } from '#lib/api.js';
	import { session } from '#lib/session.svelte.js';

	let email = $state('');
	let gone = $state('');
	let password = $state('');
	let error = $state('');
	let busy = $state(false);

	onMount(async () => {
		try {
			email = (await accounts.getTakeBack({})).email;
		} catch (err) {
			gone = errorText(err);
		}
	});

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			await accounts.takeBack({ newPassword: password });
			await session.load();
			await goto('/account');
			toast.success('Your account is kept here again');
		} catch (err) {
			error = errorText(err);
			busy = false;
		}
	}
</script>

<Bare title="Keep your account here again">
	{#if gone}
		<p class="text-sm">{gone}</p>
		<Button href="/account" variant="outline" class="mt-4 w-full">Back to your account</Button>
	{:else if email}
		{#if error}
			<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
		{/if}
		<p class="mb-4 text-sm">
			Choose a password for KataLab. From then on you sign in here with it and <strong>{email}</strong>, and {session.site?.idp ||
				'the identity service'} has nothing to do with this account any more. Until you save it, nothing changes.
		</p>
		<form class="grid gap-4" onsubmit={submit}>
			<div class="grid gap-2">
				<Label for="password">Password (at least 12 characters)</Label>
				<Input id="password" type="password" required minlength={12} maxlength={200} bind:value={password} />
			</div>
			<Button type="submit" disabled={busy}>Keep it here</Button>
			<Button href="/account" variant="ghost">Leave it as it is</Button>
		</form>
	{/if}
</Bare>
