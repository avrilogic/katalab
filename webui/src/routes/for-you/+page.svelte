<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import BookOpen from '@lucide/svelte/icons/book-open';
	import Check from '@lucide/svelte/icons/circle-check';
	import Code from '@lucide/svelte/icons/code';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { errorText, practice } from '#lib/api.js';
	import { TodayKind, TodayState, type Today, type TodayEntry } from '#lib/gen/katalab/v1/practice_pb.js';
	import { explainers } from '#lib/explain/explainers.js';
	import { learn } from '#lib/learn/learn.svelte.js';
	import { answered, goals, hrefOf, languages, localDay, minuteChoices, streakWords, whyWords, type Goal } from '#lib/practice/today.js';
	import Coach from '#lib/practice/Coach.svelte';
	import { session } from '#lib/session.svelte.js';
	import { cn } from '#lib/utils.js';

	let error = $state('');
	let today = $state.raw<Today>();
	/** The three questions, until they are answered or skipped. */
	let asking = $state(false);
	let goal = $state<Goal>();
	let language = $state('both');
	let minutes = $state(20);
	let busy = $state(false);

	async function load() {
		error = '';
		try {
			if (!learn.loaded) await learn.load();
			if (!session.me) return;
			const profile = await practice.getProfile({});
			if (!profile.saved) {
				asking = true;
				return;
			}
			today = (await practice.getToday({ day: localDay() })).today;
		} catch (err) {
			error = errorText(err);
		}
	}
	onMount(load);

	async function answer(skip: boolean) {
		busy = true;
		try {
			const profile = skip ? answered(undefined, 'both', 20) : answered(goal, language, minutes);
			await practice.saveProfile({ profile, version: 0n });
			asking = false;
			await load();
		} catch (err) {
			error = errorText(err);
		} finally {
			busy = false;
		}
	}

	async function change(i: number, state: TodayState) {
		if (!today) return;
		try {
			today = (await practice.changeTodayEntry({ day: today.day, index: i, state, version: today.version })).today;
		} catch (err) {
			error = errorText(err);
			await load();
		}
	}

	async function more() {
		if (!today) return;
		try {
			today = (await practice.addTodayEntry({ day: today.day, version: today.version })).today;
		} catch (err) {
			error = errorText(err);
		}
	}

	/** An explainer counts as done once it is opened from the list. */
	async function openExplainer(i: number, e: TodayEntry) {
		if (e.state === TodayState.OPEN) await change(i, TodayState.DONE);
		await goto(`/explained/${e.target}`);
	}

	const exercises = $derived(new Map(learn.courses.flatMap((c) => c.all.map((e) => [e.id, { name: e.name, course: c.name }]))));
	const questions = new Map(explainers.map((x) => [x.id, x.question]));
	const nameOf = (id: string) => learn.concepts.find((c) => c.id === id)?.name ?? id;

	const shown = $derived(
		(today?.entries ?? []).map((e, i) => ({ e, i })).filter(({ e }) => e.state === TodayState.OPEN || e.state === TodayState.DONE)
	);
	const open = $derived(shown.filter(({ e }) => e.state === TodayState.OPEN));
	const left = $derived(open.reduce((n, { e }) => n + e.minutes, 0));
	const finished = $derived(!!today && open.length === 0 && shown.length > 0);
</script>

<svelte:head><title>For you · KataLab</title></svelte:head>

<h1 class="text-4xl font-semibold">For you</h1>

