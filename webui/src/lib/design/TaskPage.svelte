<script lang="ts">
	import { onMount } from 'svelte';
	import CircleCheck from '@lucide/svelte/icons/circle-check';
	import Sparkles from '@lucide/svelte/icons/sparkles';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import Legal from '#lib/components/Legal.svelte';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { courses as api, errorText } from '#lib/api.js';
	import { WorkState, type RubricPoint } from '#lib/gen/katalab/v1/course_pb.js';
	import { TutorPlace } from '#lib/gen/katalab/v1/tutor_pb.js';
	import { learn, nextUnsolved, type Course, type Desk } from '#lib/learn/learn.svelte.js';
	import Markdown from '#lib/learn/Markdown.svelte';
	import { noFill } from '#lib/no-fill.js';
	import { session } from '#lib/session.svelte.js';
	import Answer from '#lib/tutor/Answer.svelte';
	import { talkOf } from '#lib/tutor/talk.svelte.js';
	import { piecesOf } from '#lib/tutor/text.js';
	import Tutor from '#lib/tutor/Tutor.svelte';
	import Diagram from './Diagram.svelte';
	import ReviewList from './ReviewList.svelte';
	import { isEmpty, readDesign, writeDesign, type Design, type Diagram as DiagramData } from './work.js';

	// A design task (spec 010, stories 3 and 4): the diagram on the left in
	// place of the editor, the steps, the review and the tutor on the right.
	// The design is the work's text, so it is saved and synced like code.
	let { course, id }: { course: Course; id: string } = $props();

	const at = $derived(course.all.findIndex((e) => e.id === id));
	const here = $derived(course.all[at]);
	const following = $derived(nextUnsolved(course.all, at));
	const solved = $derived(here?.state === WorkState.SOLVED);
	let desk = $state.raw<Desk>();
	let error = $state('');
	let tab = $state('task');

	onMount(() => {
		learn.open(id).then(
			(d) => (desk = d),
			(err) => (error = errorText(err))
		);
		const leave = () => void desk?.draft.flush();
		const hidden = () => document.visibilityState === 'hidden' && leave();
		document.addEventListener('visibilitychange', hidden);
		window.addEventListener('online', leave);
		return () => {
			document.removeEventListener('visibilitychange', hidden);
			window.removeEventListener('online', leave);
			leave();
		};
	});

	const design = $derived(desk ? readDesign(desk.draft.source) : undefined);
	function edit(change: (d: Design) => Design) {
		if (desk) desk.draft.write(writeDesign(change(readDesign(desk.draft.source))));
	}
	const drawn = (diagram: DiagramData) => edit((d) => ({ ...d, diagram }));

	const talk = $derived(session.me && session.site?.tutor && desk ? talkOf(desk) : undefined);
	const reviewOffer = $derived(talk?.offersAt(TutorPlace.DESIGN_REVIEW)[0]);
	const reviews = $derived((talk?.messages ?? []).filter((m) => m.review || m.reviewLost));
	const latest = $derived(reviews.at(-1));
	/** The tutor could not review: then the learner compares and ticks. */
	let compare = $state(false);
	let example = $state.raw<{ design: Design; rubric: RubricPoint[] }>();
	let busy = $state(false);
	let problem = $state('');

	$effect(() => {
		if (latest?.review?.done) learn.note(id, WorkState.SOLVED);
	});

	async function submit() {
		problem = '';
		if (!design || isEmpty(design)) {
			problem = 'There is nothing to submit yet: write a step or draw a box first.';
			return;
		}
		await desk?.draft.flush();
		if (reviewOffer && talk && !compare) {
			tab = 'review';
			await talk.ask(reviewOffer);
			// A limit or a break of the tutor: compare with the example instead.
			if (talk.problem) compare = true;
			return;
		}
		await showExample();
	}
	async function showExample() {
		problem = '';
		busy = true;
		try {
			const res = await api.getDesignExample({ exerciseId: id, source: desk?.draft.source ?? '' });
			example = { design: readDesign(res.example), rubric: res.rubric };
			tab = 'review';
		} catch (err) {
			problem = errorText(err);
		} finally {
			busy = false;
		}
	}
	async function tick() {
		busy = true;
		problem = '';
		try {
			const { work } = await api.tickDesign({ exerciseId: id });
			learn.note(id, work!.state);
		} catch (err) {
			problem = errorText(err);
		} finally {
			busy = false;
		}
	}

	const saving = $derived.by(() => {
		switch (desk?.draft.state) {
			case 'saving':
			case 'unsaved':
				return 'Saving…';
			case 'offline':
				return 'Not saved: no connection. Your design is kept in this browser.';
			case 'refused':
				return desk.draft.reason;
			case 'conflict':
				return 'Not saved';
			default:
				return session.me ? 'Saved' : 'Kept in this browser';
		}
	});
	const steps = $derived((desk?.task?.steps ?? []).filter((s) => s.id !== 'diagram'));
	const canTick = $derived(!solved && (!reviewOffer || compare));
