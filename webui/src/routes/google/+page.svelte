<script lang="ts">
	import { page } from '$app/state';
	import Bare from '#lib/components/Bare.svelte';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { accounts, errorText } from '#lib/api.js';
	import { ownPage } from '#lib/own-page.js';

	// The page is the same for everybody: that there is an account, or none,
	// is only told to who has the code.
	let code = $state('');
	let error = $state('');
	let busy = $state(false);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			await accounts.confirmGoogle({ code });
			location.assign(await ownPage(page.url.searchParams.get('next') ?? '/'));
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
		Google cannot tell whether the address of your Google account is still yours. We have sent a code to it; enter it here, in this
		browser. It works for one hour.
	</p>
	<form class="grid gap-4" onsubmit={submit}>
		<div class="grid gap-2">
			<Label for="code">Code</Label>
			<Input id="code" required maxlength={20} autocapitalize="characters" spellcheck={false} class="font-mono uppercase" bind:value={code} />
		</div>
		<Button type="submit" disabled={busy}>{busy ? 'Signing in…' : 'Sign in'}</Button>
	</form>
	<p class="mt-4 text-sm text-muted-foreground">
		Nothing there after a few minutes? Look into the spam folder, or go
		<a class="underline underline-offset-4" href="/login">back to signing in</a>.
	</p>
</Bare>
