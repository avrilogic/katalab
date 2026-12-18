<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import Cards from '#lib/explain/Cards.svelte';
	import Choice from '#lib/explain/Choice.svelte';
	import { explainers, languages, levels } from '#lib/explain/explainers.js';
	import { addressOf, filterOf, known, passing, type Filter, type Topics } from '#lib/explain/filter.js';
	import { choose } from '#lib/explain/state.js';
	import { learn } from '#lib/learn/learn.svelte.js';

	// Only for the topics; languages and levels work without the server.
	let failed = $state(false);
	onMount(() => {
		if (!learn.loaded) learn.load().catch(() => (failed = true));
	});
	const topics = $derived<Topics>({ areas: learn.areas, concepts: learn.concepts, of: learn.explainerConcepts });
	const asked = $derived(filterOf(page.url.searchParams));
	const filter = $derived(known(asked, topics));
	const waits = $derived(!!(asked.area || asked.tag) && !learn.loaded && !failed);
	const list = $derived(passing(explainers, filter, topics));

	const any = 'any';
	/** The options with the number of pages each would leave. */
	function counted<T extends { id: string; name: string }>(all: string, options: readonly T[], part: (id?: string) => Filter) {
		const count = (f: Filter) => passing(explainers, f, topics).length;
		return [
			{ id: any, name: all, note: String(count({ ...filter, ...part(undefined) })) },
			...options.map((o) => ({ id: o.id, name: o.name, note: String(count({ ...filter, ...part(o.id) })) }))
		];
	}
	const languageOptions = $derived(counted('All', languages, (id) => ({ language: id as Filter['language'] })));
	const levelOptions = $derived(counted('All', levels, (id) => ({ level: id as Filter['level'] })));
	const used = $derived(new Set([...topics.of.values()].flat()));
	const usedConcepts = $derived(topics.concepts.filter((c) => used.has(c.id)));
	const areaOptions = $derived(
		counted('All', topics.areas.filter((a) => usedConcepts.some((c) => c.area === a.id)), (id) => ({ area: id, tag: undefined }))
	);
	const tagOptions = $derived(counted('All of it', usedConcepts.filter((c) => c.area === filter.area), (id) => ({ tag: id })));
	const id = (value: string) => (value === any ? undefined : value);
	const filtered = $derived(!!(filter.language || filter.level || filter.area));
	const nameOf = (concept: string) => topics.concepts.find((c) => c.id === concept)?.name ?? concept;
</script>

<svelte:head><title>Explained · KataLab</title></svelte:head>

<h1 class="text-4xl font-semibold">Explained</h1>
<p class="mt-2 mb-6 max-w-2xl text-muted-foreground">
	One question a page, and something to try out. What you see there comes from real compilers.
</p>

<search class="mb-6 grid gap-4" aria-label="Filter the pages">
	<Choice label="Language" options={languageOptions} value={filter.language ?? any} onchoose={(v) => choose({ language: id(v) })} />
	<Choice label="Level" options={levelOptions} value={filter.level ?? any} onchoose={(v) => choose({ level: id(v) })} />
	{#if learn.loaded}
		<Choice label="Topic" options={areaOptions} value={filter.area ?? any} onchoose={(v) => choose({ area: id(v), tag: undefined })} />
		{#if filter.area}
			<Choice
				label={topics.areas.find((a) => a.id === filter.area)!.name}
				options={tagOptions}
				value={filter.tag ?? any}
				onchoose={(v) => choose(v === any ? { area: filter.area, tag: undefined } : { area: undefined, tag: v })}
			/>
		{/if}
	{:else if failed}
		<p class="text-sm text-muted-foreground">The topics could not be loaded. Language and level still work.</p>
	{/if}
</search>

<div class="mb-4 flex min-h-10 flex-wrap items-center gap-x-4">
	<p aria-live="polite" data-testid="count">
		{#if waits}Loading…{:else}{list.length === explainers.length ? `${list.length} pages` : `${list.length} of ${explainers.length} pages`}{/if}
	</p>
	{#if filtered}<a href="/explained" class="font-semibold underline-offset-4 hover:underline">Show all</a>{/if}
</div>
{#if !waits}
	{#if list.length}
		<Cards
			heading="h2"
			{list}
			topics={(e) => (topics.of.get(e.id) ?? []).map((c) => ({ id: c, name: nameOf(c), href: addressOf({ ...filter, tag: c }) }))}
		/>
	{:else}
		<p class="max-w-2xl rounded-xl bg-muted p-5">No page fits all of these together. Take one of them back, or show all.</p>
	{/if}
{/if}
