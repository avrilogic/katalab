<script lang="ts">
	import '../app.css';
	import { Code, ConnectError } from '@connectrpc/connect';
	import { onMount } from 'svelte';
	import { mode, ModeWatcher, toggleMode } from 'mode-watcher';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import Bug from '@lucide/svelte/icons/bug';
	import ChevronDown from '@lucide/svelte/icons/chevron-down';
	import CircleUser from '@lucide/svelte/icons/circle-user';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Button, buttonVariants } from '#lib/components/ui/button/index.js';
	import { Toaster } from '#lib/components/ui/sonner/index.js';
	import ModePicker from '#lib/components/ModePicker.svelte';
	import Legal from '#lib/components/Legal.svelte';
	import SilentLine from '#lib/account/SilentLine.svelte';
	import { isAdminPath } from '#lib/admin/pages.js';
	import { accounts, errorText } from '#lib/api.js';
	import Bell from '#lib/notifications/Bell.svelte';
	import { learn } from '#lib/learn/learn.svelte.js';
	import { live } from '#lib/live.svelte.js';
	import { reporting } from '#lib/report/report.svelte.js';
	import { session } from '#lib/session.svelte.js';
	import { cn } from '#lib/utils.js';

	let { children } = $props();

	/** Pages with nothing around them. */
	const bare = $derived(
		['/login', '/register', '/confirm', '/password', '/google', '/google/undo', '/idp', '/welcome', '/account/take-back'].includes(page.url.pathname)
	);
	/** Pages that need an account. */
	const members = $derived(['/account', '/account/notifications', '/account/take-back', '/idp', '/notifications'].includes(page.url.pathname) || isAdminPath(page.url.pathname));
	const texts = $derived(['/imprint', '/privacy'].includes(page.url.pathname));
	/** The exercise page uses the whole window. */
	const wide = $derived(page.route.id === '/[course]/[...exercise]');
	/** The ribbon of the start page goes from one side of the window to the other. */
	const open = $derived(page.route.id === '/');
	let failed = $state('');
	/** Somebody is signed in here, and idp does not let them go on, or cannot be asked. */
	let stuck = $state(false);
	let ready = $state(false);

	async function load() {
		failed = live.refused = '';
		stuck = false;
		try {
			await session.load();
			// What is left stays in the browser for the next time.
			await learn.adopt().catch((err) => console.warn('work of the guest', err));
			ready = true;
		} catch (err) {
			failed = errorText(err);
			const { code, cause } = ConnectError.from(err);
			stuck = code === Code.PermissionDenied || (code === Code.Unavailable && !(cause instanceof TypeError));
		}
	}
	onMount(load);
	$effect(() => {
		if (!live.refused) return;
		failed = live.refused;
		stuck = true;
	});

	// What is saved or solved on another device shows here too.
	$effect(() => live.follow(ready ? session.me?.id : undefined));

	$effect(() => {
		if (!ready || session.me || (bare && !members) || texts) return;
		if (members || !session.site?.guests) void goto('/login?next=' + encodeURIComponent(page.url.pathname));
	});

	/** On a phone they are in the menu of the account. */
	const admin = { href: '/admin', label: 'Admin' };
	const concepts = { href: '/concepts', label: 'Concepts' };
	const nav = $derived([
		...(session.me ? [{ href: '/for-you', label: 'For you' }] : []),
		{ href: '/', label: 'Courses' },
		{ href: '/explained', label: 'Explained' },
		concepts,
		...(session.me?.isAdmin ? [admin] : [])
	]);
	/** What goes into the menu of the account on a phone, for there is no room. */
	const inMenu = (n: { href: string }) => n === admin || (n === concepts && !!session.me);

	function active(href: string) {
		const p = page.url.pathname;
		return href === '/' ? p === '/' || !!page.route.id?.startsWith('/[course]') : p === href || p.startsWith(href + '/');
	}

	// Comes with the first report, not with every page.
	const reportDialog = () => import('#lib/report/ReportDialog.svelte');

	async function signOut() {
		try {
			await accounts.signOut({});
		} finally {
			// A fresh page: nothing of this person stays in memory.
			location.assign('/');
		}
	}
</script>

