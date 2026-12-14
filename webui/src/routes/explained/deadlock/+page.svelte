<script lang="ts">
	import Rotate from '@lucide/svelte/icons/rotate-ccw';
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import {
		blocked,
		deadline,
		end,
		full,
		loads,
		mission,
		missionSays,
		orders,
		people,
		play,
		protocols,
		spans,
		stuck,
		tasks,
		things,
		wanted,
		type Doing
	} from '#lib/explain/deadlock.js';
	import { example } from '#lib/explain/examples.js';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { choose, chosen } from '#lib/explain/state.js';

	const views = [
		{ id: 'locks', name: 'Two locks' },
		{ id: 'mars', name: 'Mars, 1997' }
	] as const;
	const view = $derived(chosen(views, 'view'));

	const order = $derived(chosen(orders, 'order'));
	const table = $derived(play(order, (page.url.searchParams.get('moves') ?? '').slice(0, 12)));
	const moves = $derived(table.history.map((h) => h.person).join(''));
	const set = (to: string) => choose({ moves: to });
	const belts = { a: 'blue', b: 'orange' };
	const nameOf = (id: string | undefined) => people.find((p) => p.id === id)?.name;

	const protocol = $derived(chosen(protocols, 'protocol'));
	const load = $derived(chosen(loads, 'radio'));
	const course = $derived(mission(protocol.id === 'on', Number(load.id)));
	const looks: Record<Doing, string> = {
		runs: 'bg-(--silk-mid)',
		holds: 'bg-(--silk-core) text-(--silk-dot)',
		waits: 'border-2 border-dashed border-destructive text-destructive',
		ready: 'border-2 border-dashed border-input',
		off: ''
	};
	const words: Record<Doing, string> = { runs: '', holds: 'lock', waits: 'waits', ready: '', off: '' };
	const taskBelts = { bus: 'blue', radio: 'orange', weather: 'green' };
	const left = (t: number) => `${(t / end) * 100}%`;
</script>

