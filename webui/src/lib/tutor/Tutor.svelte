<script lang="ts">
	import Flag from '@lucide/svelte/icons/flag';
	import Send from '@lucide/svelte/icons/send-horizontal';
	import Square from '@lucide/svelte/icons/square';
	import Trash from '@lucide/svelte/icons/trash-2';
	import * as Bubble from '#lib/components/ui/bubble/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Message from '#lib/components/ui/message/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { TutorPlace } from '#lib/gen/katalab/v1/tutor_pb.js';
	import { session } from '#lib/session.svelte.js';
	import DiagramChange from '#lib/design/DiagramChange.svelte';
	import ReviewList from '#lib/design/ReviewList.svelte';
	import type { Diagram } from '#lib/design/work.js';
	import Answer from './Answer.svelte';
	import Change from './Change.svelte';
	import Picture from './Picture.svelte';
	import type { Talk } from './talk.svelte.js';
	import { piecesOf } from './text.js';

	/** On a design task (spec 010): reviews and suggested diagrams belong to it. */
	interface DesignHere {
		course: string;
		diagram: Diagram;
		ondiagram: (d: Diagram) => void;
	}
	let { talk, onlines, design }: { talk: Talk; onlines?: (first: number) => void; design?: DesignHere } = $props();
	const what = $derived(design ? 'task' : 'exercise');

	const free = $derived(talk.offersAt(TutorPlace.QUESTION)[0]);
	const empty = $derived(!talk.messages.length && !talk.busy);
	let question = $state('');
	let end = $state<HTMLElement>();

	// The newest words stay in sight, unless the reader has scrolled away.
	let follow = true;
	$effect(() => {
		void talk.writing;
		void talk.messages;
		if (follow && (talk.busy || talk.messages.length)) end?.scrollIntoView({ block: 'nearest' });
	});
	$effect(() => {
		if (!end) return;
		const seen = new IntersectionObserver(([e]) => (follow = !!e?.isIntersecting), { rootMargin: '0px 0px 160px 0px' });
		seen.observe(end);
		return () => seen.disconnect();
	});

	async function send(e?: SubmitEvent) {
		e?.preventDefault();
		const text = question.trim();
		if (!free || !text || talk.busy) return;
		question = '';
		if (!(await talk.ask(free, text))) question ||= text;
	}
	function key(e: KeyboardEvent) {
		if (e.key !== 'Enter' || e.shiftKey || e.isComposing) return;
		// Ctrl+Enter runs the code, also from here.
		if (e.ctrlKey || e.metaKey) return;
		e.preventDefault();
		void send();
	}
</script>

