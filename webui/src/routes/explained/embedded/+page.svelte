<script lang="ts">
	import Zap from '@lucide/svelte/icons/zap';
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import {
		after,
		before,
		buffers,
		collides,
		constants,
		duration,
		floats,
		mayDo,
		other,
		pointers,
		ram,
		read,
		readers,
		readingSays,
		stack,
		strikes,
		views,
		watchOut,
		writes
	} from '#lib/explain/embedded.js';
	import { example } from '#lib/explain/examples.js';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';

	const view = $derived(chosen(views, 'view'));
	const reader = $derived(chosen(readers, 'reading'));
	const strike = $derived(chosen(strikes, 'strikes'));
	const reading = $derived(read(reader.code, strike.id));
	const pointer = $derived(chosen(pointers, 'pointer'));
	const constant = $derived(chosen(constants, 'constant'));
	const buffer = $derived(chosen(buffers, 'buffer'));
	const crash = $derived(collides(Number(buffer.id)));

	const hex = (n: number, digits = 2) => n.toString(16).toUpperCase().padStart(digits, '0');
	const share = (bytes: number) => `${(bytes / ram) * 100}%`;
</script>

{#snippet machine(code: string, label: string)}
	<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
	<pre class="overflow-x-auto font-mono text-[0.9rem] leading-[26px]" tabindex="0" aria-label={label}>{code}</pre>
{/snippet}

<Explainer id="embedded">
	<Choice label="Look at" options={views} value={view.id} onchoose={(id) => choose({ view: id })} />

	{#if view.id === 'interrupt'}
		<div class="mt-4 flex flex-wrap gap-x-8 gap-y-3">
			<Choice label="The main program" options={readers} value={reader.id} onchoose={(id) => choose({ reading: id })} />
			<Choice label="The interrupt comes" options={strikes} value={strike.id} onchoose={(id) => choose({ strikes: id })} />
		</div>
		<div class="mt-4 grid grid-cols-[minmax(0,1fr)] gap-4 lg:grid-cols-[repeat(2,minmax(0,1fr))]">
			<section class="surface-solid p-4 sm:p-5">
				<h2 class="mb-2 text-lg font-semibold">You write</h2>
				<Code source={example(reader.file)} />
				<p class="mt-3 text-sm text-muted-foreground">An interrupt counts ticks up every millisecond.</p>
			</section>
			<section class="surface-solid p-4 sm:p-5">
				<h2 class="mb-2 text-lg font-semibold">The processor does</h2>
				<ol class="font-mono text-[0.9rem] leading-[30px]">
					{#each reader.code.split('\n') as line, i (i)}
						{#if reading.at === i}
							<li
								class="my-1 flex flex-wrap items-center gap-2 rounded-lg bg-(--silk-core) px-3 font-sans font-semibold text-(--silk-dot)"
								data-belt="orange"
							>
								<Zap class="size-4" /> Interrupt: ticks goes from 0x{hex(before, 4)} to 0x{hex(after, 4)}
							</li>
						{/if}
						<li>{line}</li>
					{/each}
				</ol>
				<dl class="mt-4 grid grid-cols-[auto_auto_1fr] gap-x-6 gap-y-1 border-t pt-4">
					{#each [['high byte', reading.high], ['low byte', reading.low]] as const as [name, value] (name)}
						<div>
							<dt class="text-sm text-muted-foreground">{name}</dt>
							<dd class="font-mono text-2xl font-semibold">{hex(value)}</dd>
						</div>
					{/each}
					<div>
						<dt class="text-sm text-muted-foreground">now() gives</dt>
						<dd class="text-2xl font-semibold {reading.torn ? 'text-destructive' : 'text-success'}" data-testid="value">{reading.value}</dd>
					</div>
				</dl>
				<p class="mt-1 text-sm text-muted-foreground">Right would be {before} or {after}.</p>
			</section>
		</div>
		<p class="surface mt-4 p-4 text-lg leading-relaxed sm:p-5" aria-live="polite">{readingSays(reader.id === 'guarded', reading)}</p>

		<div class="mt-4 grid gap-4 md:grid-cols-2">
			{#each [['What an interrupt should do', mayDo.yes], ['What it must not do', mayDo.no]] as const as [title, list] (title)}
				<section class="surface-solid p-4 sm:p-5">
					<h2 class="text-lg font-semibold">{title}</h2>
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
	{:else if view.id === 'register'}
		<div class="mt-4"><Choice label="The pointer to the pin" options={pointers} value={pointer.id} onchoose={(id) => choose({ pointer: id })} /></div>
		<div class="mt-4 grid grid-cols-[minmax(0,1fr)] gap-4 lg:grid-cols-[repeat(2,minmax(0,1fr))]">
			<section class="surface-solid p-4 sm:p-5">
				<h2 class="mb-2 text-lg font-semibold">You write: on, off, on</h2>
				<Code source={example(pointer.file)} />
			</section>
			<section class="surface-solid p-4 sm:p-5">
				<div class="mb-2 flex flex-wrap items-baseline justify-between gap-x-4">
					<h2 class="text-lg font-semibold">The pin gets</h2>
					<p class="text-2xl font-semibold" data-testid="writes">{writes(pointer.code)} of 3 writes</p>
				</div>
				{@render machine(pointer.code, 'Machine code')}
				<!-- The pin over time: up is on. -->
				<svg viewBox="0 0 400 70" class="mt-3 w-full max-w-md" fill="none" aria-hidden="true">
					<path
						d={writes(pointer.code) === 3 ? 'M8 60H90V12H170V60H250V12H392' : 'M8 60H90V12H392'}
						stroke-width="6"
						stroke-linejoin="round"
						stroke-linecap="round"
						class={writes(pointer.code) === 3 ? 'stroke-primary' : 'stroke-destructive'}
					/>
				</svg>
			</section>
		</div>
		<p class="surface mt-4 p-4 text-lg leading-relaxed sm:p-5" aria-live="polite">{pointer.text}</p>
	{:else if view.id === 'int'}
		<div class="mt-4"><Choice label="One minute in milliseconds" options={constants} value={constant.id} onchoose={(id) => choose({ constant: id })} /></div>
		<section class="surface-solid mt-4 grid grid-cols-[minmax(0,1fr)] gap-x-10 gap-y-5 p-4 sm:p-5 lg:grid-cols-[repeat(2,minmax(0,1fr))]">
			<div>
				<Code source={example(constant.file)} />
				{#if constant.says}
					<h2 class="mt-5 text-sm font-semibold text-muted-foreground">The compiler warns</h2>
					<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
					<pre class="mt-1 overflow-x-auto rounded-lg bg-muted p-3 font-mono text-[13px] leading-5" tabindex="0" aria-label="Warning">{constant.says}</pre>
				{/if}
			</div>
			<div aria-live="polite">
				<h2 class="text-sm font-semibold text-muted-foreground">On an Arduino Uno the minute lasts</h2>
				<p class="text-4xl font-semibold {constant.id === 'plain' ? 'text-destructive' : 'text-success'}" data-testid="minute">
					{duration(constant.milliseconds)}
				</p>
				<p class="mt-4 text-lg leading-relaxed">
					{#if constant.id === 'plain'}
						Both numbers are ints, so C calculates with ints. Here they end at 32767, and 60000 does not fit. That minute has 4 bytes comes too
						late: first the wrong result, then the big box. On a PC the same line is right, so a test there finds nothing.
					{:else}
						UL makes the 1000 an unsigned long with at least 4 bytes, and 60 follows. It is enough to say so once, but at the first calculation.
					{/if}
				</p>
			</div>
		</section>
	{:else}
		<div class="mt-4"><Choice label="Your program wants a buffer of" options={buffers} value={buffer.id} onchoose={(id) => choose({ buffer: id })} /></div>
		<section class="surface-solid mt-4 p-4 sm:p-5">
			<div class="flex flex-wrap items-baseline justify-between gap-x-4">
				<h2 class="text-lg font-semibold">The {ram} bytes of an Arduino Uno</h2>
				<p class="text-sm text-muted-foreground">A photo of your telephone has about two thousand times as much.</p>
			</div>
			<div class="relative mt-4 h-20 overflow-hidden rounded-xl bg-muted" aria-hidden="true">
				<span
					data-belt="green"
					class="absolute inset-y-0 left-0 grid place-items-center bg-(--silk-core) text-sm font-semibold text-(--silk-dot)"
					style:width={share(other)}><span class="max-sm:hidden">variables</span></span
				>
				<span
					data-belt="blue"
					class="absolute inset-y-0 grid place-items-center bg-(--silk-core) text-sm font-semibold text-(--silk-dot) transition-[width] duration-300"
					style:left={share(other)}
					style:width={share(Math.min(Number(buffer.id), ram - other))}>buffer</span
				>
				<span
					class="absolute inset-y-0 right-0 grid place-items-center border-l-4 border-dashed text-sm font-semibold {crash
						? 'border-destructive bg-destructive text-background'
						: 'border-primary bg-card'}"
					style:width={share(stack)}><span class="max-sm:text-xs">stack</span></span
				>
			</div>
			<p class="mt-4 text-lg font-semibold {crash ? 'text-destructive' : 'text-success'}" aria-live="polite" data-testid="memory">
				{crash ? 'It builds, it starts, and then it behaves strangely.' : 'There is room between the variables and the stack.'}
			</p>
			<p class="mt-1 max-w-4xl text-lg leading-relaxed">
				{#if crash}
					The stack grows from the end towards the variables. With every call it comes nearer, and here it runs into the buffer. Nothing stops it
					and nothing reports it: a variable changes by itself, or a function returns to nowhere.
				{:else}
					Variables lie at the beginning, the stack grows from the end towards them. The linker tells how much the variables take. How deep the
					stack gets, it cannot say; leave enough room.
				{/if}
			</p>
			<p class="mt-2 text-sm text-muted-foreground">The picture assumes {other} bytes of other variables and {stack} bytes of stack.</p>
		</section>

		<section class="surface-solid mt-4 p-4 sm:p-5">
			<h2 class="text-lg font-semibold">Times 1.5, with and without a point</h2>
			<p class="mt-1 max-w-4xl">
				A small processor has no unit for numbers with a point. Every multiplication calls a function that does it with whole numbers, and that
				function takes time and flash. Often whole numbers do: count in hundredths of a degree instead of degrees.
			</p>
			<div class="mt-4 grid grid-cols-[minmax(0,1fr)] gap-x-10 gap-y-6 md:grid-cols-[repeat(2,minmax(0,1fr))]">
				{#each [['embedded_float.c', floats.float], ['embedded_fixed.c', floats.fixed]] as const as [file, code] (file)}
					<div>
						<Code source={example(file)} />
						<div class="mt-3 border-t pt-3">{@render machine(code, `Machine code of ${file}`)}</div>
					</div>
				{/each}
			</div>
		</section>
	{/if}

	{#snippet more()}
		<h2 class="mb-3 text-xl font-semibold">What to look out for</h2>
		<dl class="grid max-w-6xl gap-x-10 gap-y-3 md:grid-cols-2">
			{#each watchOut as [what, how] (what)}
				<div class="border-t pt-2">
					<dt class="font-semibold">{what}</dt>
					<dd>{how}</dd>
				</div>
			{/each}
		</dl>
		<h2 class="mt-8 mb-2 text-xl font-semibold">Before main, and after it</h2>
		<p class="max-w-3xl">
			Without an operating system nobody starts your program. The chip jumps to a fixed address; a few lines of start-up code copy the variables
			from flash into memory, set the others to 0 and call main. And main never returns, because there is nothing to return to.
		</p>
		<h2 class="mt-8 mb-2 text-xl font-semibold">How do you test this?</h2>
		<p class="max-w-3xl">
			Keep what calculates apart from what touches registers. The first part runs on your PC, with all the tools of
			<a class="underline underline-offset-4" href="/explained/ownership">the other pages</a>. Only the thin rest needs the board, a debugger and
			a pin that you can watch.
		</p>
		<p class="mt-4 text-sm text-muted-foreground">
			Sources:
			<a class="underline underline-offset-4" href="https://docs.arduino.cc/hardware/uno-rev3/" target="_blank" rel="noreferrer">Arduino Uno</a>,
			<a
				class="underline underline-offset-4"
				href="https://avrdudes.github.io/avr-libc/avr-libc-user-manual/group__util__atomic.html"
				target="_blank"
				rel="noreferrer">AVR-LibC on atomic blocks</a
			>,
			<a
				class="underline underline-offset-4"
				href="https://www.freertos.org/Documentation/02-Kernel/02-Kernel-features/11-Deferred-interrupt-handling"
				target="_blank"
				rel="noreferrer">FreeRTOS on deferred interrupt handling</a
			>.
		</p>
	{/snippet}
</Explainer>
