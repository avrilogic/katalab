<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Progress } from '#lib/components/ui/progress/index.js';
	import { errorText } from '#lib/api.js';
	import { beltOf } from '#lib/learn/belt.js';
	import { learn, solvedOf } from '#lib/learn/learn.svelte.js';
	import StateMark from '#lib/learn/StateMark.svelte';
	import Markdown from '#lib/learn/Markdown.svelte';
	import Roadmap from '#lib/learn/Roadmap.svelte';
	import { byDifficulty } from '#lib/learn/roadmap.js';
	import { goto } from '$app/navigation';
	import BookOpen from '@lucide/svelte/icons/book-open';
	import PencilRuler from '@lucide/svelte/icons/pencil-ruler';
	import { explainersOf, hrefOf } from '#lib/explain/explainers.js';

	let error = $state('');
	onMount(() => {
		learn.load().catch((err) => (error = errorText(err)));
		// The editor is the large part of the next page; fetch it while reading.
		const ahead = setTimeout(() => void import('#lib/learn/monaco.js').catch(() => {}), 300);
		return () => clearTimeout(ahead);
	});
	const course = $derived(learn.course(page.params.course));
	/** The pattern shown below the roadmap of a problems course. */
	const pattern = $derived(course?.lessons.find((l) => l.id === page.url.searchParams.get('pattern')) ?? course?.lessons.find((l) => l.exercises.some((e) => e.id === course?.next)) ?? course?.lessons[0]);
	const choose = (id: string) => goto(`?pattern=${id}`, { replaceState: true });
</script>

<svelte:head><title>{course?.name ?? 'Course'} · KataLab</title></svelte:head>

{#if error}
	<Alert.Root variant="destructive"><Alert.Description>{error}</Alert.Description></Alert.Root>
{:else if course}
	{@const solved = solvedOf(course.all)}
	<div class="flex flex-wrap items-end gap-4">
		<div class="mr-auto max-w-2xl">
			<h1 class="text-4xl font-semibold">{course.name}</h1>
			<p class="mt-2 text-muted-foreground">{course.description}</p>
		</div>
		{#if course.next}<Button href="/{course.next}" size="xl">{solved ? 'Continue' : 'Start'}</Button>{/if}
	</div>
	<div class="my-6 grid gap-1.5">
		<Progress value={solved} max={course.all.length} aria-label="Solved exercises" />
		<p class="text-sm text-muted-foreground tabular-nums">{solved} of {course.all.length} {course.kind === 'design' ? 'done' : 'solved'}, {beltOf(solved, course.all.length).name.toLowerCase()}</p>
	</div>
	{#if course.kind === 'problems'}
		<Roadmap lessons={course.lessons} selected={pattern?.id ?? ''} onselect={choose} />
		{#if pattern}
			<section class="surface mt-6 grid gap-3 p-5" data-testid="pattern" aria-labelledby="pattern-name">
				<h2 id="pattern-name" class="text-xl font-semibold">{pattern.name}</h2>
				<div class="max-w-3xl text-sm"><Markdown text={pattern.intro} /></div>
				{#each explainersOf(course.id, pattern.id) as e (e.id)}
					<a href={hrefOf(e)} class="flex max-w-3xl items-center gap-3 rounded-lg bg-muted px-3 py-2.5 text-sm hover:bg-accent" data-testid="explained">
						<BookOpen class="size-4 shrink-0" />
						<span><span class="text-muted-foreground">See it step by step:</span> <span class="font-semibold">{e.question}</span></span>
					</a>
				{/each}
				<ul class="grid gap-1 sm:grid-cols-2 lg:grid-cols-3">
					{#each byDifficulty(pattern.exercises) as e (e.id)}
						<li>
							<a href="/{e.id}" class="flex items-center gap-2.5 rounded-md px-2 py-2 text-sm hover:bg-accent">
								<StateMark state={e.state} />
								<span class="truncate" title={e.description || undefined}>{e.name}</span>
								<span class="ml-auto text-xs text-muted-foreground">{e.difficulty}</span>
							</a>
						</li>
					{/each}
				</ul>
			</section>
		{/if}
	{:else if course.kind === 'design'}
		<div class="grid gap-4" data-testid="parts">
			{#each course.lessons as l (l.id)}
				<section class="surface p-5">
					<h2 class="flex items-baseline justify-between gap-2 text-lg font-semibold">
						{l.name}
						<span class="text-sm font-normal text-muted-foreground tabular-nums">{solvedOf(l.exercises)}/{l.exercises.length}</span>
					</h2>
					<p class="mt-1 mb-3 max-w-3xl text-sm text-muted-foreground">{l.intro}</p>
					<ul class="grid gap-x-2 sm:grid-cols-2 lg:grid-cols-3">
						{#each l.exercises as e (e.id)}
							<li>
								<a href="/{e.id}" class="flex items-center gap-2.5 rounded-md px-2 py-2 text-sm hover:bg-accent">
									<StateMark state={e.state} />
									{#if e.item === 'task'}<PencilRuler class="size-4 shrink-0 text-muted-foreground" aria-label="design task" />{:else}<BookOpen
											class="size-4 shrink-0 text-muted-foreground"
											aria-label="lesson"
										/>{/if}
									<span class="truncate" title={e.description || undefined}>{e.name}</span>
								</a>
							</li>
						{/each}
					</ul>
				</section>
			{/each}
		</div>
	{:else}
	<div class="grid gap-4 md:grid-cols-2">
		{#each course.lessons as l (l.id)}
			<section class="surface p-5">
				<h2 class="mb-3 flex items-baseline justify-between gap-2 text-lg font-semibold">
					{l.name}
					<span class="text-sm font-normal text-muted-foreground tabular-nums">{solvedOf(l.exercises)}/{l.exercises.length}</span>
				</h2>
				<ul class="grid gap-x-2 sm:grid-cols-2">
					{#each l.exercises as e (e.id)}
						<li>
							<a href="/{e.id}" class="flex items-center gap-2.5 rounded-md px-2 py-2 text-sm hover:bg-accent">
								<StateMark state={e.state} />
								<span class="truncate" title={e.description || undefined}>{e.name}</span>
								{#if e.difficulty}<span class="ml-auto text-xs text-muted-foreground">{e.difficulty}</span>{/if}
							</a>
						</li>
					{/each}
				</ul>
			</section>
		{/each}
	</div>
	{/if}
	{#if course.kind === 'design'}
		<p class="mt-8 max-w-3xl text-sm text-muted-foreground">
			Every lesson, check and task is written for KataLab. For further reading, the two volumes of <em>System Design Interview</em> by Alex Xu cover
			many of the same topics in depth.
		</p>
	{:else if course.kind === 'problems'}
		<p class="mt-8 text-sm text-muted-foreground">
			Every problem can be solved in Rust, C, Go, Python and C++; it counts once, in whichever you solve it. The texts and tests are written for KataLab.
		</p>
	{:else}
	<p class="mt-8 text-sm text-muted-foreground">
		The exercises come from <a class="underline underline-offset-4" href={course.origin} target="_blank" rel="noreferrer"
			>{course.origin.replace('https://github.com/', '')}</a
		> by {course.credits}, licence: {course.license}.
	</p>
	{/if}
{:else if learn.loaded}
	<p class="text-muted-foreground">There is no such course. <a class="underline" href="/">All courses</a></p>
{/if}
