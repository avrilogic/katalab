<script lang="ts">
	import { page } from '$app/state';
	import Bare from '#lib/components/Bare.svelte';
	import OtherWays from '#lib/components/OtherWays.svelte';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { accounts, errorText } from '#lib/api.js';
	import { signInProblem } from '#lib/idp.js';
	import { session } from '#lib/session.svelte.js';

	let name = $state('');
	let email = $state('');
	let password = $state('');
	// What went wrong at another provider comes back in the address, as a code.
	let error = $state(signInProblem(page.url.searchParams.get('problem'), session.site?.idp));
	let busy = $state(false);
	let sent = $state(false);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			await accounts.register({ name, email, password });
			sent = true;
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
		}
	}
</script>

{#if sent}
	<Bare title="Look into your mailbox">
		<p class="text-sm">
			We have sent a mail to <strong>{email}</strong>. Open the link in it, and your account is ready. It works for 24 hours.
		</p>
		<p class="mt-3 text-sm text-muted-foreground">Nothing there after a few minutes? Look into the spam folder.</p>
		<Button href="/" variant="outline" class="mt-4">Go on practising</Button>
	</Bare>
{:else if !session.site?.registration}
	<Bare title="Create an account">
		<p class="text-sm">Registration is switched off at the moment. <a class="underline" href="/login">Sign in</a></p>
	</Bare>
{:else}
	<Bare title="Create an account" description="Your code and progress so far come along.">
		{#if error}
			<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
		{/if}
		<OtherWays signup />
		{#if session.site.mail}
			<form class="grid gap-4" onsubmit={submit}>
				<div class="grid gap-2">
					<Label for="name">Name</Label>
					<Input id="name" required maxlength={80} bind:value={name} />
				</div>
				<div class="grid gap-2">
					<Label for="email">E-mail</Label>
					<Input id="email" type="email" required bind:value={email} />
				</div>
				<div class="grid gap-2">
					<Label for="password">Password (at least 12 characters)</Label>
					<Input id="password" type="password" required minlength={12} maxlength={200} bind:value={password} />
				</div>
				<Button type="submit" disabled={busy}>{busy ? 'Sending the mail…' : 'Create account'}</Button>
			</form>
		{/if}
		<p class="mt-4 text-sm text-muted-foreground">
			{#if session.site.privacy}What is stored about you: <a class="underline underline-offset-4" href="/privacy">privacy</a>.{/if}
			Have an account? <a class="underline underline-offset-4" href="/login">Sign in</a>
		</p>
	</Bare>
{/if}
