<script lang="ts">
	import { onMount } from 'svelte';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import * as AlertDialog from '#lib/components/ui/alert-dialog/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { errorText, practice } from '#lib/api.js';
	import type { GetConceptMapResponse } from '#lib/gen/katalab/v1/practice_pb.js';
	import { learn } from '#lib/learn/learn.svelte.js';
	import LevelBar from '#lib/practice/LevelBar.svelte';
	import { grouped, levelsById } from '#lib/practice/practice.js';
	import { session } from '#lib/session.svelte.js';
	import { when } from '#lib/format.js';

	let error = $state('');
	let map = $state.raw<GetConceptMapResponse>();
	let resetting = $state(false);

	async function load() {
		error = '';
		try {
			await learn.load();
			if (session.me) map = await practice.getConceptMap({});
		} catch (err) {
			error = errorText(err);
		}
	}
	onMount(load);

	async function reset() {
		resetting = false;
		try {
			await practice.resetConcept({ conceptId: '' });
			map = await practice.getConceptMap({});
		} catch (err) {
			error = errorText(err);
		}
	}

	const groups = $derived(grouped(learn.areas, learn.concepts));
	const levels = $derived(levelsById(map?.levels ?? []));
	const nameOf = (id: string) => learn.concepts.find((c) => c.id === id)?.name ?? id;
	const counts = $derived(new Map(learn.concepts.map((c) => [c.id, learn.courses.flatMap((k) => k.all).filter((e) => e.concepts.includes(c.id)).length])));
</script>

<svelte:head><title>Concepts · KataLab</title></svelte:head>

<h1 class="text-4xl font-semibold">{session.me ? 'Your concept map' : 'Concepts'}</h1>
<p class="mt-2 max-w-2xl text-muted-foreground">
	{#if session.me}
		How well you master each concept, from what you did in the exercises. Only you see it.
	{:else}
		The ideas the exercises train, in Rust and in C. Open one to see its exercises and explainers.
	{/if}
</p>

{#if error}
	<Alert.Root variant="destructive" class="mt-6"><Alert.Description>{error}</Alert.Description></Alert.Root>
{/if}

{#if !session.me}
	<div class="surface-solid mt-6 grid max-w-2xl gap-2 rounded-xl p-5" data-testid="teaser">
		<h2 class="text-lg font-semibold">Where do you stand?</h2>
		<p class="text-sm text-muted-foreground">
			With an account, KataLab shows for each concept how well you master it, why it thinks so, and where you can gain most.
		</p>
		{#if session.site?.registration}
			<div class="flex gap-2 pt-1">
				<Button href="/register" size="sm">Create an account</Button>
				<Button href="/login?next=/concepts" size="sm" variant="outline">Sign in</Button>
			</div>
		{/if}
	</div>
{:else if map}
	{#if map.gains.length > 0}
		<section class="surface-solid mt-6 max-w-2xl rounded-xl p-5" aria-labelledby="gains">
			<h2 id="gains" class="text-lg font-semibold">Where you can gain most</h2>
			<ol class="mt-2 grid gap-2" data-testid="gains">
				{#each map.gains as id (id)}
					<li class="text-sm">
						<a href="/concepts/{id}" class="font-medium underline underline-offset-4">{nameOf(id)}</a><span class="text-muted-foreground"
							>: {levels.get(id)?.reasons[0] ?? ''}</span
						>
					</li>
				{/each}
			</ol>
		</section>
	{:else if map.levels.length === 0}
		<p class="mt-6 max-w-2xl rounded-xl bg-muted p-5 text-sm" data-testid="empty">
			Nothing on your map yet. Run a few exercises, and it fills in.
		</p>
	{/if}
{/if}

<div class="mt-8 grid gap-10">
	{#each groups as g (g.area.id)}
		<section aria-labelledby="area-{g.area.id}">
			<h2 id="area-{g.area.id}" class="text-xl font-semibold">{g.area.name}</h2>
			<p class="mt-1 text-sm text-muted-foreground">{g.area.about}</p>
			<ul class="mt-4 grid gap-x-8 gap-y-5 sm:grid-cols-2 lg:grid-cols-3">
				{#each g.concepts as c (c.id)}
					{@const level = levels.get(c.id)}
					<li data-testid="concept-{c.id}">
						<a href="/concepts/{c.id}" class="group grid gap-2 rounded-lg p-2 -m-2 hover:bg-accent">
							<span class="flex items-baseline justify-between gap-2">
								<span class="font-semibold group-hover:underline">{c.name}</span>
								<span class="text-xs text-muted-foreground">{counts.get(c.id)} exercises</span>
							</span>
							{#if session.me}
								<LevelBar {level} name={c.name} />
								{#if level?.lastPractice}<span class="text-xs text-muted-foreground">Last practice {when(level.lastPractice)}</span>{/if}
							{/if}
						</a>
					</li>
				{/each}
			</ul>
		</section>
	{/each}
</div>

{#if session.me && map && map.levels.length > 0}
	<div class="mt-12 border-t pt-6">
		<Button variant="outline" size="sm" onclick={() => (resetting = true)}>Start the whole map again</Button>
	</div>
{/if}

<AlertDialog.Root bind:open={resetting}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>Start the whole map again?</AlertDialog.Title>
			<AlertDialog.Description>
				Every concept starts from your next actions. Solved exercises stay solved, and your code stays as it is.
			</AlertDialog.Description>
		</AlertDialog.Header>
		<AlertDialog.Footer>
			<AlertDialog.Cancel>Keep it</AlertDialog.Cancel>
			<AlertDialog.Action onclick={reset}>Start again</AlertDialog.Action>
		</AlertDialog.Footer>
	</AlertDialog.Content>
</AlertDialog.Root>