{#if !session.me}
	<div class="grid justify-items-start gap-3 text-sm" data-testid="tutor-guest">
		<p>The tutor explains errors and code and shows you the next step. It is an AI and costs money to run, so it is for members.</p>
		<div class="flex gap-2">
			{#if session.site?.registration}<Button href="/register" size="sm">Create a free account</Button>{/if}
			<Button href="/login?next={encodeURIComponent(`/${talk.desk.id}`)}" size="sm" variant="outline">Sign in</Button>
		</div>
	</div>
{:else}
	<div class="flex grow flex-col gap-4" data-testid="tutor">
		{#if empty && !talk.waiting && talk.offers.length}
			<p class="text-sm text-muted-foreground">
				{design ? 'Ask about this task. The tutor sees your design.' : 'Stuck? Ask about this exercise. The tutor sees your code and the last result.'}
			</p>
		{:else if empty && !talk.offers.length && !talk.problem}
			<p class="text-sm text-muted-foreground">The tutor has a break at the moment.</p>
		{/if}

		{#each talk.messages as m, i (m.id || i)}
			{#if m.answer}
				<Message.Root>
					<Message.Content>
						<Answer pieces={piecesOf(m.text)} {onlines} />
						{#if m.change}
							{@const offer = m.offer}
							<Change
								change={m.change}
								source={talk.desk.draft.source}
								ontake={(source) => talk.desk.draft.write(source)}
								onagain={offer && !talk.busy ? () => void talk.ask(offer) : undefined}
							/>
						{:else if m.changeLost}
							<p class="text-sm text-muted-foreground">There was a change, but it did not fit your code. Please ask again.</p>
						{/if}
						{#if m.review && design}
							<div class="mt-3 rounded-lg border p-3"><ReviewList review={m.review} course={design.course} /></div>
						{:else if m.reviewLost}
							<p class="text-sm text-muted-foreground" data-testid="review-lost">
								The review did not come in the form it has to have, so it was left out. Please submit your design again.
							</p>
						{/if}
						{#if m.diagram && design}
							<DiagramChange suggested={m.diagram} current={design.diagram} ontake={design.ondiagram} />
						{/if}
						{#each m.pictures ?? [] as p, j (j)}<Picture picture={p} {onlines} onhelped={m.id ? () => talk.helped(m.id, j) : undefined} />{/each}
						<Message.Footer class="px-0">
							{#if m.incomplete}<span>This answer is not complete.</span>{/if}
							{#if m.reported}
								<span>Reported, thank you.</span>
							{:else if m.id}
								<Button variant="ghost" size="xs" class="-ml-2 text-muted-foreground" onclick={() => talk.report(m.id)}
									><Flag /> Wrong or unhelpful</Button
								>
							{/if}
						</Message.Footer>
					</Message.Content>
				</Message.Root>
			{:else}
				<Message.Root align="end">
					<Message.Content>
						<Bubble.Root variant="muted" align="end"><Bubble.Content class="whitespace-pre-line">{m.text}</Bubble.Content></Bubble.Root>
					</Message.Content>
				</Message.Root>
			{/if}
		{/each}
		{#if talk.busy}
			<div aria-live="polite" aria-busy="true">
				{#if talk.writing}
					<Answer pieces={piecesOf(talk.writing, true)} {onlines} />
					{#if talk.checking}
						<p class="mt-3 flex items-center gap-2 text-sm text-muted-foreground"><Spinner /> Running the change…</p>
					{/if}
				{:else}
					<p class="flex items-center gap-2 text-sm text-muted-foreground"><Spinner /> Thinking…</p>
				{/if}
			</div>
		{/if}

		{#if talk.waiting}
			<div class="grid gap-3 rounded-lg border p-4 text-sm" data-testid="tutor-agree">
				<p class="font-semibold">Before your first question</p>
				<p>
					The tutor is an AI of {talk.askFor.map((p) => p.name).join(' and ')}. {design
						? 'Your question, this task and your design are sent there.'
						: 'Your question, this exercise, your code and its last output are sent there.'} Your name and e-mail address are not. Write nothing personal into your {design ? 'design' : 'code'} or your question.
				</p>
				<p>
					Conversations are deleted after 30 days, or by you at any time. More in the
					<a class="underline underline-offset-4" href="/privacy">privacy notice</a>.
				</p>
				<div class="flex gap-2">
					<Button size="sm" onclick={() => talk.agree()}>I agree, ask</Button>
					<Button size="sm" variant="outline" onclick={() => (talk.waiting = undefined)}>No, thanks</Button>
				</div>
			</div>
		{/if}
		{#if talk.problem}<p class="text-sm text-destructive" role="alert">{talk.problem}</p>{/if}
		<!-- The margin is the height of the field below, which covers what lies behind it. -->
		<div bind:this={end} class="scroll-mb-44"></div>

		{#if talk.offers.length}
			<div class="sticky bottom-0 -mx-4 mt-auto -mb-4 grid gap-2 border-t bg-card p-4">
				<!-- One row also on a phone; it can be pushed sideways. -->
				<div class="-mx-1 flex items-center gap-2 overflow-x-auto p-1">
					{#if talk.busy}
						<Button size="sm" variant="outline" onclick={() => talk.stop()}><Square /> Stop</Button>
					{:else}
						{#each talk.offersAt(TutorPlace.EXERCISE) as o (o.functionId)}
							<Button size="sm" variant="outline" onclick={() => talk.ask(o)}>{o.name}</Button>
						{/each}
						{#if talk.messages.length}
							<Button
								size="icon-sm"
								variant="ghost"
								class="ml-auto"
								onclick={() => talk.clear()}
								aria-label="Delete this conversation"
								title="Delete this conversation"><Trash /></Button
							>
						{/if}
					{/if}
				</div>
				{#if free}
					<form class="flex items-end gap-2" onsubmit={send}>
						<Textarea
							bind:value={question}
							onkeydown={key}
							rows={1}
							maxlength={2000}
							class="max-h-40 min-h-9"
							placeholder="Ask about this {what}"
							aria-label="Your question"
						/>
						<Button type="submit" size="icon" disabled={talk.busy || !question.trim()} aria-label={free.name}><Send /></Button>
					</form>
				{/if}
				<p class="text-xs text-muted-foreground">Answers come from an AI and can be wrong.</p>
			</div>
		{/if}
	</div>
{/if}
