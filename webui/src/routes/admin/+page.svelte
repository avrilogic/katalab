<script lang="ts">
	import { onMount } from 'svelte';
	import MailTest from '#lib/mail/MailTest.svelte';
	import { setup } from '#lib/admin/setup.svelte.js';
	import { accounts, errorText } from '#lib/api.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { session } from '#lib/session.svelte.js';
	import { dollars } from '#lib/tutor/admin.js';

	let people = $state<number>();
	let error = $state('');
	onMount(async () => {
		try {
			people = (await accounts.listAccounts({})).accounts.length;
		} catch (err) {
			error = errorText(err);
		}
	});

	const s = $derived(setup.data?.settings);
	const cards = $derived([
		{ href: '/admin/accounts', title: 'Accounts', value: people === undefined ? undefined : String(people), note: 'guests not counted' },
		{
			href: '/admin/tutor',
			title: 'Tutor today (UTC)',
			value: setup.data && dollars(setup.data.costToday),
			note: s && `${s.enabled ? 'on' : 'off'}, of ${dollars(s.dayBudget)} a day`
		},
		{
			href: '/admin/tutor/pictures',
			title: 'Pictures',
			value: setup.data && String(setup.waiting.pictures),
			note: 'waiting to be published or discarded'
		},
		{ href: '/admin/tutor/reports', title: 'Reports', value: setup.data && String(setup.waiting.reports), note: 'answers called wrong or unhelpful' }
	]);

	const site = $derived(session.site);
	const server = $derived([
		{ name: 'Practising without an account', on: site?.guests },
		{ name: 'Making an account by oneself', on: site?.registration },
		{ name: 'Signing in with Google', on: site?.google },
		{ name: 'Signing in with your own identity provider', on: !!site?.idp },
		{ name: 'Sending mails', on: site?.mail },
		{ name: 'Reporting problems', on: site?.reports }
	]);
</script>

<svelte:head><title>Administration · KataLab</title></svelte:head>

<h1 class="mb-4 text-3xl font-semibold">Overview</h1>

{#each [error, setup.error].filter(Boolean) as text, i (i)}
	<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{text}</Alert.Description></Alert.Root>
{/each}

<ul class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
	{#each cards as c (c.href)}
		<li>
			<a href={c.href} class="surface block h-full p-5 transition-colors hover:bg-accent">
				<span class="block text-sm text-muted-foreground">{c.title}</span>
				<span class="block text-2xl font-semibold tabular-nums">{c.value ?? '–'}</span>
				<span class="block text-sm text-muted-foreground">{c.note ?? ''}</span>
			</a>
		</li>
	{/each}
</ul>

<section class="surface mt-6 p-5">
	<h2 class="text-xl font-semibold">This installation</h2>
	<p class="mt-1 mb-3 text-sm text-muted-foreground">Set in the configuration of the server; an identity service can also be connected <a class="underline underline-offset-4" href="/admin/idp">here</a>.</p>
	<dl class="divide-y text-sm">
		{#each server as x (x.name)}
			<div class="flex justify-between gap-4 py-2">
				<dt>{x.name}</dt>
				<dd class={x.on ? 'font-medium' : 'text-muted-foreground'}>{x.on ? 'On' : 'Off'}</dd>
			</div>
		{/each}
	</dl>
	{#if site?.mail}<MailTest />{/if}
</section>
