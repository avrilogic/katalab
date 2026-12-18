<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import { example } from '#lib/explain/examples.js';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { callSays, codeOf, crossing, functions, platforms, textSays } from '#lib/explain/ffi.js';
	import { choose, chosen } from '#lib/explain/state.svelte.js';

	const fn = $derived(chosen(functions, 'function'));
	const platform = $derived(chosen(platforms, 'platform'));
	const call = $derived(fn.calls[platform.id]);
	const code = $derived(codeOf(fn.id, platform.id));
	const row = 52; // px from one argument to the next
</script>

<Explainer id="ffi">
	<div class="flex flex-wrap gap-x-8 gap-y-3">
		<Choice label="The function takes" options={functions} value={fn.id} onchoose={(id) => choose({ function: id })} />
		<Choice label="Platform" options={platforms} value={platform.id} onchoose={(id) => choose({ platform: id })} />
	</div>

	<section class="surface-solid mt-4 p-4 sm:p-5">
		<h2 class="text-lg font-semibold">What travels where</h2>
		<div class="mt-3 grid gap-x-10 gap-y-4 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
			<div class="lg:min-h-64">
				<div class="relative grid grid-cols-[minmax(0,1fr)_4rem_minmax(0,1fr)] sm:grid-cols-[minmax(0,1fr)_8rem_minmax(0,1fr)]">
					<ul>
						{#each call.ways as w (w.what)}
							<li class="grid content-center" style:height="{row}px">
								<span class="rounded-lg bg-muted px-3 py-2 text-sm leading-tight font-semibold">{w.what}</span>
							</li>
						{/each}
					</ul>
					<svg class="w-full" height={call.ways.length * row} viewBox="0 0 100 {call.ways.length * row}" preserveAspectRatio="none" fill="none" aria-hidden="true">
						{#each call.ways as w, i (w.what)}
							{@const y = i * row + row / 2}
							<path
								d="M0 {y}C35 {y - 9} 65 {y + 9} 100 {y}"
								stroke-width="7"
								vector-effect="non-scaling-stroke"
								class="stroke-primary"
							/>
						{/each}
					</svg>
					<ul data-testid="places">
						{#each call.ways as w (w.what)}
							<li class="grid content-center" style:height="{row}px">
								<span class="rounded-lg bg-primary px-3 py-2 text-center font-mono font-semibold text-primary-foreground">{w.where}</span>
							</li>
						{/each}
					</ul>
				</div>
				<p class="mt-3 text-sm">
					The answer comes back in <code class="rounded-md bg-muted px-1.5 py-0.5 font-mono font-semibold">{call.back}</code>.
				</p>
			</div>
			<p class="text-lg leading-relaxed" aria-live="polite" data-testid="says">{call.text}</p>
		</div>
	</section>

	<div class="mt-4 grid grid-cols-[minmax(0,1fr)] gap-4 lg:grid-cols-[repeat(2,minmax(0,1fr))]">
		{#each [['C', 'c', code.c], ['Rust', 'rs', code.rust]] as const as [name, end, text] (name)}
			<section class="surface-solid flex flex-col p-4 sm:p-5">
				<h2 class="mb-3 text-lg font-semibold">In {name}</h2>
				<Code source={example(`ffi_${fn.id}.${end}`)} />
				<h3 class="mt-auto pt-4 text-sm font-semibold text-muted-foreground">becomes</h3>
				<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
				<pre
					class="mt-1 min-h-28 overflow-x-auto font-mono text-[0.9rem] leading-[22px]"
					tabindex="0"
					aria-label="Machine code from {name}"
					data-testid="code-{end}">{text}</pre>
			</section>
		{/each}
	</div>
	<p class="mt-3 text-center font-semibold" data-testid="compare">
		{code.c === code.rust ? 'Instruction for instruction the same.' : 'Not the same instructions, but the same registers. That is all a caller needs.'}
	</p>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">What is the C ABI?</h2>
		<div class="grid max-w-5xl gap-x-10 gap-y-3 md:grid-cols-2">
			<p>
				An ABI is an agreement for machine code: which register holds what, how a struct lies in memory, who cleans up the stack. Every platform
				has one for C. Compiled code from different compilers fits together because all of them keep to it.
			</p>
			<p>
				Rust and Go promise nothing about calls between their own functions, so that they can change them. For the outside they speak C:
				<code class="font-mono text-sm">extern "C"</code> in Rust, cgo in Go, the Foreign Function API in Java. So C is the common language even
				where nobody writes any.
			</p>
		</div>

		<h2 class="mt-8 mb-2 text-xl font-semibold">What does such a call cost?</h2>
		<div class="grid max-w-5xl grid-cols-[minmax(0,1fr)] items-start gap-x-10 gap-y-3 md:grid-cols-[repeat(2,minmax(0,1fr))]">
			<div class="grid gap-3">
				<p>
					From Rust to C: as much as any other call. The numbers go into their registers, then comes the call. Nothing is converted and nothing
					copied. What you lose is that the compiler cannot put the small function into the place of the call.
				</p>
				<p>
					From Go it is more. A goroutine has a small stack that grows, and C knows nothing of that. So Go changes to another stack and tells its
					scheduler before every call (<a
						class="underline underline-offset-4"
						href="https://go.dev/src/runtime/cgocall.go"
						target="_blank"
						rel="noreferrer">cgocall.go</a
					>). Better one call with a thousand values than a thousand calls.
				</p>
			</div>
			<div class="surface-solid p-4">
				<Code source={example('ffi_call.rs')} />
				<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
				<pre class="mt-3 overflow-x-auto border-t pt-3 font-mono text-[0.9rem] leading-[22px]" tabindex="0" aria-label="Machine code of the call">{callSays}</pre>
			</div>
		</div>

		<h2 class="mt-8 mb-3 text-xl font-semibold">What may cross the border?</h2>
		<div class="grid gap-4 md:grid-cols-2">
			{#each [['Goes as it is', crossing.yes], ['Needs an agreement', crossing.no]] as const as [title, list] (title)}
				<section class="surface-solid p-4 sm:p-5">
					<h3 class="text-lg font-semibold">{title}</h3>
					<dl class="mt-1">
						{#each list as [what, how] (what)}
							<div class="border-t py-2.5 first:border-t-0">
								<dt class="font-semibold">{what}</dt>
								<dd class="text-sm">{how}</dd>
							</div>
						{/each}
					</dl>
				</section>
			{/each}
		</div>
		<p class="mt-4 max-w-3xl">Rust warns if something is in the declaration that C does not know:</p>
		<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
		<pre class="mt-2 max-w-3xl overflow-x-auto rounded-lg border bg-card p-3 font-mono text-[13px] leading-5" tabindex="0" aria-label="Warning of rustc">{textSays}</pre>
		<p class="mt-4 text-sm text-muted-foreground">
			Sources:
			<a class="underline underline-offset-4" href="https://gitlab.com/x86-psABIs/x86-64-ABI" target="_blank" rel="noreferrer">x86-64 ABI</a>,
			<a
				class="underline underline-offset-4"
				href="https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention"
				target="_blank"
				rel="noreferrer">Windows calling convention</a
			>,
			<a
				class="underline underline-offset-4"
				href="https://github.com/ARM-software/abi-aa/blob/main/aapcs64/aapcs64.rst"
				target="_blank"
				rel="noreferrer">Arm procedure call standard</a
			>,
			<a class="underline underline-offset-4" href="https://doc.rust-lang.org/nomicon/ffi.html" target="_blank" rel="noreferrer">Rustonomicon</a>,
			<a class="underline underline-offset-4" href="https://pkg.go.dev/cmd/cgo" target="_blank" rel="noreferrer">cgo</a>,
			<a class="underline underline-offset-4" href="https://openjdk.org/jeps/454" target="_blank" rel="noreferrer">JEP 454</a>.
		</p>
	{/snippet}
</Explainer>
