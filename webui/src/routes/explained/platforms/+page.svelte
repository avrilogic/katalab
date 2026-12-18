<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import { example } from '#lib/explain/examples.js';
	import Explainer from '#lib/explain/Explainer.svelte';
	import {
		bytesFor,
		codeFor,
		compared,
		functions,
		groups,
		instructionsFor,
		jobs,
		operations,
		platforms,
		registers,
		whoDoes
	} from '#lib/explain/platforms.js';
	import { choose, chosen } from '#lib/explain/state.svelte.js';
	import { noFill } from '#lib/no-fill.js';

	const platform = $derived(chosen(platforms, 'platform'));
	const fn = $derived(chosen(functions, 'function'));
	const all = $derived(registers[platform.id]);
	const picked = $derived(chosen(all, 'register'));
	/** The one under the mouse, as long as it is there. */
	let hovered = $state<string>();
	const shown = $derived(all.find((r) => r.id === hovered) ?? picked);
	const group = $derived(groups.find((g) => g.id === shown.group)!);
	const name = $props.id();
</script>

<!-- One thing on all three platforms: beside each other, on a phone below each other. -->
{#snippet row(title: string, note: string | undefined, cells: { text: string; small?: string }[], mono: boolean)}
	<li class="grid gap-x-5 gap-y-1.5 border-t py-3 md:grid-cols-[minmax(0,11rem)_repeat(3,minmax(0,1fr))]">
		<div>
			<h3 class="font-semibold">{title}</h3>
			{#if note}<p class="text-sm text-muted-foreground">{note}</p>{/if}
		</div>
		{#each platforms as p, i (p.id)}
			<div class="grid grid-cols-[5rem_minmax(0,1fr)] gap-2 rounded-lg px-2 py-1 md:block {p.id === platform.id ? 'bg-accent' : ''}">
				<p class="text-sm text-muted-foreground md:sr-only">{p.name}</p>
				<div>
					<p class={mono ? 'font-mono text-[0.9rem] leading-6 break-words whitespace-pre-wrap' : 'text-sm leading-6'}>{cells[i]!.text}</p>
					{#if cells[i]!.small}<p class="text-xs text-muted-foreground">{cells[i]!.small}</p>{/if}
				</div>
			</div>
		{/each}
	</li>
{/snippet}
{#snippet head()}
	<div class="hidden gap-x-5 pb-2 text-sm font-semibold md:grid md:grid-cols-[minmax(0,11rem)_repeat(3,minmax(0,1fr))]" aria-hidden="true">
		<span></span>
		{#each platforms as p (p.id)}<span class="px-2">{p.name}</span>{/each}
	</div>
{/snippet}

<Explainer id="platforms">
	<Choice label="Platform" options={platforms} value={platform.id} onchoose={(id) => choose({ platform: id, register: undefined })} />

	<div class="mt-4 grid grid-cols-[minmax(0,1fr)] items-start gap-4 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
		<section class="surface-solid p-4 sm:p-5" aria-labelledby="registers">
			<h2 id="registers" class="text-lg font-semibold">The registers of {platform.name}</h2>
			<p class="text-sm text-muted-foreground">Point at one or choose it to see what it is for.</p>
			<div class="mt-3 grid gap-4" data-testid="registers">
				{#each groups as g (g.id)}
					<fieldset>
						<legend class="mb-1.5 text-sm"><span class="font-semibold">{g.name}</span> <span class="text-muted-foreground">{g.about}</span></legend>
						<div class="flex flex-wrap gap-1.5">
							{#each all.filter((r) => r.group === g.id) as r (r.id)}
								<label
									onpointerenter={(e) => {
										if (e.pointerType === 'mouse') hovered = r.id;
									}}
									onpointerleave={() => (hovered = undefined)}
									class="grid h-10 min-w-12 cursor-pointer place-items-center rounded-xl border bg-card px-2.5 font-mono text-sm font-semibold transition-colors hover:border-ring has-checked:border-primary has-checked:bg-primary has-checked:text-primary-foreground has-focus-visible:ring-3 has-focus-visible:ring-ring/60"
								>
									<input
										type="radio"
										{name}
										value={r.id}
										checked={r.id === picked.id}
										onchange={() => {
											hovered = undefined;
											choose({ register: r.id });
										}}
										class="sr-only"
										{...noFill({ type: 'radio' })}
									/>
									{r.name}
								</label>
							{/each}
						</div>
					</fieldset>
				{/each}
			</div>
		</section>

		<section class="surface-solid p-4 sm:p-5 lg:sticky lg:top-20 lg:min-h-[36rem]" aria-live="polite" data-testid="register">
			<h2 class="font-mono text-2xl font-semibold">{shown.name}</h2>
			<p class="text-sm text-muted-foreground">{group.name}</p>
			<p class="mt-3 text-lg leading-relaxed">{shown.says}</p>

			<h3 class="mt-4 mb-1.5 text-sm font-semibold text-muted-foreground">Names and widths</h3>
			<ul class="grid gap-1">
				{#each shown.parts as p (p.name)}
					<!-- Every part is the lower end of the register, so it lies on the right. -->
					<li class="flex items-center gap-3 text-sm">
						<span class="w-14 shrink-0 text-right text-muted-foreground">{p.bits} bits</span>
						<span class="flex grow justify-end">
							<span class="rounded-md bg-muted px-2 py-0.5 text-right font-mono font-semibold" style:width="{Math.max((p.bits / 64) * 100, 18)}%">{p.name}</span>
						</span>
					</li>
				{/each}
			</ul>

			{#each shown.jobs as j (j)}
				<h3 class="mt-4 mb-1 text-sm font-semibold text-muted-foreground">{jobs[j]}</h3>
				<dl class="grid grid-cols-[5rem_minmax(0,1fr)] gap-x-3 gap-y-0.5 text-sm">
					{#each whoDoes(j) as w (w.platform)}
						<dt>{w.name}</dt>
						<dd class={w.register ? 'font-mono font-semibold' : ''}>{w.register ?? w.instead}</dd>
					{/each}
				</dl>
			{/each}
		</section>
	</div>

	<section class="surface-solid mt-4 p-4 sm:p-5" aria-labelledby="operations">
		<h2 id="operations" class="text-lg font-semibold">The same operation on each</h2>
		<p class="mb-3 max-w-3xl text-sm text-muted-foreground">
			The target stands first, except in a store on ARM64 and RISC-V, where it stands last. Sizes are those of the assembler, before linking.
		</p>
		{@render head()}
		<ul data-testid="operations">
			{#each operations as o (o.id)}
				{@render row(
					o.name,
					o.note,
					platforms.map((p) => ({
						text: instructionsFor(o.id, p.id),
						small: `${bytesFor(o.id, p.id)} ${bytesFor(o.id, p.id) === 1 ? 'byte' : 'bytes'}`
					})),
					true
				)}
			{/each}
		</ul>
	</section>

	<section class="mt-8" aria-labelledby="function">
		<h2 id="function" class="mb-3 text-xl font-semibold">A small function on each</h2>
		<Choice label="The function shows" options={functions} value={fn.id} onchoose={(id) => choose({ function: id })} />
		<div class="surface-solid mt-4 p-4 sm:p-5"><Code source={example(`arch_${fn.id}.c`)} /></div>
		<div class="mt-4 grid grid-cols-[minmax(0,1fr)] gap-4 lg:grid-cols-[repeat(3,minmax(0,1fr))]" data-testid="compiled">
			{#each platforms as p (p.id)}
				<section class="surface-solid p-4 sm:p-5">
					<h3 class="text-lg font-semibold">{p.name}</h3>
					<p class="mt-1 text-sm lg:min-h-24">{fn.says[p.id]}</p>
					<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
					<pre class="mt-3 overflow-x-auto font-mono text-[0.85rem] leading-[22px]" tabindex="0" aria-label="Machine code for {p.name}">{codeFor(
							fn.id,
							p.id
						)}</pre>
				</section>
			{/each}
		</div>
	</section>

	{#snippet more()}
		<h2 class="mb-3 text-xl font-semibold">The rules beside each other</h2>
		<div class="surface-solid p-4 sm:p-5">
			{@render head()}
			<ul data-testid="rules">
				{#each compared as c (c.what)}
					{@render row(c.what, undefined, c.answers.map((text) => ({ text })), false)}
				{/each}
			</ul>
		</div>

		<h2 class="mt-8 mb-2 text-xl font-semibold">And on Windows?</h2>
		<div class="grid max-w-5xl gap-x-10 gap-y-3 md:grid-cols-2">
			<p>
				The processor is the same, the agreement is not. On x86-64 above you see the System V rules of Linux, macOS and the BSDs. Windows passes only
				four arguments in registers, <span class="font-mono text-sm">rcx, rdx, r8, r9</span>, and the caller leaves 32 bytes free on the stack for them. A
				function must also give back <span class="font-mono text-sm">rdi</span> and <span class="font-mono text-sm">rsi</span>, and
				<span class="font-mono text-sm">xmm6 to xmm15</span>.
			</p>
			<p>
				On ARM64, Windows and macOS follow the rules above with small changes; both keep <span class="font-mono text-sm">x18</span> for themselves. Numbers
				of system calls belong to each system: those above are for Linux.
			</p>
		</div>
		<p class="mt-4 max-w-5xl">
			More about single steps:
			<a class="underline underline-offset-4" href="/explained/registers">what a write does to a register</a>,
			<a class="underline underline-offset-4" href="/explained/calling-convention">how arguments travel</a>,
			<a class="underline underline-offset-4" href="/explained/ffi">calls between languages</a>.
		</p>
		<p class="mt-4 text-sm text-muted-foreground">
			Sources:
			<a class="underline underline-offset-4" href="https://gitlab.com/x86-psABIs/x86-64-ABI" target="_blank" rel="noreferrer">x86-64 ABI</a>,
			<a class="underline underline-offset-4" href="https://github.com/ARM-software/abi-aa/blob/main/aapcs64/aapcs64.rst" target="_blank" rel="noreferrer"
				>Arm procedure call standard</a
			>,
			<a class="underline underline-offset-4" href="https://github.com/riscv-non-isa/riscv-elf-psabi-doc" target="_blank" rel="noreferrer">RISC-V psABI</a>,
			<a
				class="underline underline-offset-4"
				href="https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention"
				target="_blank"
				rel="noreferrer">Windows calling convention</a
			>,
			<a class="underline underline-offset-4" href="https://man7.org/linux/man-pages/man2/syscall.2.html" target="_blank" rel="noreferrer">syscall(2)</a>.
		</p>
	{/snippet}
</Explainer>
