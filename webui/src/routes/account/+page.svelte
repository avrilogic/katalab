<script lang="ts">
	import { toast } from 'svelte-sonner';
	import { page } from '$app/state';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import Keeper from '#lib/account/Keeper.svelte';
	import { accounts, errorText, tutor } from '#lib/api.js';
	import { signInProblem } from '#lib/idp.js';
	import { forgetTalks } from '#lib/tutor/talk.svelte.js';
	import Priorities from '#lib/practice/Priorities.svelte';
	import { session } from '#lib/session.svelte.js';

	let current = $state('');
	let next = $state('');
	let busy = $state(false);
	/** The page where this password is changed, if that does not go from here. */
	let there = $state('');

	async function change(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		try {
			({ address: there } = await accounts.changePassword({ currentPassword: current, newPassword: next }));
			current = next = '';
			if (there) return;
			toast.success('Password changed; other browsers are signed out');
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = false;
		}
	}

	async function forget() {
		busy = true;
		try {
			await tutor.clearTutor({});
			forgetTalks();
			toast.success('Your conversations with the tutor are deleted');
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = false;
		}
	}

	/** What idp is called if it keeps this account. */
	const keptBy = $derived(session.me?.keptBy ?? '');
	// Connecting goes over the provider and may come back with a code of what went wrong.
	const problem = $derived(signInProblem(page.url.searchParams.get('problem'), session.site?.idp));

	async function disconnect() {
		busy = true;
		try {
			const { account } = await accounts.disconnectIdp({});
			session.me = account ?? null;
			toast.success(`${session.site?.idp} is disconnected; other browsers are signed out`);
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = false;
		}
	}

	let deleting = $state(false);
	let email = $state('');
	let password = $state('');
	let error = $state('');

	async function remove(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		error = '';
		try {
			await accounts.deleteAccount({ email, password });
			// Drafts of this account that were never sent go, too.
			const mine = Object.keys(localStorage).filter((k) => k.startsWith(`katalab:${session.me?.id}:`));
			for (const k of mine) localStorage.removeItem(k);
			location.assign('/');
		} catch (err) {
			error = errorText(err);
			busy = false;
		}
	}
</script>

<svelte:head><title>Account · KataLab</title></svelte:head>

<h1 class="mb-1 text-3xl font-semibold">{session.me?.name}</h1>
<p class="mb-6 text-muted-foreground">
	{session.me?.email}{session.me?.hasGoogle ? ', connected with Google' : ''}
</p>

