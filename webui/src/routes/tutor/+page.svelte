<script lang="ts">
	import { onMount } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { errorText, tutorAdmin } from '#lib/api.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import { when } from '#lib/format.js';
	import type { GetTutorAdminResponse, TutorSum } from '#lib/gen/katalab/v1/tutor_pb.js';
	import { dollars, fromField, toField } from '#lib/tutor/admin.js';
	import Answer from '#lib/tutor/Answer.svelte';
	import FunctionSettings from '#lib/tutor/FunctionSettings.svelte';
	import PictureSettings from '#lib/tutor/PictureSettings.svelte';
	import ModelSettings from '#lib/tutor/ModelSettings.svelte';
	import { piecesOf } from '#lib/tutor/text.js';

	let data = $state.raw<GetTutorAdminResponse>();
	const waiting = $derived(data?.pictures.filter((p) => !p.published).length ?? 0);
	let error = $state('');
	let busy = $state(false);
	let limits = $state({ perMinute: 0, perDay: 0, perAddressDay: 0, day: '', month: '' });

	async function load() {
		try {
			data = await tutorAdmin.getTutorAdmin({});
			const s = data.settings!;
			limits = { perMinute: s.perMinute, perDay: s.perDay, perAddressDay: s.perAddressDay, day: toField(s.dayBudget), month: toField(s.monthBudget) };
			error = '';
		} catch (err) {
			error = errorText(err);
		}
	}
	onMount(load);

	async function act(what: () => Promise<unknown>, done?: string) {
		busy = true;
		try {
			await what();
			if (done) toast.success(done);
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			await load();
			busy = false;
		}
	}

	// The switch changes nothing but itself, not what stands in the fields.
	const turn = (enabled: boolean) =>
		act(() => tutorAdmin.saveTutorSettings({ settings: { ...data!.settings!, enabled } }), enabled ? 'The tutor is on' : 'The tutor is off');

	function saveLimits(e: SubmitEvent) {
		e.preventDefault();
		const [dayBudget, monthBudget] = [fromField(limits.day), fromField(limits.month)];
		if (dayBudget === undefined || monthBudget === undefined) {
			toast.error('A budget is a number like 5 or 0.50');
			return;
		}
		const { perMinute, perDay, perAddressDay } = limits;
		const enabled = data!.settings!.enabled;
		void act(() => tutorAdmin.saveTutorSettings({ settings: { enabled, perMinute, perDay, perAddressDay, dayBudget, monthBudget } }), 'Saved');
	}

	const share = (part: bigint, all: bigint) => (all > 0n ? Math.min(100, (Number(part) / Number(all)) * 100) : 0);
	const most = (list: TutorSum[]) => list.reduce((m, s) => (s.cost > m ? s.cost : m), 0n);
</script>

<svelte:head><title>Tutor · KataLab</title></svelte:head>

