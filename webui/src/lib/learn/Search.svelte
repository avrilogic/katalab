<script lang="ts">
	import { goto } from '$app/navigation';
	import * as Command from '#lib/components/ui/command/index.js';
	import { learn } from './learn.svelte.js';
	import { search } from './search.js';
	import StateMark from './StateMark.svelte';

	let { open = $bindable(false) }: { open?: boolean } = $props();

	let text = $state('');
	let chosen = $state('');
	const all = $derived(learn.courses.flatMap((c) => c.all));
	const found = $derived(search(all, text));
	const courseName = (id: string) => learn.course(id)?.name ?? '';

	$effect(() => {
		if (!open) text = '';
	});
	// Enter takes the best one.
	$effect(() => {
		chosen = found[0]?.id ?? '';
	});

	/** Enter right after typing comes before the list has chosen anew. */
	function enter(e: KeyboardEvent) {
		if (e.key !== 'Enter' || e.isComposing) return;
		e.preventDefault();
		e.stopPropagation();
		const best = found.find((x) => x.id === chosen) ?? found[0];
		if (best) choose(best.id);
	}

	function choose(id: string) {
		open = false;
		void goto(`/${id}`);
	}
</script>

<Command.Dialog bind:open bind:value={chosen} shouldFilter={false} title="Search" description="Search an exercise of any course">
	<Command.Input bind:value={text} onkeydowncapture={enter} placeholder="Name of an exercise or a lesson" />
	<Command.List>
		{#each found as e (e.id)}
			<Command.Item value={e.id} onSelect={() => choose(e.id)}>
				<StateMark state={e.state} />
				<span>{e.name}</span>
				<span class="ml-auto truncate text-xs text-muted-foreground">{courseName(e.course)}, {e.lesson}</span>
			</Command.Item>
		{:else}
			<p class="py-6 text-center text-sm">Nothing found.</p>
		{/each}
	</Command.List>
</Command.Dialog>
