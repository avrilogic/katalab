<script lang="ts">
	import { onMount, type Component } from 'svelte';
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import CircleCheck from '@lucide/svelte/icons/circle-check';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import Legal from '#lib/components/Legal.svelte';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { courses as api, errorText } from '#lib/api.js';
	import { WorkState } from '#lib/gen/katalab/v1/course_pb.js';
	import { learn, nextUnsolved, type Course, type Desk } from '#lib/learn/learn.svelte.js';
	import Markdown from '#lib/learn/Markdown.svelte';
	import Checks from './Checks.svelte';
	import type { Answer } from './checks.js';
	import { models } from './lessons/index.js';

	// A lesson of the system design course (spec 010, stories 1 and 2): the
	// model to play with, the rule, and the checks. Once loaded it works
	// without a connection; only noting that it is done waits for one.
	let { course, id }: { course: Course; id: string } = $props();

	const at = $derived(course.all.findIndex((e) => e.id === id));
	const here = $derived(course.all[at]);
	const following = $derived(nextUnsolved(course.all, at));
	const concepts = $derived((here?.concepts ?? []).map((k) => ({ id: k, name: learn.concepts.find((c) => c.id === k)?.name ?? k })));
	let desk = $state.raw<Desk>();
	let error = $state('');
	let Model = $state.raw<Component>();
	/** done: the server has noted it; waiting: there is no connection, it is sent again. */
	let noting = $state<'' | 'sending' | 'waiting' | 'done'>('');
	let answers: Map<string, Answer> | undefined;

	onMount(() => {
		const key = id.slice(id.indexOf('/') + 1);
		models[key]?.().then((m) => (Model = m.default));
		learn.open(id).then(
			(d) => (desk = d),
			(err) => (error = errorText(err))
		);
		const again = () => noting === 'waiting' && void complete();
		window.addEventListener('online', again);
		return () => window.removeEventListener('online', again);
	});

	async function complete() {
		if (!answers) return;
		noting = 'sending';
		try {
			const { work } = await api.completeLesson({
				exerciseId: id,
				answers: [...answers].map(([checkId, a]) => ({ checkId, choice: a.choice, order: a.order, number: Number.isFinite(a.number) ? a.number : 0 }))
			});
			learn.note(id, work!.state);
			noting = 'done';
		} catch (err) {
			const offline = !navigator.onLine || /fetch|network/i.test(String(err));
			noting = offline ? 'waiting' : '';
			if (!offline) error = errorText(err);
		}
	}
	function ondone(a: Map<string, Answer>) {
		answers = a;
		void complete();
	}
</script>

<svelte:head><title>{here?.name ?? 'Lesson'} · KataLab</title></svelte:head>

<div class="mx-auto max-w-7xl px-4 py-6 sm:px-8" data-testid="lesson">
	<nav class="mb-3 text-sm text-muted-foreground" aria-label="Where you are">
		<a href="/{course.id}" class="underline-offset-4 hover:underline">{course.name}</a>
		<span aria-hidden="true">›</span>
		{here?.lesson}
		{#if here?.state === WorkState.SOLVED}<span class="ml-2 inline-flex items-center gap-1 text-success"><CircleCheck class="size-4" /> done</span>{/if}
	</nav>
	{#if error}
		<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
	{/if}
	{#if desk?.lesson}
		{@const l = desk.lesson}
		<h1 class="text-4xl leading-tight font-semibold">{l.question}</h1>
		<p class="mt-1 max-w-3xl text-muted-foreground">{l.summary}</p>
		{#if concepts.length}
			<p class="mt-3 mb-5 flex flex-wrap items-center gap-1.5 text-xs" data-testid="concepts">
				<span class="text-muted-foreground">Trains</span>
				{#each concepts as c (c.id)}
					<a href="/concepts/{c.id}" class="rounded-full bg-muted px-2.5 py-1 font-medium hover:bg-accent">{c.name}</a>
				{/each}
			</p>
		{/if}

		<div data-testid="model">
			{#if Model}<Model />{:else}<p class="flex items-center gap-2 text-sm text-muted-foreground"><Spinner /> Loading the model…</p>{/if}
		</div>

		<section class="my-8 max-w-4xl border-y py-6">
			<h2 class="text-sm font-semibold text-muted-foreground">Remember</h2>
			<p class="mt-1 text-2xl leading-snug font-semibold text-balance" data-testid="rule">{l.rule}</p>
		</section>

		{#if desk.intro}<div class="mb-8 max-w-3xl"><Markdown text={desk.intro} /></div>{/if}

		<h2 class="mb-3 text-xl font-semibold">Check yourself</h2>
		<div class="max-w-3xl">
			<Checks checks={l.checks} {ondone} />
			<div class="mt-5 flex flex-wrap items-center gap-3" aria-live="polite" data-testid="completion">
				{#if noting === 'sending'}
					<p class="flex items-center gap-2 text-sm text-muted-foreground"><Spinner /> Noting that the lesson is done…</p>
				{:else if noting === 'waiting'}
					<p class="text-sm text-muted-foreground">All right! There is no connection; the lesson is noted as done once it is back.</p>
				{:else if noting === 'done'}
					<p class="text-lg font-semibold text-success">All right. The lesson is done.</p>
				{/if}
				{#if noting === 'done' || here?.state === WorkState.SOLVED}
					{#if following}
						<Button href="/{following.id}" class="ml-auto">Next: {following.name} <ArrowRight /></Button>
					{:else}
						<span class="ml-auto text-sm">You have done the whole course!</span>
					{/if}
				{/if}
			</div>
		</div>
	{:else if !error}
		<p class="flex items-center gap-2 text-sm text-muted-foreground"><Spinner /> Loading…</p>
	{/if}
	<Legal class="mt-12" />
</div>