<ModeWatcher disableHeadScriptInjection />
<Toaster richColors />
{#if reporting.wanted && reporting.possible}
	{#await reportDialog() then { default: ReportDialog }}<ReportDialog />{/await}
{/if}

{#if failed}
	<div class="grid min-h-screen place-content-center gap-4 p-8 text-center">
		<p class="text-muted-foreground">{failed}</p>
		<div class="flex flex-wrap justify-center gap-2">
			<Button variant="outline" onclick={load}>Try again</Button>
			{#if stuck}<Button variant="ghost" onclick={signOut}>Sign out</Button>{/if}
		</div>
	</div>
{:else if !ready}
	<!-- Only for a moment. -->
{:else if bare && (session.me || !members)}
	{@render children()}
{:else if session.me || texts || (session.site?.guests && !members)}
	<SilentLine />
	<header>
		<div class={cn('mx-auto flex items-center gap-1.5 px-4 sm:gap-6', wide ? 'h-12' : 'h-16 max-w-7xl sm:px-8')}>
			<a href="/" class="flex shrink-0 items-center gap-2 text-lg font-semibold"><img src="/mark.svg" alt="" class="size-6" /><span class="max-sm:sr-only">KataLab</span></a>
			<nav class="flex items-center text-sm sm:gap-1" aria-label="Pages">
				{#each nav as n (n.href)}
					<a
						href={n.href}
						aria-current={active(n.href) ? 'page' : undefined}
						class={cn(
							'rounded-md px-1.5 py-1.5 sm:px-3 transition-colors hover:bg-accent hover:text-accent-foreground',
							active(n.href) ? 'font-semibold' : 'text-muted-foreground',
							inMenu(n) && 'max-sm:hidden'
						)}>{n.label}</a
					>
				{/each}
			</nav>
			<div class="ml-auto flex items-center gap-1">
				{#if reporting.possible}
					<!-- On a phone: in the menu of the account and at the foot of the page. -->
					<Button variant="ghost" size="icon-sm" class="max-sm:hidden" title="Report a problem" aria-label="Report a problem" onclick={() => reporting.start()}
						><Bug /></Button
					>
				{/if}
				{#if session.me}<Bell />{/if}
				<!-- On a phone: in the menu of the account, too, if there is one. -->
				<div class={cn(session.me && 'max-sm:hidden')}><ModePicker /></div>
				{#if session.me}
					<DropdownMenu.Root>
						<DropdownMenu.Trigger class={buttonVariants({ variant: 'ghost', size: 'sm' })} aria-label="Account, {session.me.name}">
							<CircleUser class="sm:hidden" />
							<span class="hidden max-w-32 truncate sm:inline">{session.me.name}</span>
							<ChevronDown />
						</DropdownMenu.Trigger>
						<DropdownMenu.Content align="end" class="w-auto min-w-48">
							<div class="px-2 py-1.5 text-xs text-muted-foreground">{session.me.email}</div>
							<DropdownMenu.Separator />
							<DropdownMenu.Item class="sm:hidden" onSelect={() => goto(concepts.href)}>{concepts.label}</DropdownMenu.Item>
							{#if session.me.isAdmin}
								<DropdownMenu.Item class="sm:hidden" onSelect={() => goto(admin.href)}>{admin.label}</DropdownMenu.Item>
							{/if}
							<DropdownMenu.Item class="sm:hidden" onSelect={toggleMode}>{mode.current === 'dark' ? 'Light colours' : 'Dark colours'}</DropdownMenu.Item>
							<DropdownMenu.Item onSelect={() => goto('/account')}>Account</DropdownMenu.Item>
							{#if reporting.possible}<DropdownMenu.Item onSelect={() => reporting.start()}>Report a problem</DropdownMenu.Item>{/if}
							<DropdownMenu.Item onSelect={signOut}>Sign out</DropdownMenu.Item>
						</DropdownMenu.Content>
					</DropdownMenu.Root>
				{:else}
					<Button href="/login?next={encodeURIComponent(page.url.pathname)}" variant="ghost" size="sm">Sign in</Button>
					{#if session.site?.registration}<Button href="/register" size="sm" class="max-sm:hidden">Create account</Button>{/if}
				{/if}
			</div>
		</div>
	</header>
	<main class={wide ? 'lg:h-[calc(100dvh-3rem)]' : open ? 'pb-8' : 'mx-auto max-w-7xl px-4 py-6 sm:px-8'}>
		{@render children()}
		{#if !wide}<Legal class={cn('mt-12', open && 'mx-auto max-w-7xl px-4 sm:px-8')} />{/if}
	</main>
{/if}
