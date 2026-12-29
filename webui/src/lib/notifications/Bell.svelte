<script lang="ts">
	// The bell in the header: how much is new, and the newest of it. On a phone it leads to
	// the page with everything.
	import BellIcon from '@lucide/svelte/icons/bell';
	import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal';
	import { onMount } from 'svelte';
	import { afterNavigate } from '$app/navigation';
	import { Button, buttonVariants } from '#lib/components/ui/button/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import Entries from './Entries.svelte';
	import { bell, List } from './list.svelte.js';
	import Nothing from './Nothing.svelte';

	const list = new List();
	let open = $state(false);
	/** Whether there was something new when it was opened. */
	let some = $state(false);
	const label = $derived(bell.count ? `Notifications, ${bell.count} new` : 'Notifications');
	const close = () => (open = false);

	async function opened(is: boolean) {
		if (!is) return;
		list.there = false;
		await list.load();
		some = bell.count > 0;
	}

	const look = () => void bell.look();
	afterNavigate(look);
	onMount(() => {
		look();
		const minute = setInterval(look, 60_000);
		return () => clearInterval(minute);
	});
</script>

<!-- Whoever comes back to the window wants to know what is new now. -->
<svelte:document onvisibilitychange={look} />

{#snippet sign()}
	<BellIcon />
	{#if bell.count}
		<span
			class="absolute top-0 right-0 min-w-4 rounded-full bg-primary px-1 text-center text-[10px] leading-4 font-semibold text-primary-foreground tabular-nums"
			aria-hidden="true">{bell.count > 99 ? '99+' : bell.count}</span
		>
	{/if}
{/snippet}

<Button variant="ghost" size="icon-sm" class="relative sm:hidden" href="/notifications" aria-label={label}>{@render sign()}</Button>
<Popover.Root bind:open onOpenChange={opened}>
	<Popover.Trigger class={[buttonVariants({ variant: 'ghost', size: 'icon-sm' }), 'relative hidden sm:inline-flex']} aria-label={label}>
		{@render sign()}
	</Popover.Trigger>
	<Popover.Content align="end" class="w-105 gap-0 p-0" aria-label="Notifications">
		<header class="flex min-h-12 items-center gap-1 border-b pr-2 pl-4">
			<h2 class="mr-auto font-semibold">Notifications</h2>
			{#if bell.count && list.entries.length}
				<Button variant="ghost" size="sm" disabled={list.busy} onclick={list.readAll}>Mark all as read</Button>
			{/if}
			<Button variant="ghost" size="icon" href="/account/notifications" aria-label="Choose what comes, and how" title="What comes, and how" onclick={close}>
				<SlidersHorizontal />
			</Button>
		</header>
		{#if !list.there}
			<div class="h-40"></div>
		{:else if some}
			<div class="max-h-[60vh] overflow-y-auto px-4 py-3"><Entries {list} most={8} left={close} /></div>
		{:else}
			<Nothing />
		{/if}
		<a href="/notifications" class="border-t py-2.5 text-center text-sm font-medium hover:bg-accent" onclick={close}>
			{some || !list.there ? 'Show all' : 'Show what you have read'}
		</a>
	</Popover.Content>
</Popover.Root>
