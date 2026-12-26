<script lang="ts">
	// Somebody came back from idp and no account here is connected with them. They say
	// what they are: new, or somebody who has an account here already.
	import { onMount } from 'svelte';
	import Bare from '#lib/components/Bare.svelte';
	import Or from '#lib/components/Or.svelte';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { accounts, errorText } from '#lib/api.js';
	import { Opening, type GetNewcomerResponse } from '#lib/gen/katalab/v1/account_pb.js';
	import { ownPage } from '#lib/own-page.js';
	import { session } from '#lib/session.svelte.js';

	let who = $state<GetNewcomerResponse>();
	let gone = $state('');
	let error = $state('');
	let busy = $state(false);
	let email = $state('');
	let password = $state('');

	const idp = $derived(session.site?.idp || 'The identity service');
	const why = $derived.by(() => {
		switch (who?.opening) {
			case Opening.TAKEN:
				return `There is an account for ${who.email} already. Type its password once; from then on ${idp} signs you in to it.`;
			case Opening.NO_ADDRESS:
				return `A new account needs an e-mail address, and ${idp} has not confirmed one of yours.`;
			case Opening.CLOSED:
				return 'New accounts are switched off at the moment.';
		}
		return '';
	});

	onMount(async () => {
		try {
			who = await accounts.getNewcomer({});
			if (who.opening === Opening.TAKEN) email = who.email;
		} catch (err) {
			gone = errorText(err);
		}
	});

	async function enter(how: () => Promise<{ next: string }>) {
		busy = true;
		error = '';
		try {
			// A fresh page: it brings along what they did as a guest.
			location.assign(await ownPage((await how()).next));
		} catch (err) {
			error = errorText(err);
			busy = false;
		}
	}
	const join = () => enter(() => accounts.joinAsNewcomer({}));
	function link(e: SubmitEvent) {
		e.preventDefault();
		void enter(() => accounts.linkNewcomer({ email, password }));
	}
</script>

{#if gone}
	<Bare title="Welcome">
		<p class="text-sm">{gone}</p>
		<Button href="/login" class="mt-4 w-full">Sign in</Button>
	</Bare>
{:else if who}
	<Bare title="Welcome to KataLab" description="{idp} says you are {who.email || who.name || 'somebody'}. No account here is connected with that yet.">
		{#if error}
			<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
		{/if}
		{#if who.opening === Opening.ALLOWED}
			<p class="mb-4 text-sm">
				A new account has the name and the address that you have at {idp}, and no password of its own.
				{#if session.site?.guests}What you did here so far comes along.{/if}
			</p>
			<Button class="w-full" disabled={busy} onclick={join}>I am new: open an account</Button>
		{:else}
			<p class="mb-4 text-sm">{why}</p>
		{/if}
		{#if who.opening !== Opening.TAKEN}<Or>or you have an account here</Or>{/if}
		<form class="grid gap-4" onsubmit={link}>
			<!-- A sign-in like the one at /login, so a password manager may fill it (no-fill.ts). -->
			<div class="grid gap-2">
				<Label for="email">E-mail</Label>
				<Input id="email" type="email" autocomplete="username" required bind:value={email} />
			</div>
			<div class="grid gap-2">
				<Label for="password">Password for KataLab</Label>
				<Input id="password" type="password" autocomplete="current-password" required bind:value={password} />
			</div>
			<Button type="submit" variant={who.opening === Opening.ALLOWED ? 'outline' : 'default'} disabled={busy}>Connect this account</Button>
		</form>
		<p class="mt-4 text-sm text-muted-foreground">Not you? <a class="underline underline-offset-4" href="/login">Back to signing in</a></p>
	</Bare>
{/if}
