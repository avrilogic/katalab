<script lang="ts">
	import { setup } from '#lib/admin/setup.svelte.js';
	import { tutorAdmin } from '#lib/api.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { when } from '#lib/format.js';
	import Answer from '#lib/tutor/Answer.svelte';
	import { piecesOf } from '#lib/tutor/text.js';
</script>

<svelte:head><title>Reports · Tutor · KataLab</title></svelte:head>

<h1 class="mb-2 text-3xl font-semibold">Reports</h1>
<p class="mb-4 text-sm text-muted-foreground">Answers that learners called wrong or unhelpful.</p>

<div class="grid gap-4">
	{#each setup.data!.reports as r (r.messageId)}
		<article class="surface grid gap-3 p-5">
			<p class="text-sm text-muted-foreground">
				<a class="underline underline-offset-4" href="/{r.exerciseId}">{r.exerciseId}</a>, {when(r.createdAt)}
			</p>
			<p class="font-medium whitespace-pre-line">{r.question}</p>
			<Answer pieces={piecesOf(r.answer)} />
			<Button
				size="sm"
				variant="outline"
				class="justify-self-start"
				disabled={setup.busy}
				onclick={() => setup.act(() => tutorAdmin.dismissTutorReport({ messageId: r.messageId }))}>Done</Button
			>
		</article>
	{:else}
		<p class="surface p-6">No answer was reported.</p>
	{/each}
</div>
