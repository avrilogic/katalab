<script lang="ts">
	import { toast } from 'svelte-sonner';
	import { setup } from '#lib/admin/setup.svelte.js';
	import { tutorAdmin } from '#lib/api.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import type { TutorSum } from '#lib/gen/katalab/v1/tutor_pb.js';
	import { dollars, fromField, toField } from '#lib/tutor/admin.js';

	const data = $derived(setup.data!);
	const busy = $derived(setup.busy);
	let limits = $state({ perMinute: 0, perDay: 0, perAddressDay: 0, reviewWeight: 3, day: '', month: '' });

	// The fields show what holds, also after somebody else has changed it.
	$effect.pre(() => {
		const s = data.settings!;
		limits = { perMinute: s.perMinute, perDay: s.perDay, perAddressDay: s.perAddressDay, reviewWeight: s.reviewWeight, day: toField(s.dayBudget), month: toField(s.monthBudget) };
	});

	// The switch changes nothing but itself, not what stands in the fields.
	const turn = (enabled: boolean) =>
		setup.act(() => tutorAdmin.saveTutorSettings({ settings: { ...data.settings!, enabled } }), enabled ? 'The tutor is on' : 'The tutor is off');

	function saveLimits(e: SubmitEvent) {
		e.preventDefault();
		const [dayBudget, monthBudget] = [fromField(limits.day), fromField(limits.month)];
		if (dayBudget === undefined || monthBudget === undefined) {
			toast.error('A budget is a number like 5 or 0.50');
			return;
		}
		const { perMinute, perDay, perAddressDay, reviewWeight } = limits;
		const enabled = data.settings!.enabled;
		void setup.act(
			() => tutorAdmin.saveTutorSettings({ settings: { enabled, perMinute, perDay, perAddressDay, reviewWeight, dayBudget, monthBudget } }),
			'Saved'
		);
	}

	const share = (part: bigint, all: bigint) => (all > 0n ? Math.min(100, (Number(part) / Number(all)) * 100) : 0);
	const most = (list: TutorSum[]) => list.reduce((m, s) => (s.cost > m ? s.cost : m), 0n);
</script>

<svelte:head><title>Usage and limits · Tutor · KataLab</title></svelte:head>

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

<h1 class="mb-4 text-3xl font-semibold">Usage and limits</h1>

<div class="surface mb-6 flex items-center gap-3 p-5">
	<Switch id="on" checked={data.settings!.enabled} disabled={busy} onCheckedChange={turn} />
	<Label for="on" class="text-base">{data.settings!.enabled ? 'On: members can ask' : 'Off: nobody sees the tutor'}</Label>
</div>

<div class="grid gap-4">
	<div class="grid gap-4 sm:grid-cols-2">
		{@render budget('Today (UTC)', data.costToday, data.settings!.dayBudget)}
		{@render budget('This month', data.costMonth, data.settings!.monthBudget)}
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
			<div class="grid gap-2">
				<Label for="l-review">A design review counts as</Label>
				<Input id="l-review" type="number" min={1} max={10} required bind:value={limits.reviewWeight} />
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
						onclick={() => setup.act(() => tutorAdmin.blockFromTutor({ accountId: a.accountId, blocked: !a.blocked }))}
						>{a.blocked ? 'Let ask again' : 'Block'}</Button
					>
				</li>
			{:else}
				<li class="text-muted-foreground">Nobody yet.</li>
			{/each}
		</ul>
	</section>
</div>
