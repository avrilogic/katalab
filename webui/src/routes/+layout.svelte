<script lang="ts">
	import '../app.css';
	import { onMount } from 'svelte';
	import { Code, ConnectError } from '@connectrpc/connect';
	import { ModeWatcher } from 'mode-watcher';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import ChevronDown from '@lucide/svelte/icons/chevron-down';
	import CircleUser from '@lucide/svelte/icons/circle-user';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Button, buttonVariants } from '#lib/components/ui/button/index.js';
	import { Toaster } from '#lib/components/ui/sonner/index.js';
	import ThemePicker from '#lib/components/ThemePicker.svelte';
	import { accounts, errorText } from '#lib/api.js';
	import { session } from '#lib/session.svelte.js';
	import { defaultTheme } from '#lib/themes.js';
	import { cn } from '#lib/utils.js';

	let { children } = $props();

	const signingIn = $derived(page.url.pathname === '/login');
	let failed = $state('');

	async function load() {
		failed = '';
		try {
			await session.load();
		} catch (err) {
			// api.ts sends an unknown visitor to /login; anything else is shown.
			if (ConnectError.from(err).code !== Code.Unauthenticated) failed = errorText(err);
		}
	}

	onMount(() => {
		if (!signingIn) load();
	});

	const nav = $derived([
		{ href: '/', label: 'Notices' },
		...(session.me?.isAdmin ? [{ href: '/accounts', label: 'Accounts' }] : [])
	]);

	function active(href: string) {
		const p = page.url.pathname;
		return href === '/' ? p === '/' || p.startsWith('/notices') : p.startsWith(href);
	}

	async function signOut() {
		try {
			await accounts.signOut({});
		} finally {
			await goto('/login');
			session.me = null;
		}
	}
</script>

<ModeWatcher {defaultTheme} disableHeadScriptInjection />
<Toaster richColors />

{#if signingIn}
	{@render children()}
{:else if failed}
	<div class="grid min-h-screen place-content-center gap-4 p-8 text-center">
		<p class="text-muted-foreground">{failed}</p>
		<Button variant="outline" onclick={load}>Try again</Button>
	</div>
{:else if session.me}
	<header class="border-b bg-card">
		<div class="mx-auto flex h-14 max-w-5xl items-center gap-3 px-4 sm:gap-6">
			<a href="/" class="font-semibold tracking-tight">katalab</a>
			<nav class="flex items-center gap-1 text-sm">
				{#each nav as n (n.href)}
					<a
						href={n.href}
						aria-current={active(n.href) ? 'page' : undefined}
						class={cn(
							'rounded-md px-2 py-1.5 sm:px-3 transition-colors hover:bg-accent hover:text-accent-foreground',
							active(n.href) ? 'bg-accent font-medium text-accent-foreground' : 'text-muted-foreground'
						)}>{n.label}</a
					>
				{/each}
			</nav>
			<div class="ml-auto flex items-center gap-1">
				<ThemePicker />
				<DropdownMenu.Root>
					<DropdownMenu.Trigger class={buttonVariants({ variant: 'ghost', size: 'sm' })} aria-label="Account">
						<CircleUser class="sm:hidden" />
						<span class="hidden max-w-32 truncate sm:inline">{session.me.name}</span>
						<ChevronDown />
					</DropdownMenu.Trigger>
					<DropdownMenu.Content align="end" class="w-auto min-w-48">
						<div class="px-2 py-1.5 text-xs text-muted-foreground">{session.me.email}</div>
						<DropdownMenu.Separator />
						<DropdownMenu.Item onSelect={() => goto('/account')}>Password</DropdownMenu.Item>
						<DropdownMenu.Item onSelect={() => goto('/themes')}>Themes</DropdownMenu.Item>
						<DropdownMenu.Item onSelect={signOut}>Sign out</DropdownMenu.Item>
					</DropdownMenu.Content>
				</DropdownMenu.Root>
			</div>
		</div>
	</header>
	<main class="mx-auto max-w-5xl px-4 py-6">
		{@render children()}
	</main>
{/if}
