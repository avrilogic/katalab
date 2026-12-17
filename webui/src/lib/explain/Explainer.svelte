<script lang="ts">
	import { onMount, type Snippet } from 'svelte';
	import { learn, entryOf } from '#lib/learn/learn.svelte.js';
	import { explainers } from './explainers.js';

	// The frame of every explainer: question, the mechanism, the rule, where to practise.
	let { id, children, more }: { id: string; children: Snippet; more?: Snippet } = $props();
	const e = $derived(explainers.find((x) => x.id === id)!);

	onMount(() => {
		// Only for the links to the lessons; the page works without them.
		if (!learn.loaded) learn.load().catch(() => {});
	});
	const lessons = $derived(
		e.lessons.flatMap(([c, l]) => {
			const course = learn.course(c);
			const lesson = course?.lessons.find((x) => x.id === l);
			// A pattern of the problems course opens on the course's page.
			const href = course?.kind === 'problems' ? `/${c}?pattern=${l}` : lesson && `/${entryOf(lesson)}`;
			return course && lesson ? [{ key: `${c}/${l}`, name: lesson.name, course: course.name, href }] : [];
		})
	);
</script>

<svelte:head><title>{e.question} · KataLab</title></svelte:head>

<h1 class="text-4xl leading-tight font-semibold">{e.question}</h1>
<p class="mt-1 mb-5 max-w-3xl text-muted-foreground">{e.summary}</p>

{@render children()}

<section class="my-8 max-w-4xl border-y py-6">
	<h2 class="text-sm font-semibold text-muted-foreground">Remember</h2>
	<p class="mt-1 text-2xl leading-snug font-semibold text-balance">{e.rule}</p>
</section>

{@render more?.()}

{#if lessons.length}
	<h2 class="mt-8 mb-3 text-xl font-semibold">Practise it</h2>
	<ul class="flex flex-wrap gap-2">
		{#each lessons as l (l.key)}
			<li>
				<a href={l.href} class="flex min-h-10 items-center gap-2 rounded-full border bg-card px-4 text-sm font-semibold hover:border-ring">
					{l.name} <span class="font-normal text-muted-foreground">{l.course}</span>
				</a>
			</li>
		{/each}
	</ul>
{/if}
<p class="mt-8 text-sm text-muted-foreground">{e.tools}</p>
