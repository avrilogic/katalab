<script lang="ts">
	import { untrack } from 'svelte';
	import { page } from '$app/state';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { groups } from '#lib/admin/pages.js';
	import { setup } from '#lib/admin/setup.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import { cn } from '#lib/utils.js';

	let { children } = $props();

	let list = $state<HTMLElement>();

	// The server decides who may do what; this only spares others the sight.
	const allowed = $derived(!!session.me?.isAdmin);

	// Not afterNavigate: who is here is known only after the first page has come.
	$effect(() => {
		void page.url.pathname;
		if (allowed) untrack(setup.load);
	});
	$effect(() => {
		void page.url.pathname;
		// On a phone the pages are a strip that can be wider than the window.
		const current = list?.querySelector<HTMLElement>('[aria-current]');
		if (list && current) list.scrollLeft = current.offsetLeft - (list.clientWidth - current.offsetWidth) / 2;
	});
</script>

{#if !allowed}
	<div class="surface mx-auto mt-12 grid max-w-md justify-items-start gap-4 p-6">
		<h1 class="text-2xl font-semibold">Only for admins</h1>
		<p class="text-muted-foreground">Your account may not open this page.</p>
		<Button href="/" variant="outline">To the courses</Button>
	</div>
{:else}
	<div class="grid gap-x-8 gap-y-5 lg:grid-cols-[13rem_minmax(0,1fr)]">
		<nav
			bind:this={list}
			aria-label="Administration"
			class="surface relative flex min-w-0 gap-1 self-start overflow-x-auto p-2 text-sm lg:sticky lg:top-6 lg:flex-col"
		>
			{#each groups as g (g.title)}
				{#if g.title}
					<p class="shrink-0 self-center border-l pr-1 pl-3 text-xs text-muted-foreground lg:mt-2 lg:self-start lg:border-l-0 lg:px-3 lg:py-1">
						{g.title}
					</p>
				{/if}
				{#each g.pages as p (p.href)}
					{@const current = page.url.pathname === p.href}
					{@const waiting = p.waiting ? setup.waiting[p.waiting] : 0}
					<a
						href={p.href}
						aria-current={current ? 'page' : undefined}
						class={cn(
							'flex shrink-0 items-center gap-2 rounded-md px-3 py-1.5 whitespace-nowrap transition-colors hover:bg-accent hover:text-accent-foreground',
							current && 'bg-accent font-medium text-accent-foreground'
						)}
					>
						{p.label}
						{#if waiting}<Badge variant="secondary" class="lg:ml-auto">{waiting}<span class="sr-only"> waiting</span></Badge>{/if}
					</a>
				{/each}
			{/each}
		</nav>
		<div class="min-w-0">{@render children()}</div>
	</div>
{/if}
