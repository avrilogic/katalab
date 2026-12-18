<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';
	import { inRow, languages, relatives, shared } from '#lib/explain/types.js';

	const views = [...languages.map(({ id, name }) => ({ id: id as string, name })), { id: 'shared', name: 'What they share' }];
	const view = $derived(chosen(views, 'language'));
	const language = $derived(languages.find((l) => l.id === view.id));
	const bytes = (n: number) => `${n} byte${n === 1 ? '' : 's'}`;
</script>

<Explainer id="types">
	<Choice label="Language" options={views} value={view.id} onchoose={(id) => choose({ language: id })} />

	{#if language}
		<p class="mt-4 max-w-3xl text-lg">{language.intro}</p>
		<div class="mt-4 gap-4 lg:columns-2" data-belt="blue">
			{#each language.groups as g (g.name)}
				<section class="surface-solid mb-4 break-inside-avoid p-4 sm:p-5">
					<h2 class="mb-1 text-lg font-semibold">{g.name}</h2>
					<ul>
						{#each g.types as t (t.name)}
							{@const others = relatives(language.id, t)}
							<li class="grid grid-cols-[minmax(0,1fr)_auto] gap-x-4 gap-y-1 border-t py-2.5 first:border-t-0">
								<code class="font-mono font-semibold">{t.name}</code>
								<span class="flex items-center gap-2 text-sm tabular-nums">
									{#if t.size !== undefined && t.size <= 8}
										<span class="flex gap-0.5" aria-hidden="true">
											{#each { length: t.size }, i (i)}<span class="h-4 w-2.5 rounded-[3px] bg-(--silk-mid)"></span>{/each}
										</span>
									{/if}
									{t.size === undefined ? '' : bytes(t.size)}
								</span>
								{#if t.range || t.note}
									<p class="col-span-2 text-sm">
										{#if t.range}<span class="font-semibold tabular-nums">{t.range}.</span>{/if}
										{t.note}
									</p>
								{/if}
								{#if others.length}
									<p class="col-span-2 text-sm text-muted-foreground">
										{shared.find((r) => r.id === t.row)?.same ? 'The same as' : 'Related to'}
										{#each others as o, i (o.language)}{i ? ', ' : ''}<code class="font-mono text-[13px]">{o.names.join(', ')}</code> in {o.language}{/each}
									</p>
								{/if}
							</li>
						{/each}
					</ul>
				</section>
			{/each}
		</div>
	{:else}
		<p class="mt-4 max-w-3xl text-lg">
			Where the bits are the same, a value goes from one language to the other as it is, without copying or converting. That is what makes
			<a class="underline underline-offset-4" href="/explained/ffi">calls across languages</a> cheap.
		</p>
		{#each [true, false] as same (same)}
			<section class="surface-solid mt-4 p-4 sm:p-5">
				<h2 class="text-lg font-semibold">{same ? 'The same bits' : 'Only the same idea'}</h2>
				<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
				<div class="overflow-x-auto" tabindex="0" role="region" aria-label={same ? 'The same bits' : 'Only the same idea'}>
					<table class="w-full min-w-3xl text-left text-sm" data-testid={same ? 'same' : 'idea'}>
						<thead class="text-muted-foreground">
							<tr>
								<th class="py-2 pr-4 font-semibold">What</th>
								{#each languages as l (l.id)}<th class="pr-4 font-semibold">{l.name}</th>{/each}
							</tr>
						</thead>
						<tbody>
							{#each shared.filter((r) => r.same === same) as r (r.id)}
								<tr class="border-t align-top">
									<th class="py-2.5 pr-4 font-semibold">
										{r.name}
										{#if r.note}<span class="block font-normal text-muted-foreground">{r.note}</span>{/if}
									</th>
									{#each languages as l (l.id)}
										{@const types = inRow(l.id, r.id)}
										<td class="py-2 pr-4">
											{#each types as t (t.name)}
												<code class="mr-1 mb-1 inline-block rounded-md bg-muted px-1.5 py-0.5 font-mono text-[13px]">{t.name}</code>
											{:else}
												<span class="text-muted-foreground">none</span>
											{/each}
										</td>
									{/each}
								</tr>
							{/each}
						</tbody>
					</table>
				</div>
			</section>
		{/each}
	{/if}

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">What to take where?</h2>
		<div class="grid max-w-5xl gap-x-10 gap-y-3 md:grid-cols-2">
			<p>
				For counting and calculating, take what the language takes by itself: int, i32, int, int. For sizes and indexes size_t in C and usize in
				Rust. For files, networks and other languages, take a type with its size in the name.
			</p>
			<p>
				Sizes here are those of 64-bit x86 Linux. Which of them change on other machines is the topic of
				<a class="underline underline-offset-4" href="/explained/data-types">How big is a long?</a>
			</p>
		</div>
		<p class="mt-3 text-sm text-muted-foreground">
			Sources of what no program can tell:
			<a class="underline underline-offset-4" href="https://en.cppreference.com/w/c/language/type" target="_blank" rel="noreferrer">C types</a>,
			<a class="underline underline-offset-4" href="https://doc.rust-lang.org/reference/types.html" target="_blank" rel="noreferrer">Rust reference</a>,
			<a class="underline underline-offset-4" href="https://go.dev/ref/spec#Types" target="_blank" rel="noreferrer">Go specification</a>,
			<a class="underline underline-offset-4" href="https://docs.oracle.com/javase/specs/jls/se25/html/jls-4.html" target="_blank" rel="noreferrer"
				>Java language specification</a
			>.
		</p>
	{/snippet}
</Explainer>
