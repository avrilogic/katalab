<script lang="ts">
	import ArrowLeft from '@lucide/svelte/icons/arrow-left';
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import Check from '@lucide/svelte/icons/circle-check';
	import Cross from '@lucide/svelte/icons/circle-x';
	import { Button } from '#lib/components/ui/button/index.js';
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import { example } from '#lib/explain/examples.js';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { drawn, languages, lineOf, origins } from '#lib/explain/ownership.js';
	import { choose, chosen, chosenNumber } from '#lib/explain/state.svelte.js';

	const language = $derived(chosen(languages, 'language'));
	const program = $derived(chosen(language.programs, 'program'));
	const at = $derived(chosenNumber('step', program.steps.length - 1, 0));
	const step = $derived(program.steps[at]!);
	const source = $derived(example(program.file));
	const last = $derived(at === program.steps.length - 1);
	const go = (to: number) => choose({ step: String(to) });

	const dangling = $derived(step.stack.some((f) => f.variables.some((v) => v.to === 'gone')));
	/** The middle of the place below the stack where something was. */
	const below = $derived(step.stack.reduce((sum, f) => sum + drawn.head + f.variables.length * drawn.row + drawn.gap, 0) + 28);
	const goal = 46; // px to the middle of the block on the heap
	const states = { live: 'in use', freed: 'given back', lost: 'nobody knows its address' };
</script>

