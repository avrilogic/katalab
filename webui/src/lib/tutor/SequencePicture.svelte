<script lang="ts">
	import type { TutorSequence } from '#lib/gen/katalab/v1/tutor_pb.js';

	let { sequence }: { sequence: TutorSequence } = $props();

	const count = $derived(sequence.parties.length);
	/** The middle of a party in percent. */
	const x = (n: number) => ((n + 0.5) * 100) / count;
	const line = 56; // px, with two lines of text
</script>

<div class="text-xs" aria-hidden="true">
	<div class="grid gap-2" style:grid-template-columns="repeat({count}, minmax(0, 1fr))">
		{#each sequence.parties as p (p)}
			<p class="truncate rounded-lg bg-muted px-2 py-1.5 text-center font-semibold">{p}</p>
		{/each}
	</div>
	<div class="relative" style:height="{sequence.messages.length * line + 12}px">
		{#each sequence.parties as p, n (p)}
			<span class="absolute inset-y-0 w-px bg-border" style:left="{x(n)}%"></span>
		{/each}
		{#each sequence.messages as m, i (i)}
			{@const alone = m.from === m.to}
			{@const [left, right] = [Math.min(x(m.from), x(m.to)), Math.max(x(m.from), x(m.to))]}
			{@const colour = m.bad ? 'text-destructive' : 'text-primary'}
			{#if alone}
				<p
					class="absolute line-clamp-2 w-max {m.from > 0 && m.from < count - 1 ? '-translate-x-1/2' : ''} rounded border bg-card px-2 py-1 text-center leading-4 wrap-anywhere {m.bad ? 'border-destructive text-destructive' : ''}"
					style:left={m.from === 0 ? '0' : m.from === count - 1 ? undefined : `${x(m.from)}%`}
					style:right={m.from > 0 && m.from === count - 1 ? '0' : undefined}
					style:min-width="{90 / count}%"
					style:top="{i * line + 14}px"
					style:max-width="{150 / count}%"
					title={m.text}>{m.text}</p
				>
			{:else}
				<div class="absolute {colour}" style:left="{left}%" style:width="{right - left}%" style:top="{i * line + 8}px">
					<div class="flex h-8 items-end justify-center px-2 {m.bad ? '' : 'text-foreground'}">
						<p class="line-clamp-2 text-center leading-4 wrap-anywhere" title={m.text}>{m.text}</p>
					</div>
					<div class="relative mt-0.5 border-t-2 border-current {m.bad ? 'border-dashed' : ''}">
						<span
							class="absolute -top-[6px] size-0 border-y-5 border-y-transparent {m.to > m.from
								? 'right-0 border-l-8 border-l-current'
								: 'left-0 border-r-8 border-r-current'}"
						></span>
					</div>
				</div>
			{/if}
		{/each}
	</div>
</div>
<ol class="sr-only">
	{#each sequence.messages as m, i (i)}
		<li>
			{sequence.parties[m.from]}{m.from === m.to ? '' : ` to ${sequence.parties[m.to]}`}: {m.text}{m.bad ? ' (here it goes wrong)' : ''}
		</li>
	{/each}
</ol>