{#snippet bars(title: string, list: TutorSum[])}
	<section class="surface p-5">
		<h3 class="mb-3 font-semibold">{title}</h3>
		<ul class="grid gap-2 text-sm">
			{#each list as s (s.name)}
				<li class="grid grid-cols-[minmax(0,1fr)_auto] gap-x-3">
					<span class="truncate">{s.name}</span>
					<span class="tabular-nums">{dollars(s.cost)} <span class="text-muted-foreground">for {s.answers}</span></span>
					<span class="col-span-2 mt-1 h-1.5 rounded-full bg-primary" style:width="{Math.max(1, share(s.cost, most(list)))}%"></span>
				</li>
			{:else}
				<li class="text-muted-foreground">Nothing yet.</li>
			{/each}
		</ul>
	</section>
{/snippet}

{#snippet budget(title: string, used: bigint, all: bigint)}
	<div class="surface p-5">
		<p class="text-sm text-muted-foreground">{title}</p>
		<p class="text-2xl font-semibold tabular-nums">{dollars(used)} <span class="text-base font-normal">of {dollars(all)}</span></p>
		<div class="mt-3 h-2 overflow-hidden rounded-full bg-muted">
			<div class="h-full rounded-full {share(used, all) >= 80 ? 'bg-destructive' : 'bg-primary'}" style:width="{share(used, all)}%"></div>
		</div>
	</div>
{/snippet}

<h1 class="mb-4 text-3xl font-semibold">Tutor</h1>

{#if error}
	<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
{/if}

{#if data?.settings}
	{@const s = data.settings}
	<div class="surface mb-6 flex items-center gap-3 p-5">
		<Switch id="on" checked={s.enabled} disabled={busy} onCheckedChange={turn} />
		<Label for="on" class="text-base">{s.enabled ? 'On: members can ask' : 'Off: nobody sees the tutor'}</Label>
	</div>

	<Tabs.Root value="usage">
		<Tabs.List class="mb-4 max-w-full justify-start overflow-x-auto">
			<Tabs.Trigger value="usage">Usage</Tabs.Trigger>
			<Tabs.Trigger value="functions">Functions</Tabs.Trigger>
			<Tabs.Trigger value="models">Models</Tabs.Trigger>
			<Tabs.Trigger value="pictures"
				>Pictures{#if waiting}<Badge variant="secondary">{waiting}</Badge>{/if}</Tabs.Trigger
			>
			<Tabs.Trigger value="reports"
				>Reports{#if data.reports.length}<Badge variant="secondary">{data.reports.length}</Badge>{/if}</Tabs.Trigger
			>
		</Tabs.List>

		<Tabs.Content value="usage" class="grid gap-4">
			<div class="grid gap-4 sm:grid-cols-2">
				{@render budget('Today (UTC)', data.costToday, s.dayBudget)}
				{@render budget('This month', data.costMonth, s.monthBudget)}
			</div>
			<form class="surface grid gap-4 p-5" onsubmit={saveLimits}>
				<h3 class="font-semibold">Limits</h3>
				<div class="grid gap-4 sm:grid-cols-3 lg:grid-cols-5">
					<div class="grid gap-2">
						<Label for="l-day">Dollars a day</Label>
						<Input id="l-day" required inputmode="decimal" bind:value={limits.day} />
					</div>
					<div class="grid gap-2">
						<Label for="l-month">Dollars a month</Label>
						<Input id="l-month" required inputmode="decimal" bind:value={limits.month} />
					</div>
					<div class="grid gap-2">
						<Label for="l-minute">Per person and minute</Label>
						<Input id="l-minute" type="number" min={1} required bind:value={limits.perMinute} />
					</div>
					<div class="grid gap-2">
						<Label for="l-person">Per person and day</Label>
						<Input id="l-person" type="number" min={1} required bind:value={limits.perDay} />
					</div>
					<div class="grid gap-2">
						<Label for="l-address">Per network and day</Label>
						<Input id="l-address" type="number" min={1} required bind:value={limits.perAddressDay} />
					</div>
				</div>
				<Button type="submit" class="justify-self-start" disabled={busy}>Save limits</Button>
			</form>
			<h2 class="mt-2 text-xl font-semibold">The last 30 days</h2>
			<div class="grid items-start gap-4 lg:grid-cols-3">
				{@render bars('By day', data.days)}
				{@render bars('By function', data.byFunction)}
				{@render bars('By model', data.byModel)}
			</div>
			<section class="surface p-5">
				<h3 class="mb-3 font-semibold">Accounts that ask most</h3>
				<ul class="divide-y text-sm">
					{#each data.accounts as a (a.accountId)}
						<li class="flex flex-wrap items-center gap-x-4 gap-y-1 py-2">
							<span class="mr-auto wrap-anywhere">{a.email} {#if a.blocked}<Badge variant="secondary">Blocked</Badge>{/if}</span>
							<span class="tabular-nums">{dollars(a.cost)} <span class="text-muted-foreground">for {a.answers}</span></span>
							<Button
								size="sm"
								variant="outline"
								disabled={busy}
								onclick={() => act(() => tutorAdmin.blockFromTutor({ accountId: a.accountId, blocked: !a.blocked }))}
								>{a.blocked ? 'Let ask again' : 'Block'}</Button
							>
						</li>
					{:else}
						<li class="text-muted-foreground">Nobody yet.</li>
					{/each}
				</ul>
			</section>
		</Tabs.Content>

		<Tabs.Content value="functions"><FunctionSettings {data} reload={load} /></Tabs.Content>
		<Tabs.Content value="models"><ModelSettings {data} reload={load} /></Tabs.Content>
		<Tabs.Content value="pictures"><PictureSettings {data} reload={load} /></Tabs.Content>

		<Tabs.Content value="reports" class="grid gap-4">
			{#each data.reports as r (r.messageId)}
				<article class="surface grid gap-3 p-5">
					<p class="text-sm text-muted-foreground">
						<a class="underline underline-offset-4" href="/{r.exerciseId}">{r.exerciseId}</a>, {when(r.createdAt)}
					</p>
					<p class="font-medium whitespace-pre-line">{r.question}</p>
					<Answer pieces={piecesOf(r.answer)} />
					<Button
						size="sm"
						variant="outline"
						class="justify-self-start"
						disabled={busy}
						onclick={() => act(() => tutorAdmin.dismissTutorReport({ messageId: r.messageId }))}>Done</Button
					>
				</article>
			{:else}
				<p class="surface p-6">No answer was reported.</p>
			{/each}
		</Tabs.Content>
	</Tabs.Root>
{/if}