<Explainer id="ownership">
	<div class="flex flex-wrap gap-x-8 gap-y-3">
		<Choice
			label="Language"
			options={languages}
			value={language.id}
			onchoose={(id) => choose({ language: id, program: 'ok', step: '0' })}
		/>
		<Choice label="Program" options={language.programs} value={program.id} onchoose={(id) => choose({ program: id, step: '0' })} />
	</div>

	<div class="mt-4 grid grid-cols-[minmax(0,1fr)] gap-4 lg:grid-cols-[repeat(2,minmax(0,1fr))]">
		<section class="surface-solid p-4 sm:p-5" aria-label="The program">
			<Code {source} current={lineOf(source, step)} />
		</section>

		<section class="surface-solid flex flex-col p-4 sm:p-5" aria-label="The memory">
			<div class="grid min-h-64 grid-cols-[minmax(0,1fr)_3rem_minmax(0,1fr)] sm:grid-cols-[minmax(0,1fr)_5rem_minmax(0,1fr)]">
				<div>
					<h2 class="mb-2 font-semibold">Stack</h2>
					<div class="grid" style:gap="{drawn.gap}px">
						{#each step.stack as frame (frame.name)}
							<div class="overflow-hidden rounded-xl bg-muted">
								<p class="px-3 pt-1.5 font-mono text-sm text-muted-foreground" style:height="{drawn.head}px">{frame.name}</p>
								{#each frame.variables as v (v.name)}
									<p
										class="flex items-center justify-between gap-2 border-t border-background px-3 text-sm"
										style:height="{drawn.row}px"
									>
										<span class="font-mono font-semibold {v.moved ? 'line-through' : ''}">{v.name}</span>
										<span class="truncate {v.value === '3' || /\d \d/.test(v.value ?? '') ? 'font-mono' : 'text-muted-foreground'}"
											>{v.to ? 'address' : v.value}</span
										>
									</p>
								{/each}
							</div>
						{:else}
							<p class="rounded-xl border-2 border-dashed border-input p-3 text-sm text-muted-foreground">empty again</p>
						{/each}
						{#if dangling}
							<p class="grid h-14 items-center rounded-xl border-2 border-dashed border-destructive px-3 text-sm leading-tight text-destructive">
								here list was
							</p>
						{/if}
					</div>
				</div>

				<!-- From every address a ribbon to what it leads to. -->
				<svg class="mt-8 h-64 w-full overflow-visible" viewBox="0 0 100 256" preserveAspectRatio="none" fill="none" aria-hidden="true">
					{#each origins(step.stack) as o (o.name)}
						{@const dead = o.to === 'gone' || step.heap?.state === 'freed'}
						<path
							d={o.to === 'gone' ? `M0 ${o.y}C70 ${o.y} 70 ${below} 0 ${below}` : `M0 ${o.y}C55 ${o.y} 45 ${goal} 100 ${goal}`}
							stroke-width={dead ? 3 : 7}
							stroke-dasharray={dead ? '6 7' : undefined}
							stroke-linecap={dead ? 'butt' : 'round'}
							vector-effect="non-scaling-stroke"
							class={dead ? 'stroke-destructive' : 'stroke-primary'}
						/>
					{/each}
				</svg>

				<div>
					<h2 class="mb-2 font-semibold">Heap</h2>
					{#if step.heap}
						<div
							class="rounded-xl p-2 {step.heap.state === 'live'
								? 'bg-primary text-primary-foreground'
								: step.heap.state === 'lost'
									? 'border-2 border-destructive text-destructive'
									: 'border-2 border-dashed border-input text-muted-foreground'}"
							data-testid="heap"
						>
							<div class="grid grid-cols-3 gap-1">
								{#each step.heap.cells as cell, i (i)}
									<span class="grid h-12 place-items-center rounded-lg border border-current/40 font-mono text-lg font-semibold">{cell}</span>
								{/each}
							</div>
							<p class="mt-1.5 px-1 text-sm leading-tight">{states[step.heap.state]}</p>
						</div>
					{:else}
						<p class="rounded-xl border-2 border-dashed border-input p-3 text-sm text-muted-foreground">nothing of ours</p>
					{/if}
				</div>
			</div>

			<div class="mt-auto border-t pt-4">
				<p class="min-h-22 text-lg leading-relaxed" aria-live="polite" data-testid="says">{step.text}</p>
				<div class="mt-3 flex items-center gap-2">
					<Button variant="outline" onclick={() => go(at - 1)} disabled={at === 0}><ArrowLeft /> Back</Button>
					<Button onclick={() => go(at + 1)} disabled={last}>Next <ArrowRight /></Button>
					<span class="ml-2 text-sm text-muted-foreground tabular-nums">Step {at + 1} of {program.steps.length}</span>
				</div>
			</div>
		</section>
	</div>

	<section class="surface mt-4 grid grid-cols-[minmax(0,1fr)] gap-x-8 gap-y-3 p-4 sm:p-5 lg:grid-cols-[minmax(0,1fr)_minmax(0,2fr)]">
		<h2 class="flex items-start gap-2 text-xl leading-snug font-semibold {program.good ? 'text-success' : 'text-destructive'}">
			{#if program.good}<Check class="mt-1 size-5 shrink-0" />{:else}<Cross class="mt-1 size-5 shrink-0" />{/if}
			{program.title}
		</h2>
		<div>
			<h3 class="text-sm font-semibold text-muted-foreground">{program.speaker}</h3>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<pre
				class="mt-1 max-h-72 overflow-auto rounded-lg bg-muted p-3 font-mono text-[13px] leading-5"
				tabindex="0"
				aria-label="Output"
				data-testid="output">{program.says}</pre>
		</div>
	</section>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">Why two places?</h2>
		<div class="grid max-w-5xl gap-x-10 gap-y-3 md:grid-cols-2">
			<p>
				The <strong>stack</strong> follows the calls: a function gets its part when it begins and loses it when it returns. That costs next to
				nothing and nobody can forget it. But it is small, and nothing on it outlives its function.
			</p>
			<p>
				The <strong>heap</strong> is for what lives longer or whose size is known only while the program runs. Somebody has to ask for it and
				somebody has to give it back, exactly once. The whole question is who.
			</p>
		</div>
		<h2 class="mt-8 mb-2 text-xl font-semibold">What do the languages answer?</h2>
		<div class="grid max-w-5xl gap-x-10 gap-y-3 md:grid-cols-2">
			<p>
				In <strong>C</strong> it is an agreement between people, at best in a comment: the caller of squares has to free what it gets. Read the
				warnings, and build your tests with <code class="font-mono text-sm whitespace-nowrap">-fsanitize=address</code>: between them they find
				every mistake on this page.
			</p>
			<p>
				In <strong>Rust</strong> every value has one owner, and the compiler keeps the books. Who only wants to look
				<a class="underline underline-offset-4" href="/explained/lifetimes">borrows</a>. Several owners are possible, too, but you have to say
				so, with <code class="font-mono text-sm">Rc</code> or <code class="font-mono text-sm">Arc</code>.
			</p>
		</div>
	{/snippet}
</Explainer>
