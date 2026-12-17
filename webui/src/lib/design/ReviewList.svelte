<script lang="ts">
	import type { TutorReview } from '#lib/gen/katalab/v1/tutor_pb.js';

	// The review of a design: one quiet mark per rubric point (spec 010,
	// story 4). The texts of the model are text, never markup.
	let { review, course }: { review: TutorReview; course: string } = $props();
	const marks: Record<string, { word: string; dot: string }> = {
		covered: { word: 'covered', dot: 'bg-success' },
		partly: { word: 'partly', dot: 'bg-warning' },
		missing: { word: 'missing', dot: 'bg-muted-foreground/40' }
	};
</script>

<div class="grid gap-3" data-testid="review">
	<p class="text-sm font-semibold {review.done ? 'text-success' : ''}">
		{review.done ? 'Every must-have is covered. The task is done.' : 'Not every must-have is covered yet. Improve your design and submit it again.'}
	</p>
	<ul class="grid gap-2.5">
		{#each review.points as p (p.id)}
			{@const m = marks[p.state] ?? marks.missing!}
			<li class="grid grid-cols-[auto_minmax(0,1fr)] gap-x-2.5 text-sm" data-testid="review-point" data-state={p.state}>
				<span class="mt-1.5 size-2.5 rounded-full {m.dot}" aria-hidden="true"></span>
				<div class="grid gap-0.5">
					<p class="font-medium">
						{p.point}
						<span class="font-normal text-muted-foreground">· {m.word}{p.must ? ', must-have' : ''}</span>
					</p>
					<p class="whitespace-pre-line text-muted-foreground">{p.text}</p>
					{#if p.lesson && p.state !== 'covered'}
						<a class="text-xs underline underline-offset-4" href="/{course}/{p.lesson}">The lesson about it</a>
					{/if}
				</div>
			</li>
		{/each}
	</ul>
</div>
