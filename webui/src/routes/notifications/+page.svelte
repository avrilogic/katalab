<script lang="ts">
	import CheckCheck from '@lucide/svelte/icons/check-check';
	import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as ToggleGroup from '#lib/components/ui/toggle-group/index.js';
	import Entries from '#lib/notifications/Entries.svelte';
	import { bell, List } from '#lib/notifications/list.svelte.js';
	import Nothing from '#lib/notifications/Nothing.svelte';

	const onlyNew = $derived(page.url.searchParams.get('show') === 'new');
	const list = new List();
	onMount(() => void list.load(onlyNew));

	function show(what: string) {
		// Pressing the one that is chosen would leave none.
		if (what !== 'all' && what !== 'new') return;
		void goto(what === 'new' ? '?show=new' : '/notifications', { replace: true, reset: false });
		void list.load(what === 'new');
	}
</script>

<svelte:head><title>Notifications · KataLab</title></svelte:head>

<div class="mb-4 flex flex-wrap items-center gap-2">
	<h1 class="mr-auto text-3xl font-semibold">Notifications</h1>
	{#if bell.count && list.entries.length}
		<Button variant="ghost" disabled={list.busy} onclick={list.readAll}><CheckCheck /> Mark all as read</Button>
	{/if}
	<Button variant="ghost" href="/account/notifications"><SlidersHorizontal /> What comes, and how</Button>
</div>

<div class="max-w-2xl">
	<ToggleGroup.Root type="single" variant="outline" class="mb-4 bg-card" aria-label="What to show" bind:value={() => (onlyNew ? 'new' : 'all'), show}>
		<ToggleGroup.Item value="all">All</ToggleGroup.Item>
		<ToggleGroup.Item value="new">{bell.count ? `New, ${bell.count}` : 'New'}</ToggleGroup.Item>
	</ToggleGroup.Root>
	{#if list.there}
		{#if list.entries.length}
			<div class="surface px-4 py-3"><Entries {list} /></div>
		{:else}
			<div class="surface">
				{#if onlyNew}<Nothing text="You have seen everything." />{:else}<Nothing title="Nothing here yet" />{/if}
			</div>
		{/if}
		<div class="mt-3 flex items-center justify-between gap-4 text-sm text-muted-foreground">
			Kept for 90 days.
			{#if list.more}<Button variant="outline" size="sm" disabled={list.busy} onclick={list.older}>Show older ones</Button>{/if}
		</div>
	{/if}
</div>
