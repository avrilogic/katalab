<script lang="ts">
	import { untrack } from 'svelte';
	import ArrowDown from '@lucide/svelte/icons/arrow-down';
	import ArrowUp from '@lucide/svelte/icons/arrow-up';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import type { DesignCheck } from '#lib/gen/katalab/v1/course_pb.js';
	import Markdown from '#lib/learn/Markdown.svelte';
	import { noFill } from '#lib/no-fill.js';
	import { mixed, moved, noAnswer, readNumber, right, shown, type Answer } from './checks.js';

	// The quick checks of a lesson (spec 010, story 2). Each is answered here
	// at once; `ondone` gets the answers once all are right.
	let { checks, ondone }: { checks: DesignCheck[]; ondone: (answers: Map<string, Answer>) => void } = $props();

	interface State {
		answer: Answer;
		/** What was typed into an estimate. */
		text: string;
		/** The answer that was checked last, and whether it was right. */
		checked?: Answer;
		right: boolean;
	}
	// A lesson's checks do not change while it is open.
	const states = $state<Record<string, State>>(
		Object.fromEntries(untrack(() => checks).map((c) => [c.id, { answer: { ...noAnswer, order: mixed(c.id, c.items.length) }, text: '', right: false }]))
	);
	const done = $derived(checks.every((c) => states[c.id]?.right));
	let told = false;
	$effect(() => {
		if (done && !told) {
			told = true;
			ondone(new Map(checks.map((c) => [c.id, states[c.id]!.answer])));
		}
	});

	function check(c: DesignCheck) {
		const s = states[c.id]!;
		if (c.kind === 'estimate') s.answer = { ...s.answer, number: readNumber(s.text) };
		s.checked = { ...s.answer, order: [...s.answer.order] };
		s.right = right(c, s.answer);
	}
	const name = $props.id();
</script>

<ol class="grid gap-4" data-testid="checks">
	{#each checks as c, i (c.id)}
		{@const s = states[c.id]!}
		<li class="surface-solid grid gap-3 p-4 sm:p-5" data-testid="check" data-kind={c.kind} data-right={s.right}>
			<div class="flex gap-2">
				<span class="font-semibold text-muted-foreground tabular-nums">{i + 1}.</span>
				<div class="min-w-0 font-medium"><Markdown text={c.question} /></div>
			</div>
			{#if c.kind === 'choice'}
				<fieldset class="grid gap-1.5" disabled={s.right}>
					<legend class="sr-only">Options</legend>
					{#each c.options as o, j (j)}
						<label
							class="flex min-h-10 cursor-pointer items-center gap-3 rounded-lg border bg-card px-3 py-2 text-sm hover:border-ring has-checked:border-primary has-focus-visible:ring-3 has-focus-visible:ring-ring/60"
						>
							<input
								type="radio"
								name="{name}-{c.id}"
								checked={s.answer.choice === j}
								onchange={() => (s.answer = { ...s.answer, choice: j })}
								class="accent-primary"
								{...noFill({ type: 'radio' })}
							/>
							{o.text}
						</label>
					{/each}
				</fieldset>
			{:else if c.kind === 'order'}
				<ol class="grid gap-1.5" aria-label="Items in your order">
					{#each s.answer.order as item, at (item)}
						<li class="flex items-center gap-2 rounded-lg border bg-card px-3 py-1.5 text-sm" data-testid="item">
							<span class="w-5 text-muted-foreground tabular-nums">{at + 1}</span>
							<span class="grow">{c.items[item]}</span>
							<Button
								variant="ghost"
								size="icon-sm"
								disabled={s.right || at === 0}
								aria-label="Move up: {c.items[item]}"
								onclick={() => (s.answer = { ...s.answer, order: moved(s.answer.order, at, -1) })}><ArrowUp /></Button
							>
							<Button
								variant="ghost"
								size="icon-sm"
								disabled={s.right || at === s.answer.order.length - 1}
								aria-label="Move down: {c.items[item]}"
								onclick={() => (s.answer = { ...s.answer, order: moved(s.answer.order, at, 1) })}><ArrowDown /></Button
							>
						</li>
					{/each}
				</ol>
			{:else}
				<label class="grid max-w-sm gap-1.5 text-sm">
					<span class="text-muted-foreground">Your estimate, in {c.unit}</span>
					<Input
						bind:value={s.text}
						disabled={s.right}
						inputmode="decimal"
						placeholder="for example 2,000 or 3 million"
						onkeydown={(e) => e.key === 'Enter' && check(c)}
						{...noFill()}
					/>
				</label>
			{/if}
			{#if !s.right}
				<div>
					<Button
						size="sm"
						onclick={() => check(c)}
						disabled={(c.kind === 'choice' && s.answer.choice < 0) || (c.kind === 'estimate' && !s.text.trim())}>Check</Button
					>
				</div>
			{/if}
			<div aria-live="polite">
				{#if s.checked}
					<div class="grid gap-2 rounded-lg p-3 text-sm {s.right ? 'bg-success/10' : 'bg-destructive/10'}" data-testid="feedback">
						<p class="font-semibold {s.right ? 'text-success' : 'text-destructive'}">
							{#if s.right}Right.{:else if c.kind === 'estimate' && !Number.isFinite(s.checked.number)}That is not a number I can read.{:else}Not
								quite.{/if}
							{#if c.kind === 'estimate' && Number.isFinite(s.checked.number)}
								<span class="font-normal text-foreground"
									>You said {shown(s.checked.number)}; within a factor of {c.factor} of {shown(c.value)} counts.</span
								>
							{/if}
						</p>
						{#if c.kind === 'choice'}
							<p>{c.options[s.checked.choice]?.why}</p>
						{:else if c.kind === 'order' && s.right}
							<p>{c.why}</p>
						{:else if c.kind === 'order'}
							<p>Look at the places where your order differs; move them and check again.</p>
						{:else if Number.isFinite(s.checked.number)}
							<Markdown text={c.worked} />
							{#if c.why}<p>{c.why}</p>{/if}
						{/if}
					</div>
				{/if}
			</div>
		</li>
	{/each}
</ol>
