<script lang="ts">
	import { onMount } from 'svelte';
	import { toast } from 'svelte-sonner';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { errorText, practice } from '#lib/api.js';

	let text = $state('');
	let error = $state('');
	let busy = $state(false);

	onMount(async () => {
		try {
			text = (await practice.getPracticeSettings({})).intervals.join(', ');
		} catch (err) {
			error = errorText(err);
		}
	});

	async function save(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		try {
			const intervals = text
				.split(/[,\s]+/)
				.filter(Boolean)
				.map(Number);
			await practice.savePracticeSettings({ intervals });
			toast.success('Saved; the next reviews follow');
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = false;
		}
	}
</script>

<svelte:head><title>Practice · Admin · KataLab</title></svelte:head>

<h1 class="mb-6 text-3xl font-semibold">Practice</h1>
{#if error}<Alert.Root variant="destructive" class="mb-6"><Alert.Description>{error}</Alert.Description></Alert.Root>{/if}

<Card.Root class="max-w-xl">
	<Card.Header>
		<Card.Title><h2>Review intervals</h2></Card.Title>
		<Card.Description>
			Days until a solved exercise comes back on For You, one per step. A review passed at its first run moves one step on, a failed one starts again at
			the first. Solved with three runs or more begins at the first step, at the second run at the second, at once at the third.
		</Card.Description>
	</Card.Header>
	<Card.Content>
		<form class="grid gap-3" onsubmit={save}>
			<Label for="intervals">Days, separated by commas</Label>
			<Input id="intervals" bind:value={text} inputmode="numeric" />
			<div><Button type="submit" disabled={busy}>Save</Button></div>
		</form>
	</Card.Content>
</Card.Root>
