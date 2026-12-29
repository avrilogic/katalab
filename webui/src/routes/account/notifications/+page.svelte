<script lang="ts">
	// What somebody is told, and on which way. Every choice counts at once.
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import Check from '@lucide/svelte/icons/check';
	import { onMount } from 'svelte';
	import { toast } from 'svelte-sonner';
	import { errorText, notifications } from '#lib/api.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as RadioGroup from '#lib/components/ui/radio-group/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import type { Way, WaysPreset } from '#lib/gen/katalab/v1/notification_pb.js';
	import { iconOf, mailWays, presets } from '#lib/notifications/kinds.js';
	import { session } from '#lib/session.svelte.js';

	let now = $state.raw<{ preset: WaysPreset; ways: Way[] }>();
	let withoutMail = $state(false);
	let always = $state.raw<string[]>([]);
	let busy = $state(false);
	const ways = $derived(now?.ways.filter((w) => !w.admins || session.me?.isAdmin) ?? []);

	async function load() {
		const r = await notifications.getWays({});
		({ withoutMail, always } = r);
		now = r;
	}
	async function act(what: () => Promise<void>) {
		busy = true;
		try {
			await what();
		} catch (err) {
			toast.error(errorText(err));
			// What is shown is what counts.
			await load().catch(() => {});
		} finally {
			busy = false;
		}
	}
	onMount(() => void act(load));

	const choosePreset = (preset: WaysPreset) => act(async () => void (now = await notifications.choosePreset({ preset })));
	const choose = ({ kind, listed, mail }: Way, change: Partial<Pick<Way, 'listed' | 'mail'>>) =>
		act(async () => void (now = await notifications.chooseWay({ kind, listed, mail, ...change })));
</script>

<svelte:head><title>What comes, and how · KataLab</title></svelte:head>

<a href="/account" class="mb-2 inline-flex items-center gap-1 text-sm text-muted-foreground hover:text-foreground"><ArrowLeft class="size-4" />Account</a>
<h1 class="text-3xl font-semibold">What comes, and how</h1>
<p class="mt-1 mb-4 text-sm text-muted-foreground">Everything stands here, at the bell. You choose what comes by mail as well.</p>

{#if now}
	<div class="grid max-w-2xl gap-6">
		{#if withoutMail}
			<Alert.Root role="status">
				<Alert.Description>No mail server is set, so nothing comes by mail. What you choose counts as soon as there is one.</Alert.Description>
			</Alert.Root>
		{/if}
		{#if ways.length}
			<Card.Root>
				<Card.Header>
					<Card.Title><h2 id="how-much">How much by mail</h2></Card.Title>
					<Card.Description>To {session.me?.email}.</Card.Description>
				</Card.Header>
				<Card.Content>
					<RadioGroup.Root
						aria-labelledby="how-much"
						disabled={busy}
						bind:value={() => String(now!.preset), (id) => void choosePreset(Number(id))}
					>
						{#each presets as p (p.id)}
							<label class="flex cursor-pointer items-start gap-3 rounded-lg border p-3 text-sm has-data-checked:border-primary has-data-checked:bg-primary/5">
								<RadioGroup.Item class="mt-0.5" value={String(p.id)} />
								<span><span class="block font-medium">{p.name}</span><span class="text-muted-foreground">{p.text}</span></span>
							</label>
						{/each}
					</RadioGroup.Root>
				</Card.Content>
			</Card.Root>

			<Card.Root>
				<Card.Header>
					<Card.Title><h2>One by one</h2></Card.Title>
					<Card.Description>“Once a day” is one mail in the morning with everything since the last one. It does not come if nothing happened.</Card.Description>
				</Card.Header>
				<Card.Content>
					<div class="hidden border-b pb-2 text-xs font-medium text-muted-foreground sm:flex sm:gap-4" aria-hidden="true">
						<span class="grow"></span><span class="w-12">Here</span><span class="w-36">By mail</span>
					</div>
					<ul>
						{#each ways as way (way.kind)}
							{const { name, text } = $derived(way)}
							{const Icon = $derived(iconOf(way.kind))}
							<li class="flex items-center gap-x-4 gap-y-3 border-b max-sm:flex-wrap py-3 text-sm last:border-0 last:pb-0">
								<Icon class="size-4 shrink-0 text-muted-foreground" />
								<div class="min-w-0 grow max-sm:basis-[calc(100%-2rem)]">
									<div class="font-medium">{name}</div>
									<div class="text-muted-foreground">{text}</div>
								</div>
								<label class="flex shrink-0 items-center gap-2 max-sm:ml-8 sm:w-12">
									<Switch aria-label="{name}, in the list here" disabled={busy} bind:checked={() => way.listed, (listed) => void choose(way, { listed })} />
									<span class="sm:hidden">Here</span>
								</label>
								<Select.Root
									type="single"
									disabled={busy}
									bind:value={() => String(way.mail), (mail) => void (Number(mail) !== way.mail && choose(way, { mail: Number(mail) }))}
								>
									<Select.Trigger class="w-36 shrink-0 max-sm:ml-auto" aria-label="{name}, by mail">{mailWays[way.mail]}</Select.Trigger>
									<Select.Content>
										{#each way.mails as m (m)}<Select.Item value={String(m)}>{mailWays[m]}</Select.Item>{/each}
									</Select.Content>
								</Select.Root>
							</li>
						{/each}
					</ul>
				</Card.Content>
			</Card.Root>
		{/if}

		<Card.Root>
			<Card.Header>
				<Card.Title><h2>Always by mail, at once</h2></Card.Title>
				<Card.Description>Nobody can switch these off. Whoever got into your account would do that first.</Card.Description>
			</Card.Header>
			<Card.Content>
				<ul class="grid gap-2 text-sm">
					{#each always as what (what)}<li class="flex gap-2"><Check class="mt-0.5 size-4 shrink-0 text-primary" />{what}</li>{/each}
				</ul>
			</Card.Content>
		</Card.Root>
	</div>
{/if}
