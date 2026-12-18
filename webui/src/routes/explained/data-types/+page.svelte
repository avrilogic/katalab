<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import { machines, sizesOf, usual, valuesOf } from '#lib/explain/content.js';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';

	const machine = $derived(chosen(machines, 'machine'));
	const common = Object.fromEntries(sizesOf(usual));
	const types = $derived(sizesOf(machine.id).map(([name, bytes]) => ({ name, bytes, usual: common[name]! })));
	const values = $derived(valuesOf(machine.id));
	const fits = $derived(values.ms === 3_000_000_000);
	const plural = (n: number) => `${n} byte${n === 1 ? '' : 's'}`;

	// Widths that do not depend on the machine, and the one that does.
	const languages = [
		['1 byte', 'int8_t', 'i8', 'int8', 'byte'],
		['2 bytes', 'int16_t', 'i16', 'int16', 'short'],
		['4 bytes', 'int32_t', 'i32', 'int32', 'int'],
		['8 bytes', 'int64_t', 'i64', 'int64', 'long'],
		['like a pointer', 'intptr_t', 'isize', 'int', 'has none']
	];
</script>

<Explainer id="data-types">
	<Choice label="Machine" options={machines} value={machine.id} onchoose={(id) => choose({ machine: id })} />

	<div class="mt-4 grid gap-4 grid-cols-[minmax(0,1fr)] lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
		<section class="surface p-4 sm:p-5" aria-label="Sizes of the types" data-belt="blue">
			<ul class="grid gap-1.5">
				{#each types as t (t.name)}
					<li class="grid grid-cols-[5.5rem_1fr] items-center gap-x-3 sm:grid-cols-[6rem_1fr_11rem]">
						<code class="font-mono text-sm {t.name === 'long' ? 'font-bold' : ''}">{t.name}</code>
						<span class="relative grid h-6 grid-cols-8 gap-0.5" aria-hidden="true">
							{#each { length: 8 }, i (i)}
								<span
									class="rounded-[5px] transition-colors duration-300 {i < t.bytes
										? t.bytes === t.usual
											? 'bg-(--silk-mid)'
											: 'bg-primary'
										: i < t.usual
											? 'border-2 border-dashed border-input'
											: 'bg-muted'}"
								></span>
							{/each}
						</span>
						<span class="col-start-2 text-sm tabular-nums sm:col-start-3">
							{plural(t.bytes)}{#if t.bytes !== t.usual}<strong class="font-semibold">, not {t.usual}</strong>{/if}
						</span>
					</li>
				{/each}
			</ul>
			<p class="mt-3 text-sm text-muted-foreground">
				{#if machine.id === usual}Choose another machine; what differs from this one is marked.{:else}Marked: what differs from 64-bit x86 Linux.{/if}
			</p>
		</section>

		<section class="surface flex flex-col gap-3 p-4 sm:p-5" aria-live="polite">
			<h2 class="text-lg font-semibold">Three billion in a long</h2>
			<div class="rounded-lg bg-muted py-2"><Code source={'long ms = 3000000000;\nprintf("%ld", ms);'} /></div>
			<p class="font-mono text-3xl font-semibold {fits ? 'text-success' : 'text-destructive'}">{values.ms}</p>
			<p>{machine.why}</p>
			{#if machine.model}
				<p class="mt-auto text-sm text-muted-foreground">
					This choice of sizes is called {machine.model}.
				</p>
			{/if}
		</section>
	</div>

	<section class="surface mt-4 grid gap-x-8 gap-y-3 p-4 sm:p-5 md:grid-cols-[1fr_auto]" aria-live="polite">
		<div>
			<h2 class="text-lg font-semibold">A plain char may have a sign, or not</h2>
			<p class="mt-1">
				The byte 0xE4 is an ä in old text files and a part of many letters in UTF-8. C leaves open whether a char with it is negative. x86 and
				Apple say yes, Arm Linux says no. For bytes, write <code class="font-mono text-sm">unsigned char</code> or
				<code class="font-mono text-sm">uint8_t</code>.
			</p>
		</div>
		<p class="self-center">
			<code class="font-mono text-sm">(int)(char)0xE4</code> is
			<strong class="ml-1 font-mono text-3xl font-semibold tabular-nums">{values.letter}</strong>
		</p>
	</section>

	{#snippet more()}
		<h2 class="mb-3 text-xl font-semibold">The same widths elsewhere</h2>
		<div class="surface-solid overflow-x-auto px-4 py-2 sm:px-5">
			<table class="w-full min-w-96 text-left">
				<thead class="text-sm text-muted-foreground">
					<tr>{#each ['Width', 'C', 'Rust', 'Go', 'Java'] as h (h)}<th class="py-2 pr-4 font-semibold">{h}</th>{/each}</tr>
				</thead>
				<tbody>
					{#each languages as [width, ...names] (width)}
						<tr class="border-t">
							<th class="py-2 pr-4 font-semibold">{width}</th>
							{#each names as n, i (i)}<td class="py-2 pr-4 {n === 'has none' ? 'text-muted-foreground' : 'font-mono text-sm'}">{n}</td>{/each}
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<p class="mt-3 max-w-3xl">
			Only the last row depends on the machine. Go's <code class="font-mono text-sm">int</code> belongs there, so it has 4 bytes on a 32-bit
			machine; Java's <code class="font-mono text-sm">int</code> always has 4.
		</p>
		<p class="mt-1 text-sm text-muted-foreground">
			Sources:
			<a class="underline underline-offset-4" href="https://doc.rust-lang.org/reference/types/numeric.html" target="_blank" rel="noreferrer"
				>Rust reference</a
			>,
			<a class="underline underline-offset-4" href="https://go.dev/ref/spec#Numeric_types" target="_blank" rel="noreferrer">Go specification</a>,
			<a
				class="underline underline-offset-4"
				href="https://docs.oracle.com/javase/specs/jls/se25/html/jls-4.html#jls-4.2.1"
				target="_blank"
				rel="noreferrer">Java language specification</a
			>.
		</p>

		<h2 class="mt-8 mb-2 text-xl font-semibold">Why are there two answers?</h2>
		<div class="grid max-w-5xl gap-x-10 gap-y-3 md:grid-cols-2">
			<p>
				When machines went from 32 to 64 bits, both sides wanted to break as little old code as possible, and the old code relied on
				different things. <strong>Unix</strong> programs kept pointers in a long, so long had to grow together with the pointer.
			</p>
			<p>
				<strong>Windows</strong> programs took a long for exactly 32 bits, in files, in network data and in the interfaces of the system
				itself, where a DWORD is an unsigned long. So long stayed, and only pointers grew. That int has 32 bits is one thing both agree on.
			</p>
		</div>
		<p class="mt-2 text-sm text-muted-foreground">
			Source:
			<a class="underline underline-offset-4" href="https://devblogs.microsoft.com/oldnewthing/20050131-00/?p=36563" target="_blank" rel="noreferrer"
				>Raymond Chen, Why did the Win64 team choose the LLP64 model?</a
			>
		</p>
	{/snippet}
</Explainer>
