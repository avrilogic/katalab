<script lang="ts">
	import Art from './Art.svelte';
	import { explainers, hrefOf, languages, levels, type Explainer } from './explainers.js';

	let {
		heading = 'h3',
		list = explainers,
		topics
	}: {
		heading?: 'h2' | 'h3';
		list?: Explainer[];
		/** With it, a card shows level, languages and these topics, each a link. */
		topics?: (e: Explainer) => { id: string; name: string; href: string }[];
	} = $props();
	const nameOf = (options: readonly { id: string; name: string }[], id: string) => options.find((o) => o.id === id)!.name;
</script>

<ul class="grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
	{#each list as e (e.id)}
		<!-- The link of the heading covers the card; the topics lie above it. -->
		<li class="surface group relative flex h-full flex-col overflow-hidden transition-colors hover:border-ring" data-testid="explainer-{e.id}">
			<Art id={e.id} />
			<div class="flex grow flex-col p-5">
				<svelte:element this={heading} class="text-lg leading-snug font-semibold">
					<a href={hrefOf(e)} class="group-hover:underline after:absolute after:inset-0">{e.question}</a>
				</svelte:element>
				<p class="mt-1 text-muted-foreground">{e.summary}</p>
				{#if topics}
					<p class="mt-auto pt-4 text-sm">
						<span class="font-semibold">{nameOf(levels, e.level)}</span>
						<span class="text-muted-foreground">· {e.languages.map((l) => nameOf(languages, l)).join(', ')}</span>
					</p>
					{@const tags = topics(e)}
					{#if tags.length}
						<ul class="relative z-10 mt-2 flex flex-wrap gap-1.5" aria-label="Topics">
							{#each tags as t (t.id)}
								<li>
									<a href={t.href} class="flex min-h-7 items-center rounded-full border bg-card px-2.5 text-xs font-semibold hover:border-ring">{t.name}</a>
								</li>
							{/each}
						</ul>
					{/if}
				{/if}
			</div>
		</li>
	{/each}
</ul>