{#if error}
	<Alert.Root variant="destructive" class="mt-6 max-w-2xl"><Alert.Description>{error}</Alert.Description></Alert.Root>
{/if}

{#if !session.me}
	<p class="mt-2 max-w-2xl text-muted-foreground">A short list for each day, chosen from what you did: the next step, where you can catch up, and one stretch.</p>
	<div class="surface-solid mt-6 grid max-w-2xl gap-2 rounded-xl p-5" data-testid="teaser">
		<h2 class="text-lg font-semibold">Your list for today</h2>
		<p class="text-sm text-muted-foreground">
			With an account, KataLab keeps track of what you master and suggests a few exercises and explainers each day, each with the reason why.
		</p>
		{#if session.site?.registration}
			<div class="flex gap-2 pt-1">
				<Button href="/register" size="sm">Create an account</Button>
				<Button href="/login?next=/for-you" size="sm" variant="outline">Sign in</Button>
			</div>
		{/if}
	</div>
{:else if asking}
	<p class="mt-2 max-w-2xl text-muted-foreground">Three short questions, so that the first list fits. You can change everything later on your account page.</p>
	<form
		class="surface-solid mt-6 grid max-w-2xl gap-6 rounded-xl p-5"
		data-testid="questions"
		onsubmit={(e) => {
			e.preventDefault();
			void answer(false);
		}}
	>
		<fieldset class="grid gap-2">
			<legend class="mb-2 font-semibold">What do you want?</legend>
			{#each goals as g (g.id)}
				<Button type="button" variant={goal === g.id ? 'default' : 'outline'} class="justify-start" aria-pressed={goal === g.id} onclick={() => (goal = g.id)}
					>{g.label}</Button
				>
			{/each}
		</fieldset>
		<fieldset class="grid gap-2">
			<legend class="mb-2 font-semibold">Which language?</legend>
			<div class="flex gap-2">
				{#each languages as l (l.id)}
					<Button type="button" size="sm" variant={language === l.id ? 'default' : 'outline'} aria-pressed={language === l.id} onclick={() => (language = l.id)}
						>{l.name}</Button
					>
				{/each}
			</div>
		</fieldset>
		<fieldset class="grid gap-2">
			<legend class="mb-2 font-semibold">How much time a day?</legend>
			<div class="flex gap-2">
				{#each minuteChoices as m (m)}
					<Button type="button" size="sm" variant={minutes === m ? 'default' : 'outline'} aria-pressed={minutes === m} onclick={() => (minutes = m)}
						>{m} minutes</Button
					>
				{/each}
			</div>
		</fieldset>
		<div class="flex gap-2">
			<Button type="submit" disabled={busy}>Show my list</Button>
			<Button type="button" variant="ghost" disabled={busy} onclick={() => answer(true)}>Skip</Button>
		</div>
	</form>
{:else if today}
	<p class="mt-2 max-w-2xl text-muted-foreground" data-testid="summary">
		{#if finished}
			Done for today. Well done.
		{:else}
			About {left} minutes left for today; you chose {today.minutes} a day.
			<a href="/account#what-matters" class="underline underline-offset-4">What matters to you</a>
		{/if}
	</p>
	{#if today.streak > 0}
		<p class="mt-1 text-sm text-muted-foreground" data-testid="streak">{streakWords(today.streak, today.doneToday)}</p>
	{/if}
	{#if today.note}
		<p class="mt-4 max-w-2xl rounded-lg bg-muted px-4 py-3 text-sm" data-testid="note">{today.note}</p>
	{/if}

	<ol class="mt-6 grid max-w-2xl gap-3" data-testid="today">
		{#each shown as { e, i } (e.target)}
			{@const done = e.state === TodayState.DONE}
			{@const exercise = exercises.get(e.target)}
			<li class={cn('surface-solid grid gap-2 rounded-xl p-4 transition-opacity', done && 'opacity-60')} data-testid="entry">
				<div class="flex items-start gap-3">
					{#if done}
						<Check class="mt-0.5 size-5 shrink-0 text-success" aria-label="done" />
					{:else if e.kind === TodayKind.EXPLAINER}
						<BookOpen class="mt-0.5 size-5 shrink-0" aria-hidden="true" />
					{:else}
						<Code class="mt-0.5 size-5 shrink-0" aria-hidden="true" />
					{/if}
					<div class="grid min-w-0 grow gap-1">
						<div class="flex flex-wrap items-baseline justify-between gap-x-3">
							{#if e.kind === TodayKind.EXPLAINER}
								<button type="button" class="text-left font-semibold underline-offset-4 hover:underline" onclick={() => openExplainer(i, e)}
									>{questions.get(e.target) ?? e.target}</button
								>
							{:else}
								<a href={hrefOf(e.target, e.reviewFor)} class="font-semibold underline-offset-4 hover:underline"
									><span class="font-mono">{exercise?.name ?? e.target}</span>
									<span class="font-normal text-muted-foreground">in {exercise?.course}</span></a
								>
							{/if}
							<span class="text-xs text-muted-foreground">{whyWords[e.why]}, {e.minutes} min</span>
						</div>
						<p class="text-sm" data-testid="reason">{e.reason}</p>
						<p class="flex flex-wrap gap-1.5 text-xs">
							{#each e.concepts as c (c)}
								<a href="/concepts/{c}" class="rounded-full bg-muted px-2 py-0.5 hover:bg-accent">{nameOf(c)}</a>
							{/each}
						</p>
					</div>
				</div>
				{#if !done}
					<div class="flex gap-2 pl-8">
						<Button size="sm" variant="ghost" onclick={() => change(i, TodayState.NOT_NOW)}>Not now</Button>
						{#if e.kind === TodayKind.EXERCISE}
							<Button size="sm" variant="ghost" onclick={() => change(i, TodayState.TOO_EASY)}>Too easy</Button>
						{/if}
					</div>
				{/if}
			</li>
		{/each}
	</ol>

	{#if shown.length === 0}
		<p class="mt-6 max-w-2xl text-sm text-muted-foreground">Nothing on the list. Everything that fits what matters to you is done or put aside for today.</p>
	{/if}
	{#if finished || shown.length === 0}
		<div class="mt-6"><Button variant="outline" onclick={more}>One more</Button></div>
	{/if}
	<Coach />
{/if}
