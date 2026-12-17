<script lang="ts">
	import BookOpen from '@lucide/svelte/icons/book-open';
	import { page } from '$app/state';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import * as AlertDialog from '#lib/components/ui/alert-dialog/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { errorText, practice } from '#lib/api.js';
	import type { ConceptLevel } from '#lib/gen/katalab/v1/practice_pb.js';
	import { learn } from '#lib/learn/learn.svelte.js';
	import StateMark from '#lib/learn/StateMark.svelte';
	import LevelBar from '#lib/practice/LevelBar.svelte';
	import { exercisesOf, explainersAbout } from '#lib/practice/practice.js';
	import { session } from '#lib/session.svelte.js';
	import { when } from '#lib/format.js';

	const id = $derived(page.params.id ?? '');
	let error = $state('');
	let level = $state.raw<ConceptLevel>();
	let loaded = $state(false);
	let resetting = $state(false);

	async function load(concept: string) {
		error = '';
		try {
			if (!learn.loaded) await learn.load();
			if (session.me) level = (await practice.getConceptMap({})).levels.find((l) => l.conceptId === concept);
		} catch (err) {
			error = errorText(err);
		}
		loaded = true;
	}
	$effect(() => {
		void load(id);
	});

	async function reset() {
		resetting = false;
		try {
			await practice.resetConcept({ conceptId: id });
			await load(id);
		} catch (err) {
			error = errorText(err);
		}
	}

	const concept = $derived(learn.concepts.find((c) => c.id === id));
	const area = $derived(learn.areas.find((a) => a.id === concept?.area));
	const courses = $derived(exercisesOf(id, learn.courses));
	const explained = $derived(explainersAbout(id, learn.explainerConcepts));
</script>

<svelte:head><title>{concept?.name ?? 'Concept'} · KataLab</title></svelte:head>

<a href="/concepts" class="text-sm text-muted-foreground underline-offset-4 hover:underline">{session.me ? 'Concept map' : 'Concepts'}</a>

{#if error}
	<Alert.Root variant="destructive" class="mt-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
{/if}

{#if concept}
	<h1 class="mt-2 text-4xl font-semibold">{concept.name}</h1>
	<p class="mt-1 text-sm text-muted-foreground">{area?.name}</p>
	<p class="mt-4 max-w-2xl text-lg">{concept.explanation}</p>

	{#if session.me}
		<section class="surface-solid mt-6 grid max-w-2xl gap-3 rounded-xl p-5" aria-labelledby="where" data-testid="level">
			<h2 id="where" class="text-lg font-semibold">Where you stand</h2>
			<LevelBar {level} name={concept.name} />
			{#if level}
				<ul class="grid list-disc gap-1 pl-5 text-sm" data-testid="reasons">
					{#each level.reasons as r, i (i)}<li>{r}</li>{/each}
				</ul>
				<p class="text-xs text-muted-foreground">Last practice {when(level.lastPractice)}</p>
				<div><Button variant="outline" size="sm" onclick={() => (resetting = true)}>Start this concept again</Button></div>
			{:else if loaded}
				<p class="text-sm text-muted-foreground">You have not practised it yet. Run one of the exercises below.</p>
			{/if}
		</section>
	{:else}
		<p class="mt-6 max-w-2xl text-sm text-muted-foreground" data-testid="teaser">
			<a href="/register" class="underline underline-offset-4">Create an account</a> to see how well you master it.
		</p>
	{/if}

	{#if explained.length > 0}
		<section class="mt-10" aria-labelledby="explained">
			<h2 id="explained" class="text-xl font-semibold">Explained</h2>
			<div class="mt-3 grid max-w-2xl gap-2">
				{#each explained as e (e.id)}
					<a href="/explained/{e.id}" class="flex items-center gap-3 rounded-lg bg-muted px-3 py-2.5 text-sm hover:bg-accent">
						<BookOpen class="size-4 shrink-0" />
						<span class="font-semibold">{e.question}</span>
					</a>
				{/each}
			</div>
		</section>
	{/if}

	<section class="mt-10" aria-labelledby="exercises">
		<h2 id="exercises" class="text-xl font-semibold">Exercises</h2>
		{#if courses.length === 0 && learn.loaded}
			<p class="mt-2 text-sm text-muted-foreground">No exercise trains it yet.</p>
		{/if}
		<div class="mt-3 grid gap-8 md:grid-cols-2">
			{#each courses as c (c.course.id)}
				<div data-testid="course-{c.course.id}">
					<h3 class="font-semibold">{c.course.name}</h3>
					<ul class="mt-2 grid gap-1">
						{#each c.exercises as t (t.exercise.id)}
							<li>
								<a href="/{t.exercise.id}" class="flex items-center gap-2 rounded-md px-2 py-1.5 text-sm hover:bg-accent">
									<StateMark state={t.exercise.state} />
									<span class="font-mono">{t.exercise.name}</span>
									<span class="text-xs text-muted-foreground">{t.exercise.lesson}{t.main ? '' : ', on the side'}</span>
								</a>
							</li>
						{/each}
					</ul>
				</div>
			{/each}
		</div>
	</section>
{:else if learn.loaded}
	<h1 class="mt-2 text-4xl font-semibold">No such concept</h1>
	<p class="mt-2 text-muted-foreground">There is no concept "{id}". <a href="/concepts" class="underline underline-offset-4">All concepts</a></p>
{/if}

<AlertDialog.Root bind:open={resetting}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>Start {concept?.name} again?</AlertDialog.Title>
			<AlertDialog.Description>
				The level starts from your next actions. Solved exercises stay solved, and your code stays as it is.
			</AlertDialog.Description>
		</AlertDialog.Header>
		<AlertDialog.Footer>
			<AlertDialog.Cancel>Keep it</AlertDialog.Cancel>
			<AlertDialog.Action onclick={reset}>Start again</AlertDialog.Action>
		</AlertDialog.Footer>
	</AlertDialog.Content>
</AlertDialog.Root>
