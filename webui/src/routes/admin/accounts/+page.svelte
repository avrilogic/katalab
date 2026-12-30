<script lang="ts">
	import { onMount } from 'svelte';
	import Plus from '@lucide/svelte/icons/plus';
	import UserRoundMinus from '@lucide/svelte/icons/user-round-minus';
	import { toast } from 'svelte-sonner';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import { accounts, errorText } from '#lib/api.js';
	import { when } from '#lib/format.js';
	import type { Account } from '#lib/gen/katalab/v1/account_pb.js';

	let rows = $state<Account[]>([]);
	let error = $state('');

	async function load() {
		try {
			rows = (await accounts.listAccounts({})).accounts;
			error = '';
		} catch (err) {
			error = errorText(err);
		}
	}
	onMount(load);

	// Deleted at the identity service by their owners, more than usual within a day.
	const waiting = $derived(rows.filter((a) => a.heldAt));
	/** Those that the open dialog names: others may wait meanwhile. */
	let going = $state.raw<Account[]>([]);
	let letting = $state(false);

	async function letGo() {
		busy = true;
		try {
			await accounts.deleteGoneAccounts({ ids: going.map((a) => a.id) });
			letting = false;
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = false;
			await load();
		}
	}

	let adding = $state(false);
	let email = $state('');
	let name = $state('');
	let isAdmin = $state(false);
	let busy = $state(false);
	/** The first password of a new account; the server shows it only once. */
	let created = $state<{ email: string; password: string }>();

	function start() {
		email = name = '';
		isAdmin = false;
		created = undefined;
		adding = true;
	}

	async function create(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		try {
			const res = await accounts.createAccount({ email, name, isAdmin });
			created = { email: res.account!.email, password: res.password };
			await load();
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = false;
		}
	}
</script>

<svelte:head><title>Accounts · KataLab</title></svelte:head>

<div class="mb-4 flex items-center">
	<h1 class="mr-auto text-3xl font-semibold">Accounts</h1>
	<Button onclick={start}><Plus /> New account</Button>
</div>

{#if error}
	<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
{/if}

{#if waiting.length > 0}
	<Alert.Root class="mb-4">
		<UserRoundMinus />
		<Alert.Title>{waiting.length === 1 ? 'One account waits' : `${waiting.length} accounts wait`} for your yes</Alert.Title>
		<Alert.Description>
			<p>
				Their owners deleted their accounts at the identity service, more of them within a day than usual. Perhaps something went wrong there, so nothing of theirs is
				deleted here until you say so.
			</p>
			<Button
				variant="destructive"
				size="sm"
				class="mt-2"
				onclick={() => {
					going = waiting;
					letting = true;
				}}>Delete them…</Button
			>
		</Alert.Description>
	</Alert.Root>
{/if}

<div class="surface overflow-hidden">
	<Table.Root>
		<Table.Header>
			<Table.Row>
				<Table.Head>Name</Table.Head>
				<Table.Head class="hidden sm:table-cell">E-mail</Table.Head>
				<Table.Head class="hidden w-48 sm:table-cell">Since</Table.Head>
			</Table.Row>
		</Table.Header>
		<Table.Body>
			{#each rows as a (a.id)}
				<Table.Row>
					<Table.Cell class="font-medium whitespace-normal">
						{a.name}
						{#if a.isAdmin}<Badge variant="secondary" class="ml-2">Admin</Badge>{/if}
						{#if a.keptBy}<Badge variant="outline" class="ml-2">Kept by {a.keptBy}</Badge>{/if}
						{#if a.heldAt}<Badge variant="destructive" class="ml-2">Waits to go</Badge>{/if}
						{#if a.endsAt}<span class="block text-sm font-normal text-muted-foreground">Ends {when(a.endsAt)}</span>{/if}
						<span class="block font-normal wrap-anywhere text-muted-foreground sm:hidden">{a.email}</span>
					</Table.Cell>
					<Table.Cell class="hidden sm:table-cell">{a.email}</Table.Cell>
					<Table.Cell class="hidden text-muted-foreground sm:table-cell">{when(a.createdAt)}</Table.Cell>
				</Table.Row>
			{/each}
		</Table.Body>
	</Table.Root>
</div>

<Dialog.Root bind:open={letting}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Delete {going.length === 1 ? 'this account' : `these ${going.length} accounts`}?</Dialog.Title>
			<Dialog.Description>With everything in them: code, progress and conversations. Nothing brings them back.</Dialog.Description>
		</Dialog.Header>
		<ul class="max-h-60 overflow-y-auto text-sm">
			{#each going as a (a.id)}
				<li class="py-1 wrap-anywhere">{a.name} <span class="text-muted-foreground">{a.email}</span></li>
			{/each}
		</ul>
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (letting = false)}>Cancel</Button>
			<Button variant="destructive" disabled={busy} onclick={letGo}>Delete them</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<Dialog.Root bind:open={adding}>
	<Dialog.Content>
		{#if created}
			<Dialog.Header>
				<Dialog.Title>Account created</Dialog.Title>
				<Dialog.Description>
					Hand this password to {created.email}. It is shown only now; they should change it.
				</Dialog.Description>
			</Dialog.Header>
			<code class="rounded-md bg-muted p-3 font-mono text-sm break-all select-all">{created.password}</code>
			<Dialog.Footer><Button onclick={() => (adding = false)}>Done</Button></Dialog.Footer>
		{:else}
			<form class="grid gap-4" onsubmit={create}>
				<Dialog.Header>
					<Dialog.Title>New account</Dialog.Title>
					<Dialog.Description>The server makes up a first password.</Dialog.Description>
				</Dialog.Header>
				<div class="grid gap-2">
					<Label for="name">Name</Label>
					<Input id="name" required maxlength={80} bind:value={name} />
				</div>
				<div class="grid gap-2">
					<Label for="email">E-mail</Label>
					<Input id="email" type="email" required bind:value={email} />
				</div>
				<div class="flex items-center gap-2">
					<Switch id="admin" bind:checked={isAdmin} />
					<Label for="admin">Admin: may open the administration</Label>
				</div>
				<Dialog.Footer><Button type="submit" disabled={busy}>Create</Button></Dialog.Footer>
			</form>
		{/if}
	</Dialog.Content>
</Dialog.Root>
