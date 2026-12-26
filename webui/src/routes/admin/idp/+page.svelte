<script lang="ts">
	// The connection with idp: where it stands, and the field for a line
	// (docu/architecture.md, "Connected by one line").
	import { onMount } from 'svelte';
	import ExternalLink from '@lucide/svelte/icons/external-link';
	import { toast } from 'svelte-sonner';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Badge, type BadgeVariant } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { accounts, errorText } from '#lib/api.js';
	import { connectionText } from '#lib/account/connection.js';
	import { ConnectionState, ConnectionTrouble, LineFrom, type Connection, type GetConnectionResponse } from '#lib/gen/katalab/v1/account_pb.js';
	import { session } from '#lib/session.svelte.js';

	let now = $state<GetConnectionResponse>();
	let error = $state('');
	/** Somebody wants another line though one works, or is waited for. */
	let again = $state(false);
	/** How the last line ended, if it did not connect. */
	let tried = $state<Connection>();
	let line = $state('');
	let password = $state('');
	let failed = $state('');
	let busy = $state(false);

	const here = location.origin;
	const connection = $derived(now?.connection);
	const connected = $derived(connection?.state === ConnectionState.CONNECTED);
	const asking = $derived(connection?.state === ConnectionState.ASKING);
	const badge = $derived.by((): [string, BadgeVariant] => {
		if (now?.lineFrom === LineFrom.SETTINGS) return ['On', 'secondary'];
		switch (connection?.state) {
			case ConnectionState.CONNECTED:
				return ['Connected', 'default'];
			case ConnectionState.ASKING:
				return ['Asking', 'outline'];
			case ConnectionState.TRYING:
				return ['Trying', 'outline'];
			case ConnectionState.BROKEN:
				return ['Not connected', 'destructive'];
		}
		return ['Off', 'outline'];
	});

	async function load() {
		const before = { connected, asking };
		try {
			now = await accounts.getConnection({});
			error = '';
		} catch (err) {
			error = errorText(err);
			return;
		}
		if (before.asking && connected) toast.success(`Connected with idp as “${connection?.name}”`);
		// The rest of the app learns that people can sign in with it.
		if (before.connected !== connected) await session.load().catch(() => {});
	}
	onMount(load);
	// It goes on by itself, so the page goes on looking.
	$effect(() => {
		if (!asking && connection?.state !== ConnectionState.TRYING) return;
		const timer = setInterval(load, 3000);
		return () => clearInterval(timer);
	});

	async function connect(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		failed = '';
		tried = undefined;
		const goesOn = connected;
		try {
			const done = (await accounts.connectWithLine({ line, password })).connection!;
			await load();
			line = password = '';
			if (done.state === ConnectionState.CONNECTED) toast.success(`Connected with idp as “${done.name}”`);
			// The page shows the connection of now, which goes on; so the code stands here.
			if (done.state === ConnectionState.BROKEN || (done.state === ConnectionState.ASKING && goesOn)) tried = done;
			again = done.state === ConnectionState.BROKEN && again;
		} catch (err) {
			failed = errorText(err);
		} finally {
			busy = false;
		}
	}

	async function tryAgain() {
		busy = true;
		try {
			await accounts.tryLineAgain({});
		} catch (err) {
			toast.error(errorText(err));
		}
		await load();
		busy = false;
	}
</script>

<svelte:head><title>Identity service · KataLab</title></svelte:head>

{#snippet question(c: Connection)}
	<div class="grid gap-3 rounded-lg border p-4 text-sm">
		<p>The code of this KataLab:</p>
		<p class="font-mono text-2xl font-semibold tracking-widest">{c.code}</p>
		<Button href={c.link} target="_blank" rel="noreferrer" class="justify-self-start">Open idp<ExternalLink /></Button>
		<p class="text-muted-foreground">
			Say yes there only if idp shows the same code and <span class="font-medium text-foreground">{here}</span>. Then choose who may use
			KataLab. Without the link: type the code at idp, under Administration → Programs.
		</p>
	</div>
{/snippet}

<h1 class="mb-4 text-3xl font-semibold">Identity service</h1>

{#if error}
	<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
{/if}

{#if now && connection}
	<section class="surface grid max-w-2xl gap-4 p-5">
		<div class="flex items-center gap-3">
			<h2 class="text-xl font-semibold">One account through idp</h2>
			<Badge variant={badge[1]} class="ml-auto">{badge[0]}</Badge>
		</div>
		<p class="text-sm">{connectionText(connection, now.lineFrom)}</p>
		{#if connection.reason && connection.trouble !== ConnectionTrouble.DECLINED}
			<p class="text-sm wrap-anywhere text-muted-foreground">In detail: {connection.reason}</p>
		{/if}
		{#if asking && !again}{@render question(connection)}{/if}
		{#if connected && tried?.state === ConnectionState.ASKING && !again}
			<p class="text-sm">The connection of now goes on until somebody says yes to the new one.</p>
			{@render question(tried)}
		{/if}
		{#if now.lineFrom === LineFrom.ENVIRONMENT}
			{#if connection.state === ConnectionState.BROKEN}
				<Button size="sm" class="justify-self-start" disabled={busy} onclick={tryAgain}>{busy ? 'Trying…' : 'Try again'}</Button>
			{/if}
			<p class="text-sm text-muted-foreground">The line comes from the configuration of the server (KATALAB_IDP); another one goes there.</p>
		{:else if now.lineFrom === LineFrom.PAGE}
			{#if (connected || asking) && !again}
				<Button variant="outline" size="sm" class="justify-self-start" onclick={() => (again = true)}>Connect with a new line</Button>
			{:else}
				<form class="grid gap-4" onsubmit={connect}>
					<p class="text-sm text-muted-foreground">
						idp shows it under Administration → Programs → Add a program. One that is made for the address
						<span class="font-medium text-foreground">{here}</span> connects at once and works once. With the one for all programs, KataLab
						asks, and somebody says yes there.
						{#if connected}The connection of now goes on until the new one stands.{/if}
					</p>
					{#if tried?.state === ConnectionState.BROKEN || failed}
						<Alert.Root variant="destructive">
							<Alert.Description>{failed || connectionText(tried!, now.lineFrom)}</Alert.Description>
						</Alert.Root>
					{/if}
					<div class="grid gap-2">
						<Label for="line">Line from idp</Label>
						<Input id="line" required placeholder="https://id.example.org/#at=…&ca=…&key=…" bind:value={line} />
					</div>
					{#if session.me?.hasPassword}
						<div class="grid max-w-sm gap-2">
							<Label for="password">Your password for KataLab</Label>
							<Input id="password" type="password" autocomplete="current-password" required bind:value={password} />
						</div>
					{/if}
					<div class="flex gap-2">
						<Button type="submit" disabled={busy}>{busy ? 'Connecting…' : 'Connect'}</Button>
						{#if connected || asking}<Button type="button" variant="ghost" onclick={() => (again = false)}>Cancel</Button>{/if}
					</div>
				</form>
			{/if}
		{/if}
	</section>
{/if}
