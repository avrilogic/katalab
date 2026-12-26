<script lang="ts">
	// Who keeps name, address and password of this account, and the ways there and back
	// (docu/architecture.md, "Who keeps an account"). Only if KataLab is connected with
	// idp by its line.
	import ExternalLink from '@lucide/svelte/icons/external-link';
	import { toast } from 'svelte-sonner';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { accounts, errorText } from '#lib/api.js';
	import { when } from '#lib/format.js';
	import type { Account } from '#lib/gen/katalab/v1/account_pb.js';
	import { session } from '#lib/session.svelte.js';

	/** address: idp's own page; empty while KataLab is not connected with it. */
	let { me, name, address }: { me: Account; name: string; address: string } = $props();

	let wants = $state<'link' | 'move'>('move');
	let asking = $state(false);
	let password = $state('');
	let error = $state('');
	let busy = $state(false);

	function ask(what: typeof wants) {
		wants = what;
		password = error = '';
		asking = true;
	}

	async function go(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			const begin = wants === 'move' ? accounts.beginMove : accounts.beginLink;
			// Leaves the app, never through its router.
			location.assign((await begin({ password })).address);
		} catch (err) {
			error = errorText(err);
			busy = false;
		}
	}

	async function takeBack() {
		busy = true;
		try {
			location.assign((await accounts.beginTakeBack({})).address);
		} catch (err) {
			toast.error(errorText(err));
			busy = false;
		}
	}

	async function disconnect() {
		busy = true;
		try {
			session.me = (await accounts.disconnectIdp({})).account ?? null;
			toast.success(`${name} is disconnected; other browsers are signed out`);
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = false;
		}
	}
</script>

<!-- "Back" may show this page as it was left. -->
<svelte:window onpageshow={() => (busy = false)} />

<Card.Root>
	<Card.Header>
		<Card.Title><h2>One account for everything</h2></Card.Title>
		<Card.Description>
			{#if me.keptBy}
				{me.keptBy} keeps your name, your address and your password. You change them there, and they are the same everywhere.
			{:else if me.endsAt}
				This account is for a while only, until {when(me.endsAt)}, and stays here.
			{:else}
				This account is for KataLab alone. {name} can keep it for you: then you have one address and one password for everything that
				is connected with it.
			{/if}
		</Card.Description>
	</Card.Header>
	{#if me.keptBy && address}
		<Card.Content class="flex-row flex-wrap gap-2">
			<Button variant="outline" href={address} target="_blank" rel="external noreferrer">Your account at {name}<ExternalLink /></Button>
			<Button variant="ghost" disabled={busy} onclick={takeBack}>Keep it here again</Button>
		</Card.Content>
	{:else if !me.keptBy && !me.endsAt}
		<Card.Content class="grid gap-4">
			<Button class="justify-self-start" variant="outline" onclick={() => ask('move')}>Let {name} keep it…</Button>
			<div class="grid gap-3 border-t pt-4 text-sm">
				{#if me.hasIdp}
					<p>You can sign in with {name} as well. Your other ways to sign in keep working.</p>
					<Button class="justify-self-start" variant="ghost" size="sm" disabled={busy} onclick={disconnect}>Disconnect {name}</Button>
				{:else}
					<p>Or keep it here, and only sign in with {name} as well.</p>
					<Button class="justify-self-start" variant="ghost" size="sm" onclick={() => ask('link')}>Connect {name}…</Button>
				{/if}
			</div>
		</Card.Content>
	{/if}
</Card.Root>

<Dialog.Root bind:open={asking}>
	<Dialog.Content>
		<form class="grid gap-4" onsubmit={go}>
			<Dialog.Header>
				<Dialog.Title>{wants === 'move' ? `Let ${name} keep your account` : `Connect ${name}`}</Dialog.Title>
				<Dialog.Description>
					{me.hasPassword ? 'First your password for KataLab. Then you' : 'You'} go to {name}
					{wants === 'move' ? 'and say yes there.' : 'and sign in there.'}
				</Dialog.Description>
			</Dialog.Header>
			{#if wants === 'move'}
				<ul class="grid list-disc gap-1 pl-5 text-sm">
					<li>Your code, your progress and your settings stay.</li>
					{#if me.hasPassword}
						<li>Name, address and password move. You sign in as before, with the same password if you have no account there yet.</li>
					{:else}
						<li>Name and address move.</li>
					{/if}
					<li>Every other browser is signed out here.</li>
					<li>You can take it back at any time.</li>
				</ul>
			{/if}
			{#if error}
				<Alert.Root variant="destructive"><Alert.Description>{error}</Alert.Description></Alert.Root>
			{/if}
			{#if me.hasPassword}
				<div class="grid gap-2">
					<Label for="keeper-password">Password for KataLab</Label>
					<Input id="keeper-password" type="password" autocomplete="current-password" required bind:value={password} />
				</div>
			{/if}
			<Dialog.Footer>
				<Button type="button" variant="outline" onclick={() => (asking = false)}>Not now</Button>
				<Button type="submit" disabled={busy}><span class="truncate">Continue at {name}</span></Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
