<script lang="ts">
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { accounts, errorText } from '#lib/api.js';

	let current = $state('');
	let next = $state('');
	let busy = $state(false);

	async function submit(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		try {
			await accounts.changePassword({ currentPassword: current, newPassword: next });
			current = next = '';
			toast.success('Password changed; other browsers are signed out');
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = false;
		}
	}
</script>

<svelte:head><title>Password · KataLab</title></svelte:head>

<Card.Root class="max-w-md">
	<Card.Header>
		<Card.Title><h1>Change password</h1></Card.Title>
		<Card.Description>Every other browser is signed out.</Card.Description>
	</Card.Header>
	<Card.Content>
		<form class="grid gap-4" onsubmit={submit}>
			<div class="grid gap-2">
				<Label for="current">Current password</Label>
				<Input id="current" type="password" autocomplete="current-password" required bind:value={current} />
			</div>
			<div class="grid gap-2">
				<Label for="next">New password (at least 12 characters)</Label>
				<Input id="next" type="password" required minlength={12} maxlength={200} bind:value={next} />
			</div>
			<Button type="submit" class="justify-self-start" disabled={busy}>Change password</Button>
		</form>
	</Card.Content>
</Card.Root>