<div class="grid max-w-md gap-6">
	{#if problem}
		<Alert.Root variant="destructive"><Alert.Description>{problem}</Alert.Description></Alert.Root>
	{:else if keptBy && page.url.searchParams.get('done') === 'moved'}
		<Alert.Root role="status">
			<Alert.Description>Done: {keptBy} keeps your account now. Everything that you have here stayed as it was.</Alert.Description>
		</Alert.Root>
	{:else if session.me?.hasIdp && page.url.searchParams.get('done') === 'connected'}
		<Alert.Root role="status"><Alert.Description>Connected: you can sign in with {session.site?.idp} now.</Alert.Description></Alert.Root>
	{/if}
	<Card.Root id="what-matters">
		<Card.Header>
			<Card.Title><h2>What matters to me</h2></Card.Title>
			<Card.Description>For You chooses your daily list by these. An area at "not at all" stays out of it.</Card.Description>
		</Card.Header>
		<Card.Content><Priorities /></Card.Content>
	</Card.Root>
	<Card.Root>
		<Card.Header>
			<Card.Title><h2>Password</h2></Card.Title>
			{#if keptBy}
				<Card.Description>
					This is your password at {keptBy}, for everything that you use with it. With a new one, every other browser is signed out,
					everywhere.
				</Card.Description>
			{:else if session.me?.hasPassword}
				<Card.Description>With a new one, every other browser is signed out.</Card.Description>
			{/if}
		</Card.Header>
		<Card.Content>
			{#if session.me?.hasPassword || keptBy}
				{#if there}
					<Alert.Root class="mb-4" role="status">
						<Alert.Description>
							Nothing is changed yet: your account is protected by more than a password, so {keptBy} changes it on its own page.
							<a class="font-medium text-foreground underline underline-offset-4" href={there} target="_blank" rel="external noreferrer">Go there</a>
						</Alert.Description>
					</Alert.Root>
				{/if}
				<form class="grid gap-4" onsubmit={change}>
					<div class="grid gap-2">
						<Label for="current">Current password</Label>
						<Input id="current" type="password" autocomplete="current-password" required bind:value={current} />
					</div>
					<div class="grid gap-2">
						<!-- idp says itself what is enough. -->
						<Label for="next">{keptBy ? 'New password' : 'New password (at least 12 characters)'}</Label>
						<Input id="next" type="password" required minlength={keptBy ? undefined : 12} maxlength={200} bind:value={next} />
					</div>
					<Button type="submit" class="justify-self-start" disabled={busy}>Change password</Button>
				</form>
			{:else}
				<p class="text-sm">
					You sign in with Google and have no password. If you want one as well, let us
					<a class="underline underline-offset-4" href="/password">send you a link</a>.
				</p>
			{/if}
		</Card.Content>
	</Card.Root>

	{#if session.me && (session.site?.idpAddress || keptBy)}
		<Keeper me={session.me} name={session.site?.idp || keptBy} address={session.site?.idpAddress ?? ''} />
	{:else if session.site?.idp}
		<Card.Root>
			<Card.Header>
				<Card.Title><h2>Sign in with {session.site.idp}</h2></Card.Title>
				<Card.Description>
					{session.me?.hasIdp
						? 'Connected. Your other ways to sign in keep working.'
						: 'One more way into this account, if you have an account there. We send a code to your e-mail address to confirm it.'}
				</Card.Description>
			</Card.Header>
			<Card.Content>
				{#if session.me?.hasIdp}
					<Button variant="outline" disabled={busy} onclick={disconnect}>Disconnect</Button>
				{:else}
					<!-- A link the router must leave alone: it goes to the server, then to the provider. -->
					<Button href="/auth/idp/connect" data-sveltekit-reload variant="outline">Connect</Button>
				{/if}
			</Card.Content>
		</Card.Root>
	{/if}

	<Card.Root>
		<Card.Header>
			<Card.Title><h2>Notifications</h2></Card.Title>
			<Card.Description>What stands at the bell, and what comes by mail as well.</Card.Description>
		</Card.Header>
		<Card.Content><Button variant="outline" href="/account/notifications">Choose…</Button></Card.Content>
	</Card.Root>

	{#if session.site?.tutor}
		<Card.Root>
			<Card.Header>
				<Card.Title><h2>Tutor</h2></Card.Title>
				<Card.Description>Conversations are deleted 30 days after their last message, or now.</Card.Description>
			</Card.Header>
			<Card.Content>
				<Button variant="outline" disabled={busy} onclick={forget}>Delete all conversations</Button>
			</Card.Content>
		</Card.Root>
	{/if}

	<Card.Root>
		<Card.Header>
			<Card.Title><h2>Delete the account</h2></Card.Title>
			<Card.Description>Name, address, code and progress are gone at once and cannot be brought back.</Card.Description>
		</Card.Header>
		<Card.Content>
			<Button variant="destructive" class="self-start" onclick={() => (deleting = true)}>Delete my account…</Button>
		</Card.Content>
	</Card.Root>
</div>

<Dialog.Root bind:open={deleting}>
	<Dialog.Content>
		<form class="grid gap-4" onsubmit={remove}>
			<Dialog.Header>
				<Dialog.Title>Delete the account for good?</Dialog.Title>
				<Dialog.Description>
					All your code and progress is deleted.
					{#if keptBy}Your account at {keptBy} stays. This needs a sign-in of the last 15 minutes.{/if}
					Type your e-mail address to confirm.
				</Dialog.Description>
			</Dialog.Header>
			{#if error}
				<Alert.Root variant="destructive"><Alert.Description>{error}</Alert.Description></Alert.Root>
			{/if}
			<div class="grid gap-2">
				<Label for="confirm">{session.me?.email}</Label>
				<Input id="confirm" required bind:value={email} />
			</div>
			{#if session.me?.hasPassword}
				<div class="grid gap-2">
					<Label for="password">Password</Label>
					<Input id="password" type="password" autocomplete="current-password" required bind:value={password} />
				</div>
			{/if}
			<Dialog.Footer>
				<Button type="button" variant="outline" onclick={() => (deleting = false)}>Keep it</Button>
				<Button type="submit" variant="destructive" disabled={busy}>Delete everything</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
