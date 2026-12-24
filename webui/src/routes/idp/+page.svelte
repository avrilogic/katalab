<script lang="ts">
	import { toast } from 'svelte-sonner';
	import { goto } from '$app/navigation';
	import Bare from '#lib/components/Bare.svelte';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { accounts, errorText } from '#lib/api.js';
	import { session } from '#lib/session.svelte.js';

	let code = $state('');
	let error = $state('');
	let busy = $state(false);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			const { account } = await accounts.confirmIdp({ code });
			session.me = account ?? null;
			await goto('/account');
			toast.success(`Connected; you can sign in with ${session.site?.idp} now`);
		} catch (err) {
			error = errorText(err);
			busy = false;
		}
	}
</script>

<Bare title="Look into your mailbox" description="One more step, only this once.">
	{#if error}
		<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
	{/if}
	<p class="mb-4 text-sm">
		To make sure that it is you who connects this account with {session.site?.idp}, we have sent a code to
		<strong>{session.me?.email}</strong>. Enter it here, in this browser. It works for one hour.
	</p>
	<form class="grid gap-4" onsubmit={submit}>
		<div class="grid gap-2">
			<Label for="code">Code</Label>
			<Input id="code" required maxlength={20} autocapitalize="characters" spellcheck={false} class="font-mono uppercase" bind:value={code} />
		</div>
		<Button type="submit" disabled={busy}>{busy ? 'Connecting…' : 'Connect'}</Button>
	</form>
	<p class="mt-4 text-sm text-muted-foreground">
		Nothing there after a few minutes? Look into the spam folder, or go
		<a class="underline underline-offset-4" href="/account">back to your account</a>.
	</p>
</Bare>
