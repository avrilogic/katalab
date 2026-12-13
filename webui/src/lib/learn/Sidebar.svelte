<script lang="ts">
	import { untrack } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import ChevronRight from '@lucide/svelte/icons/chevron-right';
	import { cn } from '#lib/utils.js';
	import { solvedOf, type Course } from './learn.svelte.js';
	import StateMark from './StateMark.svelte';

	let { course, current }: { course: Course; current: string } = $props();

	const open = new SvelteSet<string>();
	let list: HTMLElement;

	const lesson = $derived(course.lessons.find((l) => l.exercises.some((e) => e.id === current))?.id);
	$effect(() => {
		if (lesson) untrack(() => open.add(lesson));
	});
	$effect(() => {
		void current;
		requestAnimationFrame(() => list?.querySelector('[aria-current]')?.scrollIntoView({ block: 'nearest' }));
	});

	function toggle(id: string) {
		if (!open.delete(id)) open.add(id);
	}
</script>

<nav bind:this={list} aria-label="Exercises" class="h-full overflow-y-auto p-2 text-sm">
	<a href="/{course.id}" class="flex items-baseline justify-between rounded-md px-2 py-1.5 font-medium hover:bg-accent">
		{course.name}
		<span class="text-xs font-normal text-muted-foreground tabular-nums">{solvedOf(course.all)}/{course.all.length}</span>
	</a>
	{#each course.lessons as l (l.id)}
		{@const solved = solvedOf(l.exercises)}
		<button
			type="button"
			class="mt-1 flex w-full items-center gap-1 rounded-md px-1 py-1 text-left hover:bg-accent"
			aria-expanded={open.has(l.id)}
			onclick={() => toggle(l.id)}
		>
			<ChevronRight class={cn('size-4 shrink-0 text-muted-foreground transition-transform', open.has(l.id) && 'rotate-90')} />
			<span class="truncate">{l.name}</span>
			<span class={cn('ml-auto text-xs tabular-nums', solved === l.exercises.length ? 'text-success' : 'text-muted-foreground')}
				>{solved}/{l.exercises.length}</span
			>
		</button>
		{#if open.has(l.id)}
			<ul class="ml-3 border-l pl-1">
				{#each l.exercises as e (e.id)}
					<li>
						<a
							href="/{e.id}"
							aria-current={e.id === current ? 'page' : undefined}
							class={cn(
								'flex items-center gap-2 rounded-md px-2 py-1 hover:bg-accent',
								e.id === current && 'bg-accent font-medium text-accent-foreground'
							)}
						>
							<StateMark state={e.state} />
							<span class="truncate">{e.name}</span>
						</a>
					</li>
				{/each}
			</ul>
		{/if}
	{/each}
</nav>
