<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Progress } from '#lib/components/ui/progress/index.js';
	import { errorText } from '#lib/api.js';
	import { learn, solvedOf } from '#lib/learn/learn.svelte.js';
	import StateMark from '#lib/learn/StateMark.svelte';

	let error = $state('');
	onMount(() => {
		learn.load().catch((err) => (error = errorText(err)));
		// The editor is the large part of the next page; fetch it while reading.
		const ahead = setTimeout(() => void import('#lib/learn/monaco.js').catch(() => {}), 300);
		return () => clearTimeout(ahead);
	});
	const course = $derived(learn.course(page.params.course));
</script>

<svelte:head><title>{course?.name ?? 'Course'} · KataLab</title></svelte:head>

{#if error}
	<Alert.Root variant="destructive"><Alert.Description>{error}</Alert.Description></Alert.Root>
{:else if course}
	{@const solved = solvedOf(course.all)}
	<div class="flex flex-wrap items-start gap-4">
		<div class="mr-auto max-w-2xl">
			<h1 class="text-xl font-semibold tracking-tight">{course.name}</h1>
			<p class="mt-1 text-muted-foreground">{course.description}</p>
		</div>
		{#if course.next}<Button href="/{course.next}">{solved ? 'Continue' : 'Start'}</Button>{/if}
	</div>
	<div class="my-6 grid gap-1.5">
		<Progress value={solved} max={course.all.length} aria-label="Solved exercises" />
		<p class="text-sm text-muted-foreground tabular-nums">{solved} of {course.all.length} solved</p>
	</div>
	<div class="grid gap-6">
		{#each course.lessons as l (l.id)}
			<section>
				<h2 class="mb-2 flex items-baseline gap-2 font-medium">
					{l.name}
					<span class="text-xs font-normal text-muted-foreground tabular-nums">{solvedOf(l.exercises)}/{l.exercises.length}</span>
				</h2>
				<ul class="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
					{#each l.exercises as e (e.id)}
						<li>
							<a href="/{e.id}" class="flex items-center gap-2 rounded-md border bg-card px-3 py-2 text-sm hover:bg-accent">
								<StateMark state={e.state} />
								<span class="truncate" title={e.description || undefined}>{e.name}</span>
							</a>
						</li>
					{/each}
				</ul>
			</section>
		{/each}
	</div>
	<p class="mt-8 border-t pt-4 text-sm text-muted-foreground">
		The exercises come from <a class="underline underline-offset-4" href={course.origin} target="_blank" rel="noreferrer"
			>{course.origin.replace('https://github.com/', '')}</a
		> by {course.credits}, licence: {course.license}.
	</p>
{:else if learn.loaded}
	<p class="text-muted-foreground">There is no such course. <a class="underline" href="/">All courses</a></p>
{/if}
