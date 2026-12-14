<script lang="ts">
	import Lock from '@lucide/svelte/icons/lock';
	import Rotate from '@lucide/svelte/icons/rotate-ccw';
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import { example } from '#lib/explain/examples.js';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { choose, chosen } from '#lib/explain/state.js';
	import { finished, lucky, machine, nextOf, play, rustSays, threads, unlucky, versions, waits, type Action } from '#lib/explain/threads.js';

	const version = $derived(chosen(versions, 'version'));
	const order = $derived((page.url.searchParams.get('order') ?? '').slice(0, 20));
	const now = $derived(play(version, order));
	const over = $derived(finished(version, now));
	const set = (to: string) => choose({ order: to });
	/** Only what has really happened goes into the address. */
	const happened = $derived(now.history.map((h) => h.thread).join(''));

	const names: Record<Action, string> = {
		read: 'Read counter',
		add: 'Add 1',
		write: 'Write it back',
		all: 'Add 1 in one go',
		lock: 'Take the lock',
		unlock: 'Give the lock back'
	};
	const belts = { a: 'blue', b: 'orange' };
</script>

<Explainer id="threads">
	<Choice label="The threads use" options={versions} value={version.id} onchoose={(id) => choose({ version: id, order: '' })} />

	<section class="surface-solid mt-4 p-4 sm:p-5">
		<div class="flex flex-wrap items-center justify-between gap-3">
			<h2 class="text-lg font-semibold">You decide who goes next</h2>
			<div class="flex flex-wrap gap-2">
				<Button variant="outline" size="sm" onclick={() => set(lucky(version))}>One after the other</Button>
				<Button variant="outline" size="sm" onclick={() => set(unlucky(version))}>Taking turns</Button>
				<Button variant="outline" size="sm" onclick={() => set('')}><Rotate /> Again</Button>
			</div>
		</div>

		<div class="mt-4 grid grid-cols-2 gap-3 sm:grid-cols-[minmax(0,1fr)_minmax(0,12rem)_minmax(0,1fr)] sm:gap-5">
			{#each threads as t, i (t)}
				{@const next = nextOf(version, now, t)}
				{@const waiting = waits(version, now, t)}
				<div class="flex flex-col rounded-xl bg-muted p-3 sm:p-4 {i ? 'order-2 sm:order-3' : 'order-1'}" data-belt={belts[t]}>
					<h3 class="flex items-center gap-2 font-semibold">
						<span class="size-3 rounded-full bg-(--silk-core)"></span> Thread {t.toUpperCase()}
					</h3>
					<p class="mt-2 text-sm text-muted-foreground">In its register</p>
					<p class="font-mono text-2xl font-semibold" data-testid="register-{t}">{now.register[t] ?? '–'}</p>
					<Button class="mt-3 h-auto min-h-11 w-full whitespace-normal" disabled={!next || waiting} onclick={() => set(happened + t)}>
						{next ? names[next] : 'Done'}
					</Button>
					<p class="mt-1 min-h-5 text-sm">{waiting ? 'Waits: the other one has the lock.' : ''}</p>
				</div>
			{/each}
			<div class="order-3 col-span-2 grid content-center justify-items-center gap-1 sm:order-2 sm:col-span-1">
				<p class="text-sm text-muted-foreground">counter in memory</p>
				<p
					class="grid size-24 place-items-center rounded-full border-4 border-primary font-mono text-4xl font-semibold"
					data-testid="counter"
				>
					{now.counter}
				</p>
				{#if version.id === 'mutex'}
					<p class="flex items-center gap-1.5 text-sm"><Lock class="size-4" /> {now.lock ? `held by ${now.lock.toUpperCase()}` : 'free'}</p>
				{/if}
			</div>
		</div>

		<!-- What has happened, from left to right; each thread has its own lane. -->
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<div class="relative mt-5 overflow-x-auto" tabindex="0" role="region" aria-label="What has happened">
			<ol class="grid min-h-24 grid-rows-2 gap-1.5" style:grid-template-columns="repeat({version.actions.length * 2}, minmax(6rem, 1fr))">
				{#each now.history as h, i (i)}
					<li
						data-belt={belts[h.thread]}
						style:grid-column={i + 1}
						style:grid-row={h.thread === 'a' ? 1 : 2}
						class="grid h-11 place-items-center rounded-lg bg-(--silk-core) px-2 text-center text-sm leading-tight font-semibold text-(--silk-dot)"
					>
						<span><span class="sr-only">Thread {h.thread.toUpperCase()}</span> {h.text}</span>
					</li>
				{/each}
			</ol>
		</div>

		<p
			class="mt-3 min-h-8 border-t pt-4 text-lg font-semibold {over ? (now.counter === 2 ? 'text-success' : 'text-destructive') : ''}"
			aria-live="polite"
			data-testid="result"
		>
			{#if !over}
				{now.history.length ? 'Go on. Can you make it end with 1?' : 'Both threads add one. Can you make it end with 1?'}
			{:else if now.counter === 2}
				The counter is 2, as it should be.{version.id === 'plain' ? ' This time.' : ' Whatever order you try.'}
			{:else}
				Both have counted, but the counter is 1. One of them has written over what the other did.
			{/if}
		</p>
	</section>

	<div class="mt-4 grid grid-cols-[minmax(0,1fr)] gap-4 lg:grid-cols-[repeat(2,minmax(0,1fr))]">
		<section class="surface p-4 sm:p-5">
			<h2 class="mb-2 text-lg font-semibold">What happens here</h2>
			<p class="text-lg leading-relaxed" aria-live="polite">{version.text}</p>
			<h3 class="mt-5 text-sm font-semibold text-muted-foreground">
				Two threads, 100 000 times each, watched by ThreadSanitizer
			</h3>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<pre class="mt-1 overflow-x-auto rounded-lg bg-muted p-3 font-mono text-[13px] leading-5" tabindex="0" aria-label="Output" data-testid="output">{version.says}</pre>
		</section>
		<section class="surface-solid p-4 sm:p-5"><Code source={example(version.file)} /></section>
	</div>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">What do threads share?</h2>
		<div class="grid max-w-5xl gap-x-10 gap-y-3 md:grid-cols-2">
			<p>
				Threads of one program share its memory: global variables, the heap, open files. Each has a stack and registers of its own. Sharing makes
				them fast, because nothing has to be copied. And it makes them dangerous, because everybody can change everything at any time.
			</p>
			<p>
				You do not decide who goes next; the system does, thousands of times a second, and on several cores both go at once. So a race can stay
				hidden for years and show up with the customer. Trying it out proves nothing.
			</p>
		</div>

		<h2 class="mt-8 mb-2 text-xl font-semibold">Is one instruction not enough?</h2>
		<div class="grid max-w-5xl grid-cols-[minmax(0,1fr)] gap-4 md:grid-cols-[repeat(2,minmax(0,1fr))]">
			<section class="surface-solid p-4 sm:p-5">
				<h3 class="font-semibold">64-bit Arm</h3>
				<p class="mt-1 text-sm">You can see the three steps. The atomic version repeats them until nobody has come in between.</p>
				<pre class="mt-3 overflow-x-auto font-mono text-[13px] leading-5">{machine.plain.arm}</pre>
				<pre class="mt-3 overflow-x-auto border-t pt-3 font-mono text-[13px] leading-5">{machine.atomic.arm}</pre>
			</section>
			<section class="surface-solid p-4 sm:p-5">
				<h3 class="font-semibold">64-bit x86</h3>
				<p class="mt-1 text-sm">
					It looks like one step, but inside the processor does the same three. Only with lock in front does the rest of the world have to wait.
				</p>
				<pre class="mt-3 overflow-x-auto font-mono text-[13px] leading-5">{machine.plain.x86}</pre>
				<pre class="mt-3 overflow-x-auto border-t pt-3 font-mono text-[13px] leading-5">{machine.atomic.x86}</pre>
			</section>
		</div>

		<h2 class="mt-8 mb-2 text-xl font-semibold">And in Rust?</h2>
		<p class="max-w-3xl">
			The plain version does not compile. Two threads that may change the same thing would need two exclusive borrows at once. With an
			<code class="font-mono text-sm">AtomicI32</code> or a <code class="font-mono text-sm">Mutex</code> it works, and the number inside a Mutex
			cannot even be reached without the lock.
		</p>
		<div class="mt-3 grid max-w-5xl grid-cols-[minmax(0,1fr)] gap-4 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
			<section class="surface-solid p-4"><Code source={example('threads_plain.rs')} marked={[7]} /></section>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<pre class="max-h-80 overflow-auto rounded-lg border bg-card p-3 font-mono text-[13px] leading-5" tabindex="0" aria-label="Message of rustc">{rustSays}</pre>
		</div>

		<h2 class="mt-8 mb-2 text-xl font-semibold">Which one when?</h2>
		<dl class="grid max-w-5xl gap-x-10 gap-y-3 md:grid-cols-2">
			{#each [['Atomic', 'One number or flag. No waiting, no lock to forget.'], ['Mutex', 'Several things that belong together. Who locks, unlocks, and quickly.'], ['Semaphore', 'Counts free places or signals that something has happened. It has no owner: one thread gives, another takes.'], ['Message', 'A channel or queue instead of shared memory. Often the simplest to think about.']] as const as [what, when] (what)}
				<div class="border-t pt-2">
					<dt class="font-semibold">{what}</dt>
					<dd>{when}</dd>
				</div>
			{/each}
		</dl>
		<p class="mt-4 max-w-3xl">
			volatile is not on this list. It makes the compiler read and write every time, but
			<a class="underline underline-offset-4" href="/explained/optimizer?version=volatile">the three steps stay three</a>.
		</p>
	{/snippet}
</Explainer>
