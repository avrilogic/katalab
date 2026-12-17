<script lang="ts">
	import { onMount } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import { errorText, practice } from '#lib/api.js';
	import { learn } from '#lib/learn/learn.svelte.js';
	import { noFill } from '#lib/no-fill.js';
	import { grouped } from './practice.js';
	import { importanceWords, languages, minuteChoices } from './today.js';
	import { cn } from '#lib/utils.js';

	let importance = $state<Record<string, number>>({});
	let minutes = $state(20);
	let language = $state('both');
	let streak = $state(true);
	let version = $state(0n);
	let loaded = $state(false);
	let busy = $state(false);

	onMount(async () => {
		try {
			if (!learn.loaded) await learn.load();
			const res = await practice.getProfile({});
			importance = { ...res.profile!.importance };
			minutes = res.profile!.minutes;
			language = res.profile!.language;
			streak = res.profile!.streak;
			version = res.version;
			loaded = true;
		} catch (err) {
			toast.error(errorText(err));
		}
	});

	const areas = $derived(grouped(learn.areas, learn.concepts).map((g) => g.area));
	const of = (area: string) => importance[area] ?? 2;

	async function save(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		try {
			const full = Object.fromEntries(areas.map((a) => [a.id, of(a.id)]));
			version = (await practice.saveProfile({ profile: { importance: full, minutes, language, streak }, version })).version;
			toast.success('Saved; your list for today follows');
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = false;
		}
	}
</script>

{#if loaded}
	<form class="grid gap-5" onsubmit={save} data-testid="priorities">
		{#each areas as a (a.id)}
			<div class="grid gap-1.5">
				<div class="flex items-baseline justify-between gap-3">
					<label for="importance-{a.id}" class="text-sm font-medium">{a.name}</label>
					<span class="text-xs text-muted-foreground" aria-hidden="true">{importanceWords[of(a.id)]}</span>
				</div>
				<input
					{...noFill()}
					id="importance-{a.id}"
					type="range"
					min="0"
					max="4"
					step="1"
					class="w-full accent-primary"
					value={of(a.id)}
					oninput={(e) => (importance[a.id] = Number(e.currentTarget.value))}
					aria-valuetext={importanceWords[of(a.id)]}
				/>
				<p class="text-xs text-muted-foreground">{a.about}</p>
			</div>
		{/each}

		<fieldset class="grid gap-2">
			<legend class="mb-2 text-sm font-medium">Time a day</legend>
			<div class="flex gap-2">
				{#each minuteChoices as m (m)}
					<Button type="button" size="sm" variant={minutes === m ? 'default' : 'outline'} aria-pressed={minutes === m} onclick={() => (minutes = m)}
						>{m} minutes</Button
					>
				{/each}
			</div>
		</fieldset>

		<fieldset class="grid gap-2">
			<legend class="mb-2 text-sm font-medium">Language</legend>
			<div class="flex gap-2">
				{#each languages as l (l.id)}
					<Button
						type="button"
						size="sm"
						variant={language === l.id ? 'default' : 'outline'}
						aria-pressed={language === l.id}
						onclick={() => (language = l.id)}>{l.name}</Button
					>
				{/each}
			</div>
		</fieldset>

		<div class="flex items-center gap-3">
			<Switch id="streak" bind:checked={streak} />
			<label for="streak" class="text-sm">
				<span class="font-medium">Show my streak</span>
				<span class="block text-xs text-muted-foreground">Days in a row with your list done, one free day a week. Never a mail or a message about it.</span>
			</label>
		</div>

		<div class={cn('flex gap-2')}>
			<Button type="submit" disabled={busy}>Save</Button>
		</div>
	</form>
{/if}
