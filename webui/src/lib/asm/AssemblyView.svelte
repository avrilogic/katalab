<script lang="ts">
	import { untrack } from 'svelte';
	import { errorText, runs } from '#lib/api.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import * as ToggleGroup from '#lib/components/ui/toggle-group/index.js';
	import { RunVerdict } from '#lib/gen/katalab/v1/run_pb.js';
	import { parse, type Listing } from './listing.js';

	// "Show the assembly" (spec 011, story 3): what the compiler makes of the
	// learner's code, beside it, lines linked both ways. The listing is text
	// and is shown as text.
	let {
		exercise,
		source,
		line,
		onhover,
		onclose
	}: {
		exercise: string;
		/** The code in the editor. */
		source: string;
		/** The line of the source that the editor points at; 0 for none. */
		line: number;
		/** A line of the listing points at this line of the source; 0 for none. */
		onhover: (line: number) => void;
		onclose: () => void;
	} = $props();

	const levels = [
		{ value: '0', name: 'None', title: 'No optimization (-O0): every line of code shows up' },
		{ value: '1', name: 'Some', title: 'Some optimization (-O1)' },
		{ value: '2', name: 'Full', title: 'Full optimization (-O2): what a release build runs' }
	];
	let level = $state('0');
	let busy = $state(false);
	let error = $state('');
	let messages = $state('');
	let listing = $state.raw<Listing>();
	let cut = $state(false);
	/** The source and level the listing was made from. */
	let made = $state({ source: '', level: '' });
	let hovered = $state(0);

	async function show() {
		const asked = { source, level };
		busy = true;
		error = '';
		try {
			const res = await runs.showAssembly({ exerciseId: exercise, source: asked.source, level: asked.level });
			made = asked;
			cut = res.cut;
			if (res.result?.verdict === RunVerdict.SOLVED) {
				listing = parse(res.listing);
				messages = '';
			} else {
				listing = undefined;
				messages = (res.result?.steps ?? []).map((s) => s.output).join('\n') || 'It does not compile.';
			}
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
		}
	}

	// At first, and whenever the level changes.
	$effect(() => {
		void level;
		void exercise;
		untrack(show);
	});

	const stale = $derived(!busy && listing !== undefined && made.source !== source);
	const marked = $derived(new Set(listing?.bySource.get(line) ?? []));
	/** Strips the colours of a compiler's messages, which are shown as plain text. */
	const plain = (s: string) => s.replace(/\x1b\[[0-9;]*m/g, '');

	function hover(source: number) {
		hovered = source;
		onhover(source);
	}
</script>

<div class="flex h-full min-h-0 flex-col" data-testid="assembly">
	<div class="flex flex-wrap items-center gap-2 border-b px-2 py-1">
		<span class="text-sm font-semibold">Assembly</span>
		<ToggleGroup.Root type="single" size="sm" variant="outline" bind:value={() => level, (v) => v && (level = v)} aria-label="Optimization">
			{#each levels as l (l.value)}
				<ToggleGroup.Item value={l.value} title={l.title} aria-label={l.title}>{l.name}</ToggleGroup.Item>
			{/each}
		</ToggleGroup.Root>
		{#if busy}<Spinner />{/if}
		{#if stale}
			<Button size="sm" variant="outline" onclick={show}>Changed: show again</Button>
		{/if}
		<Button size="sm" variant="ghost" class="ml-auto" onclick={onclose}>Close</Button>
	</div>
	<div class="min-h-0 flex-1 overflow-auto font-mono text-xs leading-5" role="list" aria-label="Instructions">
		{#if error}
			<p class="p-3 font-sans text-sm text-destructive">{error}</p>
		{:else if messages}
			<pre class="p-3 whitespace-pre-wrap text-destructive">{plain(messages)}</pre>
		{:else if listing}
			{#if listing.lines.length === 0}
				<p class="p-3 font-sans text-sm text-muted-foreground">The compiler made no code from lines of this file.</p>
			{/if}
			{#each listing.lines as l, i (i)}
				<div
					role="listitem"
					class="px-3 whitespace-pre {l.label ? 'font-semibold text-muted-foreground' : ''} {marked.has(i) || (l.source && l.source === hovered)
						? 'kata-line-tutor'
						: ''}"
					onmouseenter={() => hover(l.source)}
					onmouseleave={() => hover(0)}
					data-source={l.source || undefined}
				>
					{l.text}
				</div>
			{/each}
			{#if cut}<p class="p-3 font-sans text-sm text-muted-foreground">The listing is longer than 512 KiB; the rest is left out.</p>{/if}
		{/if}
	</div>
</div>
