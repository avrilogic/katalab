<script lang="ts">
	// The tutor on For You (spec 008, story 6). It gets the concept map, what
	// matters and today's list; what it says is text with links to KataLab only.
	import { onMount } from 'svelte';
	import Send from '@lucide/svelte/icons/send';
	import { Button } from '#lib/components/ui/button/index.js';
	import { errorText, tutor } from '#lib/api.js';
	import { TutorPlace, type TutorOffer } from '#lib/gen/katalab/v1/tutor_pb.js';
	import Answer from '#lib/tutor/Answer.svelte';
	import { piecesOf } from '#lib/tutor/text.js';
	import { noFill } from '#lib/no-fill.js';

	const exerciseId = 'for-you';
	let offer = $state.raw<TutorOffer>();
	let askFor = $state.raw<{ providerId: string; name: string }[]>([]);
	let messages = $state.raw<{ id: string; text: string; answer: boolean }[]>([]);
	let writing = $state<string>();
	let question = $state('');
	let problem = $state('');
	let waiting = $state(false);

	onMount(async () => {
		try {
			const res = await tutor.getTutor({ exerciseId });
			offer = res.offers.find((o) => o.place === TutorPlace.FOR_YOU);
			askFor = res.askFor;
			messages = res.messages.map((m) => ({ id: m.id, text: m.text, answer: m.answer }));
		} catch {
			// Without the tutor, For You works as before.
		}
	});

	async function ask(e?: SubmitEvent) {
		e?.preventDefault();
		if (!offer || writing !== undefined) return;
		if (askFor.length) {
			waiting = true;
			return;
		}
		problem = '';
		writing = '';
		const text = question.trim();
		question = '';
		try {
			for await (const { event } of tutor.askTutor({ exerciseId, functionId: offer.functionId, question: text })) {
				if (event.case === 'question') messages = [...messages, { id: event.value.id, text: event.value.text, answer: false }];
				else if (event.case === 'text') writing += event.value;
				else if (event.case === 'answer') messages = [...messages, { id: event.value.id, text: event.value.text, answer: true }];
			}
		} catch (err) {
			problem = errorText(err);
		} finally {
			writing = undefined;
		}
	}

	async function agree() {
		try {
			await tutor.agreeToTutor({ providerIds: askFor.map((p) => p.providerId) });
			askFor = [];
			waiting = false;
			await ask();
		} catch (err) {
			problem = errorText(err);
		}
	}
</script>

{#if offer}
	<section class="surface-solid mt-10 grid max-w-2xl gap-3 rounded-xl p-5" aria-labelledby="coach" data-testid="coach">
		<h2 id="coach" class="text-lg font-semibold">Ask the tutor</h2>
		{#each messages as m (m.id)}
			{#if m.answer}
				<div class="text-sm" data-testid="coach-answer"><Answer pieces={piecesOf(m.text)} /></div>
			{:else}
				<p class="justify-self-end rounded-lg bg-muted px-3 py-2 text-sm">{m.text}</p>
			{/if}
		{/each}
		{#if writing}<div class="text-sm"><Answer pieces={piecesOf(writing, true)} /></div>{/if}
		{#if waiting}
			<div class="grid gap-2 rounded-lg bg-muted p-3 text-sm">
				<p>
					The tutor is an AI of {askFor.map((p) => p.name).join(' and ')}. Your question, your concept map, what matters to you and today's list are
					sent there. Nothing else about you.
				</p>
				<div class="flex gap-2">
					<Button size="sm" onclick={agree}>I agree, ask</Button>
					<Button size="sm" variant="outline" onclick={() => (waiting = false)}>No, thanks</Button>
				</div>
			</div>
		{/if}
		{#if problem}<p class="text-sm text-destructive" role="alert">{problem}</p>{/if}
		<form class="flex gap-2" onsubmit={ask}>
			<input
				{...noFill()}
				class="h-9 min-w-0 grow rounded-md border bg-transparent px-3 text-sm"
				placeholder={offer.name}
				aria-label="Question to the tutor"
				maxlength="2000"
				bind:value={question}
			/>
			<Button type="submit" size="icon" disabled={writing !== undefined} aria-label={offer.name}><Send /></Button>
		</form>
	</section>
{/if}
