<script lang="ts">
	import type { Snippet } from 'svelte';
	import Code from './Code.svelte';
	import { known, load, type MachineState, type Reg } from './machine.js';
	import { choose } from './state.svelte.js';
	import Steps from './Steps.svelte';

	// A program of the explainers of assembly, step by step: the code with
	// the current line, the registers it uses, the flags, the stack or a
	// piece of memory, and what it printed (spec 011, story 4).
	let {
		source,
		states,
		at,
		registers,
		flags = false,
		stack = false,
		labels = new Map(),
		memory,
		extra
	}: {
		source: string;
		states: MachineState[];
		at: number;
		registers: Reg[];
		flags?: boolean;
		stack?: boolean;
		/** Names of words of the stack, by address. */
		labels?: Map<bigint, string>;
		/** A piece of memory to show: its first address, how many words, their size. */
		memory?: { from: bigint; words: number; size: number; marked?: bigint };
		extra?: Snippet<[MachineState]>;
	} = $props();

	const s = $derived(states[at]!);
	const hex = (v: bigint) => '0x' + BigInt.asUintN(64, v).toString(16);
	const value = (v: bigint) => {
		const signed = BigInt.asIntN(64, v);
		return signed < 0n ? `${hex(v)} (${signed})` : hex(v);
	};
	/** The words of the stack from its top down to rsp, the highest address first. */
	const words = $derived.by(() => {
		const out: { address: bigint; value?: bigint; label?: string; top: boolean }[] = [];
		const lowest = states.reduce((m, x) => (x.regs.rsp < m ? x.regs.rsp : m), states[0]!.regs.rsp);
		for (let a = states[0]!.regs.rsp - 8n; a >= lowest; a -= 8n) {
			const inside = a >= s.regs.rsp;
			out.push({ address: a, value: inside && known(s.memory, a) ? load(s.memory, a) : undefined, label: labels.get(a), top: a === s.regs.rsp });
		}
		return out;
	});
</script>

<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
	<section class="surface-solid grid min-w-0 gap-5 p-4 sm:p-6">
		<div class="grid grid-cols-1 gap-x-4 gap-y-1 font-mono text-sm min-[420px]:grid-cols-2" data-testid="registers">
			{#each registers as r (r)}
				<div class="flex min-w-0 justify-between gap-3 rounded-lg px-2 py-1 {s.changed.has(r) ? 'bg-(--silk-core) text-(--silk-dot)' : 'bg-muted'}" data-register={r}>
					<span class="font-semibold">{r}</span><span class="truncate">{value(s.regs[r])}</span>
				</div>
			{/each}
		</div>
		{#if flags}
			<div class="flex flex-wrap gap-2" data-testid="flags">
				{#each ['ZF', 'SF', 'CF', 'OF'] as const as f (f)}
					<span
						class="flex items-center gap-2 rounded-full border px-3 py-1 font-mono text-sm {s.changed.has(f) ? 'border-(--silk-mid)' : ''}"
						data-flag={f}
						data-on={s.flags[f]}
					>
						<span class="size-2.5 rounded-full {s.flags[f] ? 'bg-(--silk-core)' : 'bg-muted-foreground/30'}"></span>{f} = {s.flags[f] ? 1 : 0}
					</span>
				{/each}
			</div>
		{/if}
		{#if stack && words.length > 0}
			<div>
				<h2 class="mb-1.5 text-sm font-semibold text-muted-foreground">The stack, growing downward</h2>
				<ol class="grid gap-1 font-mono text-sm" data-testid="stack">
					{#each words as w (w.address)}
						<li
							class="flex min-w-0 flex-wrap justify-between gap-x-3 rounded-lg px-2 py-1 {w.value === undefined
								? 'border border-dashed text-muted-foreground'
								: s.changed.has(hex(w.address))
									? 'bg-(--silk-core) text-(--silk-dot)'
									: 'bg-muted'}"
						>
							<span>{w.top ? 'rsp → ' : ''}{hex(w.address)}{w.label ? ` ${w.label}` : ''}</span>
							<span>{w.value === undefined ? 'free' : value(w.value)}</span>
						</li>
					{/each}
				</ol>
			</div>
		{/if}
		{#if memory}
			<div>
				<h2 class="mb-1.5 text-sm font-semibold text-muted-foreground">Memory</h2>
				<ol class="grid gap-1 font-mono text-sm" data-testid="memory">
					{#each Array.from({ length: memory.words }, (_, i) => memory.from + BigInt(i * memory.size)) as a (a)}
						<li class="flex justify-between gap-3 rounded-lg px-2 py-1 {a === memory.marked ? 'bg-(--silk-core) text-(--silk-dot)' : 'bg-muted'}">
							<span>{hex(a)}</span><span>{known(s.memory, a, memory.size) ? hex(load(s.memory, a, memory.size)) : '?'}</span>
						</li>
					{/each}
				</ol>
			</div>
		{/if}
		{#if s.output || s.exit !== undefined}
			<p class="rounded-lg bg-muted p-3 font-mono text-sm whitespace-pre-wrap" data-testid="output">{s.output}{s.exit !== undefined ? `\n[exit code ${s.exit}]` : ''}</p>
		{/if}
		{@render extra?.(s)}
		<Steps count={states.length} step={at} onstep={(n) => choose({ step: String(n) })} says={s.says} />
	</section>
	<section class="surface min-w-0 p-4">
		<h2 class="mb-2 text-sm font-semibold text-muted-foreground">In assembly</h2>
		<Code {source} current={s.line + 1 || undefined} />
	</section>
</div>
