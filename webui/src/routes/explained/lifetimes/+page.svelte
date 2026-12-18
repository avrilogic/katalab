<script lang="ts">
	import Check from '@lucide/svelte/icons/circle-check';
	import Cross from '@lucide/svelte/icons/circle-x';
	import Band from '#lib/explain/Band.svelte';
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import { lives, saysOf, type Life } from '#lib/explain/content.js';
	import { example } from '#lib/explain/examples.js';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';

	type Variant = { id: string; name: string; title: string; text: string; marked?: number; gone?: number; lives: Life[] };
	const line = 26; // px, as in Code.svelte
	const variant = $derived(chosen<Variant>(lives, 'program'));
	const says = $derived(saysOf(variant.id));
	const source = $derived(example(`lifetimes_${variant.id}.rs`));
</script>

<Explainer id="lifetimes">
	<Choice label="Program" options={lives} value={variant.id} onchoose={(id) => choose({ program: id })} />

	<div class="mt-4 grid items-stretch gap-4 grid-cols-[minmax(0,1fr)] lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
		<section class="surface-solid p-4 sm:p-5" aria-label="The program and the lives of its values">
			<div class="flex gap-3">
				<div class="relative shrink-0" style:width="126px" aria-hidden="true">
					{#each variant.lives as l, i (l.name)}
						<div class="absolute" style:left="{i * 44}px" style:top="{(l.from - 1) * line + 3}px">
							<Band height={(l.to - l.from + 1) * line - 6} belt={l.belt} />
						</div>
						<!-- Above its ribbon, so that the name and the colour belong together. -->
						<span
							class="absolute text-center font-mono text-xs font-semibold"
							style:left="{i * 44 - 8}px"
							style:width="46px"
							style:top="{(l.from - 1) * line - 15}px">{l.name}</span
						>
					{/each}
					{#if variant.gone}
						<span class="absolute left-10 w-[86px] border-t-[3px] border-dashed border-foreground" style:top="{variant.gone * line - 2}px"></span>
					{/if}
				</div>
				<div class="min-w-0 flex-1"><Code {source} marked={variant.marked ? [variant.marked] : []} /></div>
			</div>
			<ul class="sr-only">
				{#each variant.lives as l (l.name)}<li>{l.name}, {l.role}: from line {l.from} to line {l.to}</li>{/each}
			</ul>
			<p class="mt-3 text-sm text-muted-foreground">
				A ribbon runs from the line where a value begins to the line of its end. a and b own their text;
				{variant.lives.length > 2 ? 'result only borrows, and its ribbon ends with its last use.' : 'for result the compiler could not draw one.'}
				{#if variant.gone}The dashed line: b is gone.{/if}
			</p>
		</section>

		<section class="surface flex flex-col gap-3 p-4 sm:p-5" aria-live="polite" data-testid="verdict">
			<h2 class="flex items-start gap-2 text-xl leading-snug font-semibold {says.compiles ? 'text-success' : 'text-destructive'}">
				{#if says.compiles}<Check class="mt-1 size-5 shrink-0" />{:else}<Cross class="mt-1 size-5 shrink-0" />{/if}
				{variant.title}
			</h2>
			<p class="text-lg leading-relaxed">{variant.text}</p>
			<h3 class="mt-auto text-sm font-semibold text-muted-foreground">{says.compiles ? 'The program prints' : 'The compiler says'}</h3>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<pre class="max-h-64 overflow-auto rounded-lg bg-muted p-3 font-mono text-[13px] leading-5" tabindex="0" aria-label="Output">{says.says}</pre>
		</section>
	</div>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">And in C?</h2>
		<p class="max-w-3xl">
			The same mistake compiles in C: a pointer into memory that is gone. Nobody stops you, and the program may even seem to work. Rust's rule
			is the one a careful C programmer keeps in mind anyway; here the compiler checks it, and it costs nothing while the program runs.
		</p>
	{/snippet}
</Explainer>
