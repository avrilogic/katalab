<script lang="ts">
	// What has happened, day by day.
	import { timestampDate } from '@bufbuild/protobuf/wkt';
	import { timeOf, when } from '#lib/format.js';
	import { cn } from '#lib/utils.js';
	import { byDay, type Same } from './days.js';
	import { lookOf } from './kinds.js';
	import type { List } from './list.svelte.js';

	let {
		list,
		most = Infinity,
		left = () => {}
	}: {
		list: List;
		/** Shows so many. */
		most?: number;
		/** Somebody went to the page that one is about. */
		left?: () => void;
	} = $props();

	const days = $derived(byDay(list.entries.slice(0, most)));
	/** Those of which each one is shown. */
	let open = $state<string[]>([]);
	const shown = (same: Same): Same[] => (open.includes(same[0].id) ? same.map((e) => [e]) : [same]);

	function look(same: Same) {
		list.read(same);
		left();
	}
</script>

{#each days as { day, all } (day)}
	<section class="not-first:mt-4">
		<h3 class="border-b pb-1.5 text-xs font-medium text-muted-foreground">{day}</h3>
		<ul>
			{#each all.flatMap(shown) as same (same[0].id)}
				{const e = $derived(same[0])}
				{const Icon = $derived(lookOf(e.kind).icon)}
				{const at = $derived(timestampDate(e.at!))}
				<li class="flex items-start gap-3 border-b py-3 text-sm last:border-0">
					<span
						class={cn(
							'grid size-8 shrink-0 place-content-center rounded-full bg-muted text-muted-foreground [&>svg]:size-4',
							!e.read && 'bg-primary/10 text-primary'
						)}><Icon /></span
					>
					<div class="min-w-0 grow">
						<p>
							<a href={e.target} class={cn('hover:underline', !e.read && 'font-medium')} onclick={() => look(same)}>{e.title}</a>
							{#if same.length > 1}
								<button
									type="button"
									class="ml-1 rounded-full border px-2 text-xs text-muted-foreground hover:bg-accent"
									aria-label="Show all {same.length}: {e.title}"
									onclick={() => open.push(e.id)}>{same.length} times</button
								>
							{/if}
						</p>
						<p class="wrap-anywhere whitespace-pre-line text-muted-foreground">{e.text}</p>
						<time class="text-xs text-muted-foreground" datetime={at.toISOString()} title={when(e.at)}>{timeOf(at)}</time>
					</div>
					{#if !e.read}
						<button
							type="button"
							class="grid size-8 shrink-0 place-content-center rounded-md hover:bg-accent"
							aria-label="Mark as read: {e.title}"
							title="Mark as read"
							disabled={list.busy}
							onclick={() => list.read(same)}><span class="size-2 rounded-full bg-primary"></span></button
						>
					{/if}
				</li>
			{/each}
		</ul>
	</section>
{/each}
