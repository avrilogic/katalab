<script lang="ts">
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import Minus from '@lucide/svelte/icons/minus';
	import Plus from '@lucide/svelte/icons/plus';
	import { Button } from '#lib/components/ui/button/index.js';
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import { example } from '#lib/explain/examples.js';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { builds, failures, kilobytes, prints, stages, symbols, ways } from '#lib/explain/linking.js';
	import { choose, chosen } from '#lib/explain/state.svelte.js';

	const views = [
		{ id: 'way', name: 'The way there' },
		{ id: 'libraries', name: 'Static or dynamic' },
		{ id: 'failures', name: 'When it fails' }
	] as const;
	const view = $derived(chosen(views, 'view'));
	const stage = $derived(chosen(stages, 'stage'));
	const at = $derived(stages.indexOf(stage));
	const way = $derived(chosen(ways, 'library'));
	const failure = $derived(chosen(failures, 'failure'));
	const built = $derived(builds[way.id]);
	const biggest = Math.max(...Object.values(builds).map((b) => b.size));
	const languages = [
		['C, dynamic', builds.dynamic],
		['C, static', builds.static],
		['Rust', builds.rust],
		['Go', builds.go]
	] as const;
</script>

<Explainer id="linking">
	<Choice label="Look at" options={views} value={view.id} onchoose={(id) => choose({ view: id })} />

	{#if view.id === 'way'}
		<section class="surface-solid mt-4 p-4 sm:p-5">
			<div class="flex flex-wrap items-end justify-between gap-3">
				<Choice label="Stage" options={stages} value={stage.id} onchoose={(id) => choose({ stage: id })} />
				<div class="flex gap-2">
					<Button variant="outline" size="sm" disabled={at === 0} onclick={() => choose({ stage: stages[at - 1]!.id })}><ArrowLeft /> Back</Button>
					<Button size="sm" disabled={at === stages.length - 1} onclick={() => choose({ stage: stages[at + 1]!.id })}>Next <ArrowRight /></Button>
				</div>
			</div>

			<!-- Two files on their way; the last step joins them. -->
			<svg viewBox="0 0 1000 150" class="mt-5 hidden w-full sm:block" fill="none" aria-hidden="true">
				<path d="M90 40C300 24 500 56 690 40C790 34 800 75 910 75" stroke-width="8" stroke-linecap="round" class="stroke-muted" />
				<path d="M90 110C300 94 500 126 690 110C790 106 800 75 910 75" stroke-width="8" stroke-linecap="round" class="stroke-muted" />
				{#each stages as s, i (s.id)}
					{@const x = 90 + i * 205}
					{#each i === 4 ? [75] : [40, 110] as y, j (j)}
						<rect
							x={x - 72}
							y={y - 24}
							width="144"
							height="48"
							rx="14"
							class="{i === at ? 'fill-primary' : 'fill-card'} {i <= at ? 'stroke-primary' : 'stroke-input'}"
							stroke-width="3"
						/>
						<text {x} y={y + 6} text-anchor="middle" font-size="17" font-weight="600" class={i === at ? 'fill-primary-foreground' : 'fill-foreground'}
							>{s.files[j]}</text
						>
					{/each}
				{/each}
			</svg>
		</section>

		<div class="mt-4 grid grid-cols-[minmax(0,1fr)] gap-4 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
			<section class="surface p-4 sm:p-5" aria-live="polite">
				<h2 class="text-lg font-semibold">
					{at === 0 ? 'What you write' : `What the ${stage.tool.toLowerCase()} does`}
				</h2>
				<p class="mt-2 text-lg leading-relaxed" data-testid="says">{stage.text}</p>
				{#if stage.id === 'object'}
					<div class="mt-4 grid grid-cols-2 gap-3 text-sm">
						{#each [['main.o', symbols.main], ['greet.o', symbols.greet]] as const as [name, list] (name)}
							<div>
								<h3 class="font-semibold">nm {name}</h3>
								<pre class="mt-1 overflow-x-auto font-mono text-[13px] leading-5">{list
										.split('\n')
										.map((l) => l.trim().replace(/^0+ /, ''))
										.join('\n')}</pre>
							</div>
						{/each}
					</div>
				{:else if stage.id === 'program'}
					<h3 class="mt-4 text-sm font-semibold text-muted-foreground">It prints</h3>
					<pre class="mt-1 font-mono text-sm">{prints}</pre>
				{/if}
			</section>
			<section class="surface-solid p-4 sm:p-5">
				{#if stage.id === 'source'}
					<div class="grid grid-cols-[minmax(0,1fr)] gap-4">
						{#each ['main.c', 'greet.h', 'greet.c'] as name (name)}
							<div>
								<h2 class="font-mono text-sm font-semibold text-muted-foreground">{name}</h2>
								<Code source={example(`link_${name}`).replaceAll('link_', '')} />
							</div>
						{/each}
					</div>
				{:else}
					<h2 class="mb-2 font-mono text-sm font-semibold text-muted-foreground">{stage.title}</h2>
					<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
					<pre class="overflow-x-auto font-mono text-[0.9rem] leading-[22px]" tabindex="0" aria-label={stage.title} data-testid="shows">{stage.shows}</pre>
				{/if}
			</section>
		</div>
	{:else if view.id === 'libraries'}
		<section class="surface-solid mt-4 p-4 sm:p-5">
			<Choice label="The library is linked" options={ways} value={way.id} onchoose={(id) => choose({ library: id })} />
			<div class="mt-5 grid grid-cols-[minmax(0,1fr)] gap-x-10 gap-y-5 lg:grid-cols-[repeat(2,minmax(0,1fr))]">
				<svg viewBox="0 0 520 220" class="w-full" fill="none" aria-hidden="true">
					{#if way.id === 'static'}
						<rect x="4" y="10" width="512" height="200" rx="22" stroke-width="4" class="stroke-primary" />
						{#each [['main.o', 20], ['greet.o', 188], ['parts of libc', 356]] as const as [name, x] (name)}
							<rect {x} y="70" width="148" height="86" rx="14" class={x === 20 ? 'fill-primary' : 'fill-muted'} />
							<text x={x + 74} y="119" text-anchor="middle" font-size="19" font-weight="600" class={x === 20 ? 'fill-primary-foreground' : 'fill-foreground'}
								>{name}</text
							>
						{/each}
						<text x="24" y="46" font-size="19" font-weight="600" class="fill-foreground">program</text>
					{:else}
						<rect x="4" y="60" width="180" height="100" rx="22" stroke-width="4" class="stroke-primary" />
						<rect x="20" y="92" width="148" height="54" rx="12" class="fill-primary" />
						<text x="94" y="125" text-anchor="middle" font-size="19" font-weight="600" class="fill-primary-foreground">main.o</text>
						<text x="24" y="84" font-size="17" font-weight="600" class="fill-foreground">program</text>
						{#each builds.dynamic.needs as name, i (name)}
							{@const y = 52 + i * 116}
							<path d="M186 110C250 110 250 {y} 326 {y}" stroke-width="6" stroke-dasharray="10 9" class="stroke-primary" />
							<rect x="330" y={y - 36} width="186" height="72" rx="16" class="fill-muted" />
							<text x="423" y={y + 6} text-anchor="middle" font-size="19" font-weight="600" class="fill-foreground">{name}</text>
						{/each}
					{/if}
				</svg>
				<div>
					<p class="text-3xl font-semibold" data-testid="size">{kilobytes(built.size)}</p>
					<p class="text-sm text-muted-foreground">
						{built.needs.length ? `and needs ${built.needs.join(' and ')}` : 'and needs no other file'}
					</p>
					<p class="mt-4 text-lg leading-relaxed" aria-live="polite">{way.text}</p>
				</div>
			</div>
			<div class="mt-5 grid gap-x-10 gap-y-1.5 border-t pt-4 sm:grid-cols-2">
				<ul class="grid content-start gap-1.5">
					{#each way.good as g (g)}<li class="flex gap-2"><Plus class="mt-1 size-4 shrink-0 text-success" aria-label="good" />{g}</li>{/each}
				</ul>
				<ul class="grid content-start gap-1.5">
					{#each way.bad as b (b)}<li class="flex gap-2"><Minus class="mt-1 size-4 shrink-0 text-destructive" aria-label="bad" />{b}</li>{/each}
				</ul>
			</div>
		</section>

		<section class="surface-solid mt-4 p-4 sm:p-5">
			<h2 class="text-lg font-semibold">What the languages do by themselves</h2>
			<ul class="mt-3 grid gap-3">
				{#each languages as [name, b] (name)}
					<li class="grid grid-cols-[6rem_minmax(0,1fr)] items-center gap-x-4 sm:grid-cols-[7rem_minmax(0,1fr)]">
						<span class="font-semibold">{name}</span>
						<div class="flex items-center gap-3">
							<span class="h-5 min-w-1 shrink-0 rounded-md bg-primary" style:width="{(b.size / biggest) * 70}%"></span>
							<span class="text-sm whitespace-nowrap tabular-nums">{kilobytes(b.size)}</span>
						</div>
						<p class="col-start-2 text-sm break-words text-muted-foreground">{b.needs.length ? `needs ${b.needs.join(', ')}` : 'needs nothing'}</p>
					</li>
				{/each}
			</ul>
			<p class="mt-4 max-w-4xl border-t pt-4">
				A program that greets, without the names for the debugger. Go puts everything into one file, its garbage collector too. Rust puts its own
				libraries in and takes only those of the system from outside; with the target musl it needs none either. In C, dynamic is what you get
				without saying anything.
			</p>
		</section>
	{:else}
		<section class="surface-solid mt-4 p-4 sm:p-5">
			<Choice label="Mistake" options={failures} value={failure.id} onchoose={(id) => choose({ failure: id })} />
			<p class="mt-5 font-mono text-sm"><span class="text-muted-foreground">$</span> {failure.command}</p>
			<h2 class="mt-3 text-sm font-semibold text-muted-foreground">{failure.who}</h2>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<pre class="mt-1 overflow-x-auto rounded-lg bg-muted p-3 font-mono text-[13px] leading-5" tabindex="0" aria-label="Message" data-testid="message">{failure.shows}</pre>
			<p class="mt-4 max-w-4xl text-lg leading-relaxed" aria-live="polite">{failure.text}</p>
		</section>
	{/if}

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">Why so many steps?</h2>
		<div class="grid max-w-5xl gap-x-10 gap-y-3 md:grid-cols-2">
			<p>
				Because each file is translated on its own, only those that have changed have to be translated again. In a big program that is the
				difference between seconds and an hour. And a library can be handed out as object code, without its source.
			</p>
			<p>
				The price: the compiler sees one file at a time. It cannot put a function from another file into the place of its call. With
				<code class="font-mono text-sm whitespace-nowrap">-flto</code> it gets a second chance when everything is put together. Object files also do
				not say which language they come from, and that is how
				<a class="underline underline-offset-4" href="/explained/ffi">Rust and C</a> get into one program.
			</p>
		</div>
		<h2 class="mt-8 mb-2 text-xl font-semibold">What are these files called elsewhere?</h2>
		<div class="max-w-3xl overflow-x-auto">
			<table class="w-full min-w-96 text-left">
				<thead class="text-sm text-muted-foreground">
					<tr><th class="py-1.5 font-semibold">What</th><th class="font-semibold">Linux</th><th class="font-semibold">macOS</th><th class="font-semibold">Windows</th></tr>
				</thead>
				<tbody>
					{#each [['Object file', '.o', '.o', '.obj'], ['Static library', '.a', '.a', '.lib'], ['Dynamic library', '.so', '.dylib', '.dll']] as [what, ...ends] (what)}
						<tr class="border-t">
							<th class="py-2 font-semibold">{what}</th>
							{#each ends as e, i (i)}<td class="font-mono text-sm">{e}</td>{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	{/snippet}
</Explainer>
