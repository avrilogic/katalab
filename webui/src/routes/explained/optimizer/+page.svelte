<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import { assemblyOf, functions, instructions, levels } from '#lib/explain/content.js';
	import { example } from '#lib/explain/examples.js';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';

	type Version = { id: string; name: string; file: string };
	const fn = $derived(chosen(functions, 'function'));
	const versions = $derived<readonly Version[]>(fn.versions);
	const version = $derived(chosen(versions, 'version'));
	const level = $derived(chosen(levels, 'level'));
	const text = $derived(assemblyOf(version.file, Number(level.id)));
	const count = $derived(instructions(text));
	const before = $derived(instructions(assemblyOf(version.file, 0)));
	const says = $derived((fn.says as Record<string, readonly string[]>)[version.id]![Number(level.id)]);
</script>

<Explainer id="optimizer">
	<div class="flex flex-wrap gap-x-8 gap-y-3">
		<Choice
			label="Function"
			options={functions}
			value={fn.id}
			onchoose={(id) => choose({ function: id, version: 'plain' })}
		/>
		{#if versions.length > 1}
			<Choice label="Version" options={versions} value={version.id} onchoose={(id) => choose({ version: id })} />
		{/if}
		<Choice label="Optimization" options={levels} value={level.id} onchoose={(id) => choose({ level: id })} />
	</div>

	<div class="mt-4 grid items-stretch gap-4 grid-cols-[minmax(0,1fr)] lg:grid-cols-[repeat(2,minmax(0,1fr))]">
		<section class="surface flex flex-col gap-4 p-4 sm:p-5">
			<h2 class="text-lg font-semibold">You write</h2>
			<Code source={example(`${version.file}.c`)} />
			<p class="border-t pt-4 text-lg leading-relaxed" aria-live="polite" data-testid="says">{says}</p>
		</section>
		<section class="surface-solid p-4 sm:p-5">
			<div class="flex flex-wrap items-baseline justify-between gap-x-4">
				<h2 class="text-lg font-semibold">The machine gets</h2>
				<p class="text-2xl font-semibold" data-testid="count">{count} instruction{count === 1 ? '' : 's'}</p>
			</div>
			<!-- Against the same function without optimization. -->
			<div class="mt-2 mb-4 h-2 rounded-full bg-muted" aria-hidden="true">
				<div class="h-2 rounded-full bg-primary transition-[width] duration-300" style:width="{(count / before) * 100}%"></div>
			</div>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<pre class="min-h-80 overflow-x-auto font-mono text-[0.9rem] leading-[21px]" tabindex="0" aria-label="Machine code">{text}</pre>
		</section>
	</div>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">Why is it allowed to do that?</h2>
		<div class="grid max-w-5xl gap-x-10 gap-y-3 md:grid-cols-2">
			<p>
				The standard describes what a correct program does that you can see from outside: output, files, accesses to volatile objects. How it
				gets there is up to the compiler. Some things the standard leaves <strong>undefined</strong>, such as the overflow of an int or two
				threads that touch the same variable without any agreement. The compiler may assume that they never happen.
			</p>
			<p>
				That is why such a program often works while you write it and fails when it is built for release. Let the tools find it early:
				<code class="font-mono text-sm">-Wall -Wextra</code> and
				<code class="font-mono text-sm">-fsanitize=undefined,address</code>, and <code class="font-mono text-sm">-fsanitize=thread</code> for threads.
			</p>
		</div>
	{/snippet}
</Explainer>
