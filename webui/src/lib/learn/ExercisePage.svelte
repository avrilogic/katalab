<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import Keyboard from '@lucide/svelte/icons/keyboard';
	import Lightbulb from '@lucide/svelte/icons/lightbulb';
	import PanelLeft from '@lucide/svelte/icons/panel-left';
	import Play from '@lucide/svelte/icons/play';
	import Rotate from '@lucide/svelte/icons/rotate-ccw';
	import SearchIcon from '@lucide/svelte/icons/search';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import * as AlertDialog from '#lib/components/ui/alert-dialog/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Kbd } from '#lib/components/ui/kbd/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { courses as api, errorText, practice } from '#lib/api.js';
	import { WorkState } from '#lib/gen/katalab/v1/course_pb.js';
	import { RunVerdict } from '#lib/gen/katalab/v1/run_pb.js';
	import BookOpen from '@lucide/svelte/icons/book-open';
	import { explainersOf, hrefOf } from '#lib/explain/explainers.js';
	import Compare from '#lib/learn/Compare.svelte';
	import Editor from '#lib/learn/Editor.svelte';
	import { reporting } from '#lib/report/report.svelte.js';
	import { languageNames, learn, nextUnsolved, preferredLanguage, slowWords, stepNames, verdicts, type Desk } from '#lib/learn/learn.svelte.js';
	import Markdown from '#lib/learn/Markdown.svelte';
	import Rich from '#lib/math/Rich.svelte';
	import Output from '#lib/learn/Output.svelte';
	import Search from '#lib/learn/Search.svelte';
	import { actionOf, keysFor, shortcuts, type Action } from '#lib/learn/shortcuts.js';
	import Sidebar from '#lib/learn/Sidebar.svelte';
	import Legal from '#lib/components/Legal.svelte';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import { TutorPlace } from '#lib/gen/katalab/v1/tutor_pb.js';
	import { talkOf } from '#lib/tutor/talk.svelte.js';
	import Tutor from '#lib/tutor/Tutor.svelte';
	import Sparkles from '@lucide/svelte/icons/sparkles';
	import Cpu from '@lucide/svelte/icons/cpu';
	import Silk from '#lib/silk/Silk.svelte';
	import { session } from '#lib/session.svelte.js';
	import { cn } from '#lib/utils.js';
	import { storage } from '#lib/learn/guest.js';
	import { offersWanted, patience, refuseOffers, works } from '#lib/learn/tries.js';

	const id = $derived(`${page.params.course}/${page.params.exercise}`);
	/** A review from For You: a copy of the original that saves nothing (spec 008). */
	const reviewFor = $derived(session.me ? (page.url.searchParams.get('review') ?? '') : '');
	const course = $derived(learn.course(page.params.course));
	/** A problem is opened in a language; its entry in the course has none (spec 009). */
	const problems = $derived(course?.kind === 'problems');
	const entry = $derived(problems ? id.slice(0, id.lastIndexOf('/')) : id);
	const needsLanguage = $derived(problems && course?.all.some((e) => e.id === id));
	const at = $derived(course?.all.findIndex((e) => e.id === entry) ?? -1);
	const here = $derived(course?.all[at]);
	const explained = $derived.by(() => {
		// A problem's entry has no language; its pattern is the lesson.
		const lesson = course?.lessons.find((l) => l.exercises.some((e) => e.id === entry));
		return course && lesson ? explainersOf(course.id, lesson.id) : [];
	});
	const following = $derived(course ? nextUnsolved(course.all, at) : undefined);

	let desk = $state.raw<Desk>();
	const solved = $derived(desk?.problemInfo ? desk.solvedIn.includes(desk.language) : here?.state === WorkState.SOLVED);
	let error = $state('');
	let editor = $state<Editor>();
	let sidebar = $state(true);
	let searching = $state(false);
	let helping = $state(false);
	let resetting = $state(false);
	let comparing = $state(false);
	let solution = $state('');
	let explanation = $state('');

	onMount(() => {
		if (!learn.loaded) learn.load().catch((err) => (error = errorText(err)));
		const leave = () => void desk?.draft.flush();
		const hidden = () => document.visibilityState === 'hidden' && leave();
		document.addEventListener('visibilitychange', hidden);
		window.addEventListener('online', leave);
		return () => {
			document.removeEventListener('visibilitychange', hidden);
			window.removeEventListener('online', leave);
			desk?.stop();
			leave();
		};
	});

	// Another exercise: the one before is saved, its run ends.
	$effect(() => {
		const wanted = id;
		const review = reviewFor;
		error = '';
		// Which course it is, and so whether a language is missing, is known
		// once the courses are there.
		if (!learn.loaded) return;
		if (needsLanguage) {
			void goto(`/${id}/${preferredLanguage(storage(), course?.languages ?? [])}`, { replaceState: true });
			return;
		}
		(review ? learn.review(wanted, review) : learn.open(wanted)).then(
			(d) => {
				if (wanted !== id || review !== reviewFor) return;
				const before = untrack(() => desk);
				if (before && before !== d) {
					before.stop();
					void before.draft.flush();
				}
				desk = d;
			},
			(err) => {
				if (wanted === id) error = errorText(err);
			}
		);
	});
	// The neighbours are probably next.
	$effect(() => {
		if (desk?.problemInfo) storage()?.setItem('katalab:problem-language', desk.language);
	});
	$effect(() => {
		if (desk?.id === id && course && !problems) learn.prepare([course.all[at + 1]?.id, course.all[at - 1]?.id, following?.id]);
	});

	const guest = $derived(!session.me);
	// "Show the assembly" (spec 011, story 3): C and Rust exercises, for
	// members; the page of the listing comes only when it is opened.
	const assemblyView = () => import('#lib/asm/AssemblyView.svelte');
	let assembly = $state(false);
	const canAssemble = $derived(!guest && !!desk && !desk.problemInfo && (desk.language === 'c' || desk.language === 'rust'));
	let pointed = $state(0);
	let linked = $state(0);
	// The stepper of a run in assembly (spec 011, story 2).
	const stepperView = () => import('#lib/asm/Stepper.svelte');
	let stepped = $state(0);
	let showSteps = $state(false);
	$effect(() => {
		void desk?.result;
		stepped = 0;
		showSteps = false;
	});
	/** The concepts of the exercise, the main one first. */
	const concepts = $derived((desk?.concepts ?? []).map((id) => ({ id, name: learn.concepts.find((c) => c.id === id)?.name ?? id })));
	/** Exercises whose opened hint is noted for the concept map, once each. */
	const hinted = new Set<string>();

	const hasTutor = $derived(!!session.site?.tutor);
	const talk = $derived(hasTutor && desk ? talkOf(desk) : undefined);
	let tab = $state('task');
	let selected = $state<{ first: number; last: number }>();
	/** Guests see what there is; the tutor then invites them. */
	const atError = $derived(guest ? [{ functionId: '', name: 'Explain this error' }] : (talk?.offersAt(TutorPlace.ERROR) ?? []));
	const atSolved = $derived(talk?.offersAt(TutorPlace.SOLVED) ?? []);
	const nextStep = $derived(talk?.offersAt(TutorPlace.EXERCISE)[0]);
	let offering = $state(offersWanted(storage()));
	const offerHelp = $derived(offering && !!nextStep && !talk?.busy && tab === 'task' && (desk?.tries.failed ?? 0) >= patience);
	const atSelection = $derived(talk?.offersAt(TutorPlace.SELECTION) ?? []);

	function ask(offer: { functionId: string }, lines?: { first: number; last: number }) {
		tab = 'tutor';
		const o = talk?.offers.find((x) => x.functionId === offer.functionId);
		if (o) void talk?.ask(o, '', lines);
	}
	const open = (to: string | undefined) => to && void goto(`/${to}`);

	const actions: Record<Action, () => unknown> = {
		run: () => desk?.check(),
		next: () => open(course?.all[at + 1]?.id),
		previous: () => open(course?.all[at - 1]?.id),
		unsolved: () => open(following?.id),
		search: () => (searching = !searching),
		hint: () => {
			if (!desk) return;
			desk.hintOpen = tab === 'tutor' || !desk.hintOpen;
			tab = 'task';
			if (desk.hintOpen && session.me && !hinted.has(desk.id)) {
				hinted.add(desk.id);
				practice.noteHint({ exerciseId: desk.id }).catch((err) => console.warn('noting the hint', err));
			}
		},
		sidebar: () => (sidebar = !sidebar),
		reset: () => (resetting = true),
		tutor: () => hasTutor && (tab = tab === 'task' ? 'tutor' : 'task'),
		help: () => (helping = !helping)
	};

	function key(e: KeyboardEvent) {
		const action = actionOf(e);
		if (!action) return;
		e.preventDefault();
		e.stopPropagation();
		const dialog = searching || helping || resetting || comparing || reporting.open;
		if (!dialog || action === 'search' || action === 'help') actions[action]();
	}

	// A report may say how the last run went.
	$effect(() => {
		reporting.lastResult = desk?.problem || (desk?.result ? verdicts[desk.result.verdict] : '');
		return () => (reporting.lastResult = '');
	});

	async function compare() {
		try {
			const res = await api.getSolution({ exerciseId: id });
			solution = res.source;
			explanation = res.explanation;
			comparing = true;
		} catch (err) {
			error = errorText(err);
		}
	}

	const saving = $derived.by(() => {
		switch (desk?.draft.state) {
			case 'saving':
			case 'unsaved':
				return 'Saving…';
			case 'offline':
				return 'Not saved: no connection. Your code is kept in this browser.';
			case 'refused':
				return desk.draft.reason;
			case 'conflict':
				return 'Not saved';
			default:
				return guest ? 'Kept in this browser' : 'Saved';
		}
	});
	const status = $derived.by(() => {
		if (desk?.run === 'waiting') {
			const s = desk.estimate;
			return `Waiting, place ${desk.position}: ${s > 0 ? `about ${s} second${s === 1 ? '' : 's'}` : 'any moment now'}`;
		}
		if (desk?.busy) return 'Running…';
		return '';
	});