<Explainer id="deadlock">
	<Choice label="Look at" options={views} value={view.id} onchoose={(id) => choose({ view: id })} />

	{#if view.id === 'locks'}
		<section class="surface-solid mt-4 p-4 sm:p-5">
			<div class="flex flex-wrap items-end justify-between gap-3">
				<Choice label="They take spoon and knife" options={orders} value={order.id} onchoose={(id) => choose({ order: id, moves: '' })} />
				<div class="flex gap-2">
					<Button variant="outline" size="sm" onclick={() => set('abab')}>Both at once</Button>
					<Button variant="outline" size="sm" onclick={() => set('')}><Rotate /> Again</Button>
				</div>
			</div>

			<div class="mt-5 grid grid-cols-2 gap-3 sm:grid-cols-[minmax(0,1fr)_minmax(0,16rem)_minmax(0,1fr)] sm:gap-5">
				{#each people as p, i (p.id)}
					{@const next = wanted(order, table, p.id)}
					{@const waits = blocked(order, table, p.id)}
					<div class="flex flex-col rounded-xl bg-muted p-3 sm:p-4 {i ? 'order-2 sm:order-3' : 'order-1'}" data-belt={belts[p.id]}>
						<h2 class="flex items-center gap-2 font-semibold"><span class="size-3 rounded-full bg-(--silk-core)"></span> {p.name}</h2>
						<p class="mt-1 min-h-10 text-sm">
							{#if waits}Waits for the {next}. {nameOf(table.holder[next!])} has it.{:else if table.done[p.id] === 3}Has eaten.{:else}Needs the
								{order.wants[p.id][0]}, then the {order.wants[p.id][1]}.{/if}
						</p>
						<Button
							class="mt-auto h-auto min-h-11 w-full whitespace-normal"
							disabled={waits || table.done[p.id] === 3}
							onclick={() => set(moves + p.id)}
						>
							{table.done[p.id] === 3 ? 'Done' : next ? `Take the ${next}` : 'Eat and put back'}
						</Button>
					</div>
				{/each}
				<div class="order-3 col-span-2 grid grid-cols-2 gap-3 sm:order-2 sm:col-span-1 sm:grid-cols-1">
					{#each things as thing (thing)}
						{@const by = table.holder[thing]}
						<div
							data-belt={by ? belts[by] : undefined}
							data-testid={thing}
							class="grid min-h-16 place-content-center rounded-xl text-center {by
								? 'bg-(--silk-core) text-(--silk-dot)'
								: 'border-2 border-dashed border-input'}"
						>
							<p class="font-semibold">{thing}</p>
							<p class="text-sm">{by ? `${nameOf(by)} has it` : 'on the table'}</p>
						</div>
					{/each}
				</div>
			</div>

			<ol class="mt-4 flex min-h-9 flex-wrap gap-1.5" aria-label="What has happened">
				{#each table.history as h, i (i)}
					<li data-belt={belts[h.person]} class="rounded-lg bg-(--silk-core) px-3 py-1.5 text-sm font-semibold text-(--silk-dot)">
						{nameOf(h.person)}
						{h.text}
					</li>
				{/each}
			</ol>
			<p
				class="mt-3 min-h-8 border-t pt-4 text-lg font-semibold {stuck(order, table) ? 'text-destructive' : full(table) ? 'text-success' : ''}"
				aria-live="polite"
				data-testid="result"
			>
				{#if stuck(order, table)}
					Deadlock. Each has what the other one needs, and neither will ever go on.
				{:else if full(table)}
					Both have eaten.{order.id === 'own' ? ' Lucky. Try it so that each takes one thing first.' : ' In this order it always works.'}
				{:else}
					{order.id === 'own' ? 'You decide who goes next. Can you get them stuck?' : 'Now try again to get them stuck.'}
				{/if}
			</p>
		</section>

		<div class="mt-4 grid grid-cols-[minmax(0,1fr)] gap-4 lg:grid-cols-[repeat(2,minmax(0,1fr))]">
			<section class="surface p-4 sm:p-5">
				<h2 class="mb-2 text-lg font-semibold">What happens here</h2>
				<p class="text-lg leading-relaxed">{order.text}</p>
				<h3 class="mt-5 text-sm font-semibold text-muted-foreground">ThreadSanitizer says</h3>
				{#if order.says}
					<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
					<pre class="mt-1 overflow-x-auto rounded-lg bg-muted p-3 font-mono text-[13px] leading-5" tabindex="0" aria-label="Output">{order.says}</pre>
					<p class="mt-3">
						Look at main: there the threads run one after the other, so nothing can get stuck. The tool still notices that the orders do not fit
						together. So it finds the mistake before it happens.
					</p>
				{:else}
					<p class="mt-1 rounded-lg bg-muted p-3">Nothing. It is content.</p>
				{/if}
			</section>
			<section class="surface-solid p-4 sm:p-5"><Code source={example(order.file)} /></section>
		</div>
	{:else}
		<section class="surface-solid mt-4 p-4 sm:p-5">
			<div class="flex flex-wrap gap-x-8 gap-y-3">
				<Choice label="The system" options={protocols} value={protocol.id} onchoose={(id) => choose({ protocol: id })} />
				<Choice label="Radio has to do" options={loads} value={load.id} onchoose={(id) => choose({ radio: id })} />
			</div>

			<div class="mt-5 grid grid-cols-[5rem_minmax(0,1fr)] gap-x-3 sm:grid-cols-[8rem_minmax(0,1fr)]">
				<div class="grid gap-2">
					{#each tasks as t (t.id)}
						<div class="grid h-14 content-center">
							<p class="leading-tight font-semibold">{t.name}</p>
							<p class="text-sm leading-tight text-muted-foreground">{t.priority}</p>
						</div>
					{/each}
				</div>
				<div class="relative">
					<div class="grid gap-2" aria-hidden="true">
						{#each tasks as t (t.id)}
							<div class="relative h-14 rounded-lg bg-muted" data-belt={taskBelts[t.id]}>
								{#each spans(course.lanes[t.id]) as s (s.from)}
									<span
										class="absolute inset-y-1.5 grid place-items-center overflow-hidden rounded-md text-xs font-semibold sm:text-sm {looks[s.doing]}"
										style:left={left(s.from)}
										style:width={left(s.length)}>{s.length > 2 ? words[s.doing] : ''}</span
									>
								{/each}
							</div>
						{/each}
					</div>
					<div class="absolute inset-y-0 border-l-[3px] border-dashed border-foreground" style:left={left(deadline)}></div>
				</div>
				<p class="col-start-2 mt-1 text-right text-sm" style:width={left(deadline)}>time is up</p>
			</div>
			<ul class="sr-only">
				{#each tasks as t (t.id)}
					<li>
						{t.name}: {spans(course.lanes[t.id])
							.map((s) => `${{ runs: 'runs', holds: 'runs with the lock', waits: 'waits for the lock', ready: 'could run', off: '' }[s.doing]} from ${s.from} to ${s.from + s.length}`)
							.join(', ')}
					</li>
				{/each}
			</ul>

			<p
				class="mt-4 border-t pt-4 text-lg font-semibold {course.inTime ? 'text-success' : 'text-destructive'}"
				aria-live="polite"
				data-testid="mission"
			>
				{course.inTime ? 'Bus is done in time.' : 'Bus is too late. The watchdog starts the computer anew.'}
			</p>
			<p class="mt-1 text-lg leading-relaxed">{missionSays(protocol.id === 'on', course)}</p>
			<p class="mt-3 text-sm text-muted-foreground">
				Filled: it runs, and where it says lock it also holds the lock. Red and dashed: it waits for the lock. Grey and dashed: it could run, but
				somebody more important does.
			</p>
		</section>

		<section class="surface mt-4 p-4 sm:p-5">
			<h2 class="mb-2 text-lg font-semibold">What happened on Mars</h2>
			<div class="grid gap-x-10 gap-y-3 md:grid-cols-2">
				<p>
					In July 1997 Pathfinder landed on Mars and soon began to start its computer anew, again and again, each time putting off the rest of the day's
					work. The task for the bus of the spacecraft was waiting for the one that collected weather data, and others of middle priority came in
					between. On Earth the team made the same happen on a copy and found the cause in the recorded trace.
				</p>
				<p>
					The lock was one inside the system VxWorks, behind a call to select. It could have passed on the priority, but that was switched off there to
					save time. The team sent a change of a single setting to Mars, and the resets stopped. The names and times in the picture are simplified.
				</p>
			</div>
			<p class="mt-3 text-sm text-muted-foreground">
				Source: Glenn Reeves, who led the team for the flight software, in his
				<a
					class="underline underline-offset-4"
					href="https://www.cs.cornell.edu/courses/cs614/1999sp/papers/pathfinder2.html"
					target="_blank"
					rel="noreferrer">account of December 1997</a
				>.
			</p>
		</section>
	{/if}

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">When can a deadlock happen?</h2>
		<p class="max-w-3xl">Only if all four of these are true at once. So it is enough to prevent one.</p>
		<dl class="mt-3 grid max-w-5xl gap-x-10 gap-y-3 md:grid-cols-2">
			{#each [['Only one can have it', 'Share nothing, or only for reading.'], ['Who has one waits for another', 'Take everything at once, or nothing.'], ['Nobody can take it away', 'Try with a time limit, give back what you have, and begin again.'], ['The waiting goes round in a circle', 'Always take locks in the same order. That is what people do in practice.']] as const as [what, how] (what)}
				<div class="border-t pt-2">
					<dt class="font-semibold">{what}</dt>
					<dd>{how}</dd>
				</div>
			{/each}
		</dl>
		<h2 class="mt-8 mb-2 text-xl font-semibold">Does Rust help?</h2>
		<p class="max-w-3xl">
			Not here. Rust prevents <a class="underline underline-offset-4" href="/explained/threads">data races</a>, but a deadlock is a correct program
			that waits. Its locks at least give themselves back at the end of the block, so nobody forgets to unlock.
		</p>
	{/snippet}
</Explainer>
