<script lang="ts">
	import { match } from '$app/paths';
	import { page } from '$app/state';
	import Bare from '#lib/components/Bare.svelte';
	import GoogleButton from '#lib/components/GoogleButton.svelte';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { accounts, errorText } from '#lib/api.js';
	import { googleProblem } from '#lib/google.js';
	import { session } from '#lib/session.svelte.js';

	let email = $state('');
	let password = $state('');
	// What went wrong at Google comes back in the address, as a code.
	let error = $state(googleProblem(page.url.searchParams.get('problem')));
	let busy = $state(false);
	/** For You is where a member starts. */
	const next = $derived(page.url.searchParams.get('next') ?? '/for-you');

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			await accounts.signIn({ email, password });
			// Only pages of this app.
			const known = next.startsWith('/') && !next.startsWith('//') && (await match(next));
			// A fresh page, in case somebody else was signed in before.
			location.assign(known ? next : '/');
		} catch (err) {
			error = errorText(err);
			busy = false;
		}
	}
</script>

<Bare title="Sign in" description="Rust and C exercises in the browser.">
	{#if error}
		<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
	{/if}
	<GoogleButton {next} />
	<form class="grid gap-4" onsubmit={submit}>
		<!-- The only fields a password manager may fill (no-fill.ts). -->
		<div class="grid gap-2">
			<Label for="email">E-mail</Label>
			<Input id="email" type="email" autocomplete="username" required bind:value={email} />
		</div>
		<div class="grid gap-2">
			<Label for="password">Password</Label>
			<Input id="password" type="password" autocomplete="current-password" required bind:value={password} />
		</div>
		<Button type="submit" disabled={busy}>{busy ? 'Signing in…' : 'Sign in'}</Button>
	</form>
	<div class="mt-4 flex flex-wrap justify-between gap-2 text-sm text-muted-foreground">
		{#if session.site?.mail}<a class="underline underline-offset-4" href="/password">Forgot password</a>{/if}
		{#if session.site?.registration}<a class="underline underline-offset-4" href="/register">Create an account</a>{/if}
		{#if session.site?.guests}<a class="underline underline-offset-4" href="/">Go on without</a>{/if}
	</div>
</Bare>