</script>

<svelte:head><title>{here?.name ?? 'Design task'} · KataLab</title></svelte:head>

{#snippet exampleView(e: { design: Design; rubric: RubricPoint[] })}
	<div class="grid gap-4" data-testid="example">
		<div class="grid gap-2">
			<h3 class="font-semibold">The rubric</h3>
			<ul class="grid gap-1.5 text-sm">
				{#each e.rubric as p (p.id)}
					<li class="flex gap-2">
						<span class="shrink-0 rounded-full px-2 py-0.5 text-xs {p.must ? 'bg-primary/15 font-semibold' : 'bg-muted'}">{p.must ? 'must' : 'bonus'}</span>
						<span>{p.text} <a class="text-xs text-muted-foreground underline underline-offset-4" href="/{course.id}/{p.lesson}">lesson</a></span>
					</li>
				{/each}
			</ul>
		</div>
		<div class="grid gap-2">
			<h3 class="font-semibold">One possible design</h3>
			<p class="text-xs text-muted-foreground">There is more than one good design. Compare the goals, not the boxes.</p>
			<Diagram diagram={e.design.diagram} readonly label="One possible design" />
			{#each desk?.task?.steps ?? [] as s (s.id)}
				{#if e.design.steps[s.id]}
					<div>
						<p class="text-sm font-semibold">{s.title}</p>
						<p class="text-sm whitespace-pre-line text-muted-foreground">{e.design.steps[s.id]}</p>
					</div>
				{/if}
			{/each}
		</div>
	</div>
{/snippet}

<div class="flex h-full flex-col gap-2 px-2 pb-2 lg:flex-row" data-testid="task">
	<section class="surface-solid flex min-w-0 flex-1 flex-col gap-3 overflow-y-auto p-3">
		<div class="flex flex-wrap items-center gap-2">
			<a href="/{course.id}" class="text-sm text-muted-foreground underline-offset-4 hover:underline">{course.name}</a>
			<span aria-hidden="true" class="text-muted-foreground">›</span>
			<h1 class="text-base font-semibold">{here?.name ?? ''}</h1>
			{#if solved}<span class="inline-flex items-center gap-1 text-sm text-success"><CircleCheck class="size-4" /> done</span>{/if}
			<span
				class="ml-auto truncate text-xs {['offline', 'refused', 'conflict'].includes(desk?.draft.state ?? '') ? 'text-destructive' : 'text-muted-foreground'}"
				role="status"
				data-testid="saving">{desk ? saving : ''}</span
			>
			<Button size="sm" onclick={submit} disabled={!desk || talk?.busy || busy} data-testid="submit">
				{#if talk?.busy || busy}<Spinner />{:else if reviewOffer && !compare}<Sparkles />{/if}
				{reviewOffer && !compare ? 'Submit for review' : 'Submit and compare'}
			</Button>
		</div>
		{#if desk?.draft.state === 'conflict'}
			<Alert.Root>
				<Alert.Title>There are two versions of your design</Alert.Title>
				<Alert.Description>
					<p>The other one was saved on another device, in another tab or before you signed in. Which one do you want to keep?</p>
					<div class="mt-2 flex gap-2">
						<Button size="sm" onclick={() => desk?.draft.keep('mine')}>The one on this page</Button>
						<Button size="sm" variant="outline" onclick={() => desk?.draft.keep('theirs')}>The other one</Button>
					</div>
				</Alert.Description>
			</Alert.Root>
		{/if}
		{#if error}<Alert.Root variant="destructive"><Alert.Description>{error}</Alert.Description></Alert.Root>{/if}
		{#if problem}<p class="text-sm text-destructive" role="alert">{problem}</p>{/if}
		{#if desk?.task && design}
			<Diagram diagram={design.diagram} onchange={drawn} maxBoxes={desk.task.maxBoxes} maxArrows={desk.task.maxArrows} label="Your high-level design" />
		{:else if !error}
			<p class="flex items-center gap-2 text-sm text-muted-foreground"><Spinner /> Loading…</p>
		{/if}
	</section>

	<section class="flex min-w-0 flex-col gap-2 lg:w-2/5 lg:overflow-y-auto lg:rounded-2xl" aria-label="Task, steps and review">
		{#if desk?.task && design}
			{@const t = desk.task}
			<Tabs.Root bind:value={tab} class="flex grow flex-col gap-2">
				<div class="surface-solid shrink-0 p-1.5">
					<Tabs.List class="w-full">
						<Tabs.Trigger value="task">Task</Tabs.Trigger>
						<Tabs.Trigger value="steps">Steps</Tabs.Trigger>
						<Tabs.Trigger value="review">Review</Tabs.Trigger>
						{#if talk}<Tabs.Trigger value="tutor"><Sparkles /> Tutor</Tabs.Trigger>{/if}
					</Tabs.List>
				</div>
				<Tabs.Content value="task" class="surface-solid grid content-start gap-4 p-4">
					<Markdown text={t.product} />
					<div>
						<h2 class="mb-1 text-sm font-semibold">What it must do</h2>
						<ul class="list-disc space-y-1 pl-5 text-sm">{#each t.functional as r, i (i)}<li>{r}</li>{/each}</ul>
					</div>
					<div>
						<h2 class="mb-1 text-sm font-semibold">How well</h2>
						<ul class="list-disc space-y-1 pl-5 text-sm">{#each t.nonFunctional as r, i (i)}<li>{r}</li>{/each}</ul>
					</div>
					<div>
						<h2 class="mb-1 text-sm font-semibold">The steps</h2>
						<ol class="list-decimal space-y-0.5 pl-5 text-sm">{#each t.steps as s (s.id)}<li>{s.title}</li>{/each}</ol>
						<p class="mt-2 text-xs text-muted-foreground">
							Write the steps in the tab "Steps" and draw the high-level design on the canvas, with at most {t.maxBoxes} boxes and {t.maxArrows} arrows. Then
							submit it.
						</p>
					</div>
					{#if !session.me}
						<p class="border-t pt-4 text-sm text-muted-foreground" data-testid="guest">
							Your design is kept in this browser only. Members get a review by the tutor; without it you compare your design with the rubric and an example.
						</p>
					{/if}
				</Tabs.Content>
				<Tabs.Content value="steps" class="surface-solid grid content-start gap-5 p-4" data-testid="steps">
					{#each t.steps as s, i (s.id)}
						<div class="grid gap-1.5">
							<label for="step-{s.id}" class="text-sm font-semibold">{i + 1}. {s.title}</label>
							<p class="text-xs text-muted-foreground">{s.prompt}</p>
							{#if s.id === 'diagram'}
								<p class="text-sm">Draw it on the canvas{design.diagram.boxes.length ? `: ${design.diagram.boxes.length} boxes so far.` : '.'}</p>
							{:else}
								<Textarea
									id="step-{s.id}"
									rows={4}
									maxlength={4000}
									value={design.steps[s.id] ?? ''}
									oninput={(e) => {
										const v = e.currentTarget.value;
										edit((d) => ({ ...d, steps: { ...d.steps, [s.id]: v } }));
									}}
									{...noFill()}
								/>
							{/if}
						</div>
					{/each}
					{#if !steps.length}<p class="text-sm text-muted-foreground">This task has no steps.</p>{/if}
				</Tabs.Content>
				<Tabs.Content value="review" class="surface-solid grid content-start gap-4 p-4" data-testid="review-tab">
					{#if solved}
						<p class="flex items-center gap-2 font-semibold text-success"><CircleCheck class="size-5" /> This task is done.</p>
						{#if following}<Button href="/{following.id}" class="justify-self-start">Next: {following.name}</Button>{/if}
					{/if}
					{#if talk?.busy && tab === 'review'}
						<div aria-live="polite" aria-busy="true" class="grid gap-2">
							<p class="flex items-center gap-2 text-sm text-muted-foreground"><Spinner /> The tutor reviews your design…</p>
							{#if talk.writing}<Answer pieces={piecesOf(talk.writing, true)} />{/if}
						</div>
					{:else if latest?.review}
						<Answer pieces={piecesOf(latest.text)} />
						<ReviewList review={latest.review} course={course.id} />
						<p class="text-xs text-muted-foreground">Disagree with a point? Ask about it in the tab "Tutor".</p>
					{:else if latest?.reviewLost}
						<p class="text-sm" data-testid="review-lost">The review did not come in the form it has to have, so it was left out. Please submit again.</p>
					{:else if !example}
						<p class="text-sm text-muted-foreground">
							{reviewOffer && !compare
								? 'Submit your design, and the tutor reviews it against a rubric written for this task: what a design must have, good ideas, typical mistakes.'
								: 'Submit your design to see the rubric of this task and one possible design to compare yours with. Then you mark it as done yourself.'}
						</p>
					{/if}
					{#if talk?.problem && compare}
						<p class="text-sm">The tutor cannot review now. Compare your design with the rubric and an example instead.</p>
					{/if}
					{#if example}
						{@render exampleView(example)}
						{#if canTick}
							<Button onclick={tick} disabled={busy} class="justify-self-start" data-testid="tick">I have compared my design: mark the task as done</Button>
						{/if}
					{:else if reviews.length || solved || compare}
						<Button variant="outline" size="sm" class="justify-self-start" onclick={showExample} disabled={busy}>Show one possible design</Button>
					{/if}
				</Tabs.Content>
				{#if talk}
					<Tabs.Content value="tutor" class="surface-solid flex grow flex-col overflow-visible! p-4">
						{#key talk}<Tutor {talk} design={{ course: course.id, diagram: design.diagram, ondiagram: drawn }} />{/key}
					</Tabs.Content>
				{/if}
			</Tabs.Root>
			<Legal class="px-2 pb-1" />
		{/if}
	</section>
</div>
