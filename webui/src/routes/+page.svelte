<script lang="ts">
	import { onMount } from 'svelte';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { Progress } from '#lib/components/ui/progress/index.js';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { errorText } from '#lib/api.js';
	import { WorkState } from '#lib/gen/katalab/v1/course_pb.js';
	import { learn, solvedOf, type Course } from '#lib/learn/learn.svelte.js';

	let error = $state('');
	onMount(() => {
		learn.load().catch((err) => (error = errorText(err)));
		// The editor is the large part of the next page; fetch it while reading.
		const ahead = setTimeout(() => void import('#lib/learn/monaco.js').catch(() => {}), 300);
		return () => clearTimeout(ahead);
	});

	const begun = (c: Course) => c.all.some((e) => e.state !== WorkState.UNTOUCHED);
	// The course of the last visit comes first.
	const sorted = $derived([...learn.courses].sort((a, b) => Number(b.id === learn.latest) - Number(a.id === learn.latest)));
	const nameOf = (c: Course) => c.all.find((e) => e.id === c.next)?.name;
</script>

<svelte:head><title>Courses · KataLab</title></svelte:head>

<h1 class="text-xl font-semibold tracking-tight">Courses</h1>
<p class="mt-1 mb-6 text-muted-foreground">Broken code, a compiler and you. Nothing to install.</p>

{#if error}
	<Alert.Root variant="destructive"><Alert.Description>{error}</Alert.Description></Alert.Root>
{/if}

<div class="grid gap-4 md:grid-cols-2">
	{#each sorted as c (c.id)}
		{@const solved = solvedOf(c.all)}
		<Card.Root>
			<Card.Header>
				<Card.Title class="text-lg"><a href="/{c.id}" class="hover:underline">{c.name}</a></Card.Title>
				<Card.Description>{c.description}</Card.Description>
			</Card.Header>
			<Card.Content class="mt-auto grid gap-4">
				<div class="grid gap-1.5">
					<Progress value={solved} max={c.all.length} aria-label="Solved exercises of {c.name}" />
					<p class="text-sm text-muted-foreground tabular-nums">{solved} of {c.all.length} solved</p>
				</div>
				<div class="flex flex-wrap items-center gap-2">
					{#if c.next}
						<Button href="/{c.next}">{begun(c) ? `Continue with ${nameOf(c)}` : 'Start'}</Button>
					{/if}
					<Button href="/{c.id}" variant="ghost">All exercises</Button>
				</div>
			</Card.Content>
		</Card.Root>
	{:else}
		{#if !error && !learn.loaded}
			<Skeleton class="h-52" />
			<Skeleton class="h-52" />
		{/if}
	{/each}
</div>