</script>

<svelte:head><title>{here?.name ?? 'Exercise'} · KataLab</title></svelte:head>
<svelte:window onkeydowncapture={key} />

{#snippet problemPart(p: NonNullable<Desk['problemInfo']>)}
	<div class="grid gap-3" data-testid="problem">
		<p class="flex flex-wrap items-center gap-2 text-xs">
			<span class="rounded-full bg-muted px-2.5 py-1 font-medium">{p.difficulty}</span>
			<span class="text-muted-foreground">Trains {p.classic}</span>
		</p>
		<nav class="flex flex-wrap gap-1.5" aria-label="Language">
			{#each p.languages as l (l)}
				<a
					href="/{page.params.course}/{p.id}/{l}"
					aria-current={l === desk?.language ? 'page' : undefined}
					class={cn('rounded-md border px-2.5 py-1 text-sm', l === desk?.language ? 'border-primary font-semibold' : 'text-muted-foreground hover:bg-accent')}
					>{languageNames[l] ?? l}{desk?.solvedIn.includes(l) ? ' ✓' : ''}</a
				>
			{/each}
		</nav>
		{#if desk && desk.solvedIn.length && !desk.solvedIn.includes(desk.language)}
			<p class="text-xs text-muted-foreground">Solved in {desk.solvedIn.map((l) => languageNames[l] ?? l).join(', ')}; here it starts again.</p>
		{/if}
	</div>
{/snippet}

{#snippet examples(p: NonNullable<Desk['problemInfo']>)}
	<div class="grid gap-3" data-testid="examples">
		{#each p.examples as x, i (i)}
			<div class="rounded-lg bg-muted p-3 text-sm">
				<p class="mb-1 text-xs font-medium text-muted-foreground">Example {i + 1}</p>
				<pre class="font-mono text-xs whitespace-pre-wrap">{x.input}</pre>
				<p class="mt-1 font-mono text-xs">→ {x.expected}</p>
				{#if x.explanation}<p class="mt-1 text-xs text-muted-foreground">{x.explanation}</p>{/if}
			</div>
		{/each}
		<div class="text-xs text-muted-foreground"><Markdown text={'**Limits.** ' + p.limits} /></div>
	</div>
{/snippet}

{#snippet task()}
	{#if desk}
		<div class="surface-solid grid grow content-start gap-4 p-4">
			{#if desk.problemInfo}{@render problemPart(desk.problemInfo)}{/if}
			<div class="flex flex-wrap gap-2">
				{#if desk.hint}
					<Button size="sm" variant="outline" onclick={actions.hint} aria-expanded={desk.hintOpen}
						><Lightbulb /> {desk.hintOpen ? 'Hide hint' : 'Hint'}</Button
					>
				{/if}
				{#if solved}
					<Button size="sm" variant="outline" onclick={compare}>Compare with the solution</Button>
				{:else}
					<span class="self-center text-xs text-muted-foreground">The solution appears once you have solved it.</span>
				{/if}
			</div>
			{#if desk.hintOpen && desk.hint}
				<div class="rounded-md bg-muted p-3" data-testid="hint"><Markdown text={desk.hint} /></div>
			{/if}
			{#if desk.reviewFor}
				<p class="rounded-md border border-dashed p-3 text-sm" data-testid="review">
					A review: this is the original code. Nothing here is saved, and your own code and solved state stay as they are.
					<a href="/{desk.id}" class="underline underline-offset-4">Back to your code</a>
				</p>
			{/if}
			{#if desk.description}<p class="text-sm">{desk.description}</p>{/if}
			{#if concepts.length > 0}
				<p class="flex flex-wrap items-center gap-1.5 text-xs" data-testid="concepts">
					<span class="text-muted-foreground">Trains</span>
					{#each concepts as c (c.id)}
						<a href="/concepts/{c.id}" class="rounded-full bg-muted px-2.5 py-1 font-medium hover:bg-accent">{c.name}</a>
					{/each}
				</p>
			{/if}
			{#each explained as e (e.id)}
				<a href={hrefOf(e)} class="flex items-center gap-3 rounded-lg bg-muted px-3 py-2.5 text-sm hover:bg-accent">
					<BookOpen class="size-4 shrink-0" />
					<span><span class="text-muted-foreground">Explained:</span> <span class="font-semibold">{e.question}</span></span>
				</a>
			{/each}
			<Markdown text={desk.intro} />
			{#if desk.problemInfo}{@render examples(desk.problemInfo)}{/if}
			{#if guest}
				<p class="border-t pt-4 text-sm text-muted-foreground" data-testid="guest">
					Your code and progress are kept in this browser only.
					{#if session.site?.registration}
						<a class="underline underline-offset-4" href="/register">Create an account</a> to have them everywhere, and to go first when many
						people are running code.
					{:else}
						<a class="underline underline-offset-4" href="/login">Sign in</a> to have them everywhere.
					{/if}
				</p>
			{/if}
			<Legal />
		</div>
	{/if}
{/snippet}

<div data-belt={learn.belt(id).id}><Silk class="fixed inset-x-0 bottom-0 -z-10 h-2/3 w-full opacity-40" /></div>
<div class="flex h-full flex-col gap-2 px-2 pb-2 lg:flex-row">
	{#if sidebar && course}
		<aside class="surface-solid max-h-64 shrink-0 overflow-hidden lg:max-h-none lg:w-60">
			<!-- Lessons of different courses may have the same id. -->
			{#key course.id}<Sidebar {course} current={id} />{/key}
		</aside>
	{/if}

	<section class="surface-solid flex min-w-0 flex-1 flex-col overflow-hidden">
		<div class="flex flex-wrap items-center gap-1 border-b px-2 py-1">
			<Button variant="ghost" size="icon-sm" onclick={actions.sidebar} title="Sidebar ({keysFor('sidebar')})" aria-label="Sidebar"
				><PanelLeft /></Button
			>
			<h1 class="truncate px-1 text-base font-semibold">{here?.name ?? ''}</h1>
			{#if course && at >= 0}
				<span class="text-xs text-muted-foreground tabular-nums">{here?.lesson}, {at + 1} of {course.all.length}</span>
			{/if}
			<span
				class="ml-auto truncate px-2 text-xs {['offline', 'refused', 'conflict'].includes(desk?.draft.state ?? '')
					? 'text-destructive'
					: 'text-muted-foreground'}"
				role="status"
				data-testid="saving">{desk ? saving : ''}</span
			>
			<Button variant="ghost" size="icon-sm" onclick={actions.search} title="Search ({keysFor('search')})" aria-label="Search"
				><SearchIcon /></Button
			>
			<Button variant="ghost" size="icon-sm" onclick={actions.help} title="Shortcuts ({keysFor('help')})" aria-label="Shortcuts"
				><Keyboard /></Button
			>
			<Button variant="ghost" size="icon-sm" onclick={actions.reset} title="Start over ({keysFor('reset')})" aria-label="Start over"
				><Rotate /></Button
			>
			{#if selected && !talk?.busy}
				{#each atSelection as o (o.functionId)}
					<Button size="sm" variant="outline" onclick={() => ask(o, selected)}><Sparkles /> {o.name}</Button>
				{/each}
			{/if}
			{#if canAssemble && !assembly}
				<Button size="sm" variant="outline" onclick={() => (assembly = true)} title="What the compiler makes of this code"
					><Cpu /> Show the assembly</Button
				>
			{/if}
			{#if desk?.problemInfo}
				<Button size="sm" variant="outline" onclick={actions.run} disabled={!desk} title={keysFor('run')}>
					{#if desk?.busy}<Spinner />{:else}<Play />{/if} Run examples
				</Button>
				<Button size="sm" onclick={() => desk?.check(true)} disabled={!desk}>Submit</Button>
			{:else}
				<Button size="sm" onclick={actions.run} disabled={!desk} title={keysFor('run')}>
					{#if desk?.busy}<Spinner />{:else}<Play />{/if} Run
				</Button>
			{/if}
		</div>
		{#if desk?.draft.state === 'conflict'}
			<Alert.Root class="rounded-none border-x-0 border-t-0">
				<Alert.Title>There are two versions of your code</Alert.Title>
				<Alert.Description>
					<p>
						The other one was saved on another device, in another tab or before you signed in. Which one do you want to keep?
					</p>
					<div class="mt-2 flex gap-2">
						<Button size="sm" onclick={() => desk?.draft.keep('mine')}>The one in this editor</Button>
						<Button size="sm" variant="outline" onclick={() => desk?.draft.keep('theirs')}>The other one</Button>
					</div>
				</Alert.Description>
			</Alert.Root>
		{/if}
		{#if error}
			<Alert.Root variant="destructive" class="rounded-none border-x-0 border-t-0"
				><Alert.Description>{error}</Alert.Description></Alert.Root
			>
		{/if}
		<div class="flex h-[60vh] min-h-0 flex-col md:flex-row lg:h-auto lg:flex-1">
			<div class="min-h-0 min-w-0 flex-1">
				{#if desk}<Editor
						bind:this={editor}
						{desk}
						marks={desk.result?.marks ?? []}
						pointed={talk?.marks}
						onselect={(l) => (selected = l)}
						{linked}
						onpoint={(l) => (pointed = l)}
						stepped={showSteps ? stepped : 0}
					/>{/if}
			</div>
			{#if assembly && canAssemble && desk}
				<div class="min-h-0 min-w-0 flex-1 border-t md:border-t-0 md:border-l">
					{#await assemblyView() then { default: AssemblyView }}
						<AssemblyView
							exercise={desk.id}
							source={desk.draft.source}
							line={pointed}
							onhover={(l) => (linked = l)}
							onclose={() => ((assembly = false), (linked = 0))}
						/>
					{/await}
				</div>
			{/if}
		</div>
	</section>

	<section class="flex min-w-0 flex-col gap-2 lg:w-2/5 lg:overflow-y-auto lg:rounded-2xl" aria-label="Task and result">
		{#if desk}
			<div class="surface-solid p-4" aria-live="polite" data-testid="result">
				{#if status}
					<p class="flex items-center gap-2 text-sm text-muted-foreground"><Spinner /> {status}</p>
				{:else if desk.problem}
					<p class="text-sm text-destructive">{desk.problem}</p>
				{:else if desk.result}
					{@const r = desk.result}
					<div class="flex flex-wrap items-center gap-3">
						<p class="text-lg font-semibold {r.verdict === RunVerdict.SOLVED ? 'text-success' : 'text-destructive'}">
							{verdicts[r.verdict]}{r.limit ? `: the limit is ${r.limit}` : ''}
						</p>
						{#if r.verdict === RunVerdict.SOLVED}
							{#if following}
								<Button size="sm" class="ml-auto" onclick={actions.unsolved}
									>Next: {following.name} <ArrowRight /> <Kbd>{keysFor('unsolved')}</Kbd></Button
								>
							{:else}
								<span class="ml-auto text-sm">You have solved the whole course!</span>
							{/if}
						{/if}
					</div>
					{#if slowWords(r)}<p class="mt-2 text-sm" data-testid="too-slow"><Rich text={slowWords(r)} /></p>{/if}
					{#if r.trace}
						{@const t = r.trace}
						<div class="mt-3 border-t pt-3">
							<Button size="sm" variant="outline" onclick={() => (showSteps = !showSteps)} aria-expanded={showSteps}
								>{showSteps ? 'Hide the steps' : 'Show the steps'}</Button
							>
							{#if showSteps}
								<div class="mt-3">
									{#await stepperView() then { default: Stepper }}
										<Stepper states={t.states} end={t.end} onstep={(l) => (stepped = l)} />
									{/await}
								</div>
							{/if}
						</div>
					{/if}
					{#if r.total > 0}
						<p class="mt-2 text-sm" data-testid="cases-summary">
							{r.passed} of {r.total}
							{r.submitted ? 'cases' : 'examples'} passed{r.verdict === RunVerdict.SOLVED && !r.submitted ? '. Submit to run every case.' : '.'}
							{#if r.verdict !== RunVerdict.SOLVED && !r.cases.find((c) => c.index === r.failed)?.shown}
								The first one that failed is case {r.failed + 1}, which stays hidden.
							{/if}
						</p>
						<ul class="mt-2 grid gap-2" data-testid="cases">
							{#each r.cases.filter((c) => c.shown) as c (c.index)}
								<li class="rounded-md bg-muted p-2 text-xs">
									<p class="font-medium {c.passed ? 'text-success' : 'text-destructive'}">
										{c.example ? 'Example' : 'Case'}
										{c.index + 1}: {c.passed ? 'passed' : 'failed'}
									</p>
									<pre class="mt-1 font-mono whitespace-pre-wrap">{c.input}</pre>
									<p class="mt-1 font-mono">expected {c.expected}{c.passed ? '' : `, got ${c.actual || 'nothing'}`}</p>
								</li>
							{/each}
						</ul>
					{/if}
					{#if desk.earned}
						<p class="mt-2 text-sm" data-testid="belt">{desk.earned.name}! That is your new colour in {course?.name}.</p>
					{/if}
				{:else}
					{#if desk.problemInfo}
						<p class="text-sm text-muted-foreground">Write the function, run the examples with <Kbd>{keysFor('run')}</Kbd>, then submit.</p>
					{:else}
						<p class="text-sm text-muted-foreground">Fix the code and run it with <Kbd>{keysFor('run')}</Kbd>.</p>
					{/if}
				{/if}
				{#if hasTutor && desk.result && !status && desk.result.verdict !== RunVerdict.SOLVED}
					<div class="mt-3 flex flex-wrap gap-2">
						{#each atError as o (o.functionId)}
							<Button size="sm" variant="outline" disabled={talk?.busy} onclick={() => ask(o)}><Sparkles /> {o.name}</Button>
						{/each}
					</div>
				{/if}
				{#if hasTutor && desk.result && !status && desk.result.verdict === RunVerdict.SOLVED && atSolved.length}
					<div class="mt-3 flex flex-wrap gap-2">
						{#each atSolved as o (o.functionId)}
							<Button size="sm" variant="outline" disabled={talk?.busy} onclick={() => ask(o)}><Sparkles /> {o.name}</Button>
						{/each}
					</div>
				{/if}
				{#if offerHelp && desk.result && !status}
					<p class="mt-3 flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-muted-foreground" data-testid="offer">
						<span>{works(desk.tries, desk.result.verdict)} Stuck? The tutor can show you the next small step.</span>
						<button type="button" class="cursor-pointer font-medium text-foreground underline underline-offset-4" onclick={() => ask(nextStep!)}
							>Show me</button
						>
						<button
							type="button"
							class="cursor-pointer underline underline-offset-4"
							onclick={() => {
								offering = false;
								refuseOffers(storage());
							}}>Don't offer this again</button
						>
					</p>
				{/if}
				{#if desk.result && !status}
					{#each desk.result.steps.filter((s) => s.output.trim()) as s (s.kind)}
						<h2 class="mt-4 mb-1 text-xs font-medium text-muted-foreground">{stepNames[s.kind]}</h2>
						<Output output={s.output} onplace={(line, column) => editor?.reveal(line, column)} />
						{#if s.truncated}<p class="mt-1 text-xs text-muted-foreground">There was more output; it was cut off here.</p>{/if}
					{/each}
				{/if}
			</div>
			{#if hasTutor && talk}
				<Tabs.Root bind:value={tab} class="flex grow flex-col gap-2">
					<div class="surface-solid shrink-0 p-1.5">
						<Tabs.List class="w-full">
							<Tabs.Trigger value="task">Task</Tabs.Trigger>
							<Tabs.Trigger value="tutor"><Sparkles /> Tutor</Tabs.Trigger>
						</Tabs.List>
					</div>
					<Tabs.Content value="task" class="flex grow flex-col">{@render task()}</Tabs.Content>
					<Tabs.Content value="tutor" class="surface-solid flex grow flex-col overflow-visible! p-4">
						{#key talk}<Tutor {talk} onlines={(first) => editor?.reveal(first, 1)} />{/key}
					</Tabs.Content>
				</Tabs.Root>
			{:else}
				{@render task()}
			{/if}
		{/if}
	</section>
</div>

<Search bind:open={searching} />

<Dialog.Root bind:open={helping}>
	<Dialog.Content>
		<Dialog.Header>
			<Dialog.Title>Shortcuts</Dialog.Title>
			<Dialog.Description>To leave the editor with Tab, press Ctrl+M first.</Dialog.Description>
		</Dialog.Header>
		<dl class="grid grid-cols-[auto_1fr] gap-x-6 gap-y-2 text-sm">
			{#each shortcuts as s (s.action)}
				<dt><Kbd>{keysFor(s.action)}</Kbd></dt>
				<dd>{s.does}</dd>
			{/each}
		</dl>
	</Dialog.Content>
</Dialog.Root>

<AlertDialog.Root bind:open={resetting}>
	<AlertDialog.Content>
		<AlertDialog.Header>
			<AlertDialog.Title>Start over?</AlertDialog.Title>
			<AlertDialog.Description
				>Your code of this exercise is replaced by the original.{solved ? ' It stays solved.' : ''}</AlertDialog.Description
			>
		</AlertDialog.Header>
		<AlertDialog.Footer>
			<AlertDialog.Cancel>Keep my code</AlertDialog.Cancel>
			<AlertDialog.Action
				onclick={() => {
					desk?.draft.write(desk.original);
					resetting = false;
				}}>Start over</AlertDialog.Action
			>
		</AlertDialog.Footer>
	</AlertDialog.Content>
</AlertDialog.Root>

<Dialog.Root bind:open={comparing}>
	<Dialog.Content class="flex h-[85vh] flex-col sm:max-w-6xl">
		<Dialog.Header>
			<Dialog.Title>Your code and the solution</Dialog.Title>
			<Dialog.Description>Yours is on the left. There is often more than one good way.</Dialog.Description>
		</Dialog.Header>
		{#if explanation}<div class="max-h-40 overflow-y-auto text-sm" data-testid="explanation"><Markdown text={explanation} /></div>{/if}
		<div class="min-h-0 flex-1 overflow-hidden rounded-lg border">
			{#if desk && comparing}<Compare mine={desk.draft.source} theirs={solution} language={desk.language} />{/if}
		</div>
	</Dialog.Content>
</Dialog.Root>
