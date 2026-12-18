<script lang="ts">
	import { onMount } from 'svelte';
	import Check from '@lucide/svelte/icons/check';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Progress } from '#lib/components/ui/progress/index.js';
	import { errorText } from '#lib/api.js';
	import { WorkState } from '#lib/gen/katalab/v1/course_pb.js';
	import { beltOf, nextBelt } from '#lib/learn/belt.js';
	import { learn, entryOf, solvedOf, type Course, type Lesson } from '#lib/learn/learn.svelte.js';
	import Cards from '#lib/explain/Cards.svelte';
	import { explainers } from '#lib/explain/explainers.js';
	import Ribbon, { type Stop } from '#lib/silk/Ribbon.svelte';
	import { cn } from '#lib/utils.js';

	let error = $state('');
	onMount(() => {
		learn.load().catch((err) => (error = errorText(err)));
	});

	const begun = (c: Course) => c.all.some((e) => e.state !== WorkState.UNTOUCHED);
	// The course of the last visit comes first; its lessons lie on the ribbon.
	const sorted = $derived([...learn.courses].sort((a, b) => Number(b.id === learn.latest) - Number(a.id === learn.latest)));
	const course = $derived(sorted[0]);
	const solved = $derived(course ? solvedOf(course.all) : 0);
	const finished = $derived(!!course && solved === course.all.length);
	/** The course the button leads to: the next one, when this one is finished. */
	const goal = $derived(finished ? (sorted.find((c) => solvedOf(c.all) < c.all.length) ?? course) : course);
	const started = $derived(!!course && begun(course));
	const nameOf = (c: Course) => c.all.find((e) => e.id === c.next)?.name;
	const action = (c: Course) => (begun(c) ? `Continue with ${nameOf(c)}` : 'Start');

	const here = (c: Course, l: Lesson) => l.exercises.some((e) => e.id === c.next);
	const stateOf = (c: Course, l: Lesson): Stop['state'] =>
		solvedOf(l.exercises) === l.exercises.length ? 'done' : here(c, l) ? 'current' : 'open';
	const stops = $derived(
		course?.lessons.map((l) => ({
			id: l.id,
			name: l.name,
			progress: `${solvedOf(l.exercises)} of ${l.exercises.length}`,
			href: `/${entryOf(l)}`,
			state: stateOf(course, l)
		})) ?? []
	);
	const belt = $derived(beltOf(solved, course?.all.length ?? 0));
	const next = $derived(nextBelt(solved, course?.all.length ?? 0));
</script>

<svelte:head><title>Courses · KataLab</title></svelte:head>

<div class="mx-auto flex max-w-7xl flex-wrap items-end justify-between gap-x-10 gap-y-5 px-4 pt-6 sm:px-8 sm:pt-10">
	<div>
		<h1 class="text-4xl leading-tight font-semibold sm:text-[2.75rem]">
			{#if finished}You have finished {course?.name}{:else if started}Pick up where you left off{:else}Learn Rust and C by fixing code{/if}
		</h1>
		<p class="mt-2 min-h-7 text-lg text-muted-foreground">
			{#if !course}
				Broken code, a compiler and you. Nothing to install.
			{:else if started}
				{belt.name} in {course.name}{next ? `, ${next.left} more to the ${next.belt.name.toLowerCase()}` : ''}.
			{:else}
				Broken code, a compiler and you. Nothing to install.
			{/if}
		</p>
	</div>
	{#if goal?.next}
		<Button href="/{goal.next}" size="xl">{action(goal)}</Button>
	{/if}
</div>

{#if error}
	<div class="mx-auto mt-6 max-w-7xl px-4 sm:px-8">
		<Alert.Root variant="destructive"><Alert.Description>{error}</Alert.Description></Alert.Root>
	</div>
{/if}

<!-- The place is kept while the courses load, so that nothing jumps. -->
<div class="h-80">
	{#if course}<Ribbon {stops} belt={belt.id} label="Lessons of {course.name}" />{/if}
</div>

<div class="mx-auto grid max-w-7xl gap-5 px-4 sm:px-8 md:grid-cols-2">
	{#each sorted as c (c.id)}
		{@const count = solvedOf(c.all)}
		<section class="surface flex flex-col gap-4 p-5 sm:p-7">
			<div class="flex flex-wrap items-baseline justify-between gap-x-4">
				<h2 class="text-2xl font-semibold"><a href="/{c.id}" class="hover:underline">{c.name}</a></h2>
				<p class="text-muted-foreground tabular-nums">{count} of {c.all.length} solved</p>
			</div>
			<Progress value={count} max={c.all.length} aria-label="Solved exercises of {c.name}" />
			<p class="text-muted-foreground">{c.description}</p>
			<ul class="flex flex-wrap gap-1.5">
				{#each c.lessons as l (l.id)}
					{@const state = stateOf(c, l)}
					<li>
						<a
							href="/{entryOf(l)}"
							class={cn(
								'flex min-h-8 items-center gap-1.5 rounded-full border px-3 text-sm transition-colors hover:border-ring',
								state === 'done' && 'border-transparent bg-muted',
								state === 'current' && 'border-transparent bg-primary font-semibold text-primary-foreground',
								state === 'open' && 'text-muted-foreground'
							)}
						>
							{#if state === 'done'}<Check class="size-3.5 text-success" aria-label="solved" />{/if}
							{l.name}
							{#if state === 'current' || (state === 'open' && solvedOf(l.exercises))}
								<span class="font-normal tabular-nums">{solvedOf(l.exercises)}/{l.exercises.length}</span>
							{/if}
						</a>
					</li>
				{/each}
			</ul>
			<div class="mt-auto flex flex-wrap gap-2 pt-1">
				{#if c !== goal && c.next}<Button href="/{c.next}" variant="secondary">{action(c)}</Button>{/if}
				<Button href="/{c.id}" variant="ghost" class={c !== goal && c.next ? '' : '-ml-3.5'}>All exercises</Button>
			</div>
		</section>
	{:else}
		{#if !error && !learn.loaded}
			<div class="surface h-96"></div>
			<div class="surface h-96"></div>
		{/if}
	{/each}
</div>

<section class="mx-auto mt-12 max-w-7xl px-4 sm:px-8">
	<div class="mb-4 flex flex-wrap items-baseline justify-between gap-x-4">
		<h2 class="text-2xl font-semibold">Explained</h2>
		<a href="/explained" class="font-semibold underline-offset-4 hover:underline">All {explainers.length} pages</a>
	</div>
	<Cards list={explainers.slice(0, 3)} />
</section>
