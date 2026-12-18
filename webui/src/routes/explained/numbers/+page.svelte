<script lang="ts">
	import Minus from '@lucide/svelte/icons/minus';
	import Plus from '@lucide/svelte/icons/plus';
	import { Button } from '#lib/components/ui/button/index.js';
	import Choice from '#lib/explain/Choice.svelte';
	import Code from '#lib/explain/Code.svelte';
	import { byteSays, endings, precisions, signed, traps, views, weights } from '#lib/explain/memory.js';
	import { example } from '#lib/explain/examples.js';
	import Explainer from '#lib/explain/Explainer.svelte';
	import { choose, chosen, chosenNumber } from '#lib/explain/state.svelte.js';

	const view = $derived(chosen(views, 'view'));
	const byte = $derived(chosenNumber('byte', 255, 228));
	const ending = $derived(chosen(endings, 'order'));
	const precision = $derived(chosen(precisions, 'type'));
	const trap = $derived(chosen(traps, 'trap'));

	const set = (value: number) => choose({ byte: String((value + 256) % 256) });
	const parts = $derived(weights.filter((w) => byte & w));
</script>

<Explainer id="numbers">
	<Choice label="Look at" options={views} value={view.id} onchoose={(id) => choose({ view: id })} />

	<div class="mt-4">
		{#if view.id === 'byte'}
			<section class="surface p-4 sm:p-6">
				<div class="flex max-w-3xl flex-wrap items-center justify-between gap-3">
					<h2 class="text-lg font-semibold">Flip the bits</h2>
					<div class="flex gap-2">
						<Button variant="outline" onclick={() => set(byte - 1)} aria-label="One less"><Minus /></Button>
						<Button variant="outline" onclick={() => set(byte + 1)} aria-label="One more"><Plus /></Button>
					</div>
				</div>
				<div class="mt-4 grid max-w-3xl grid-cols-8 gap-1 sm:gap-2" role="group" aria-label="Bits">
					{#each weights as w (w)}
						<button
							type="button"
							aria-pressed={!!(byte & w)}
							onclick={() => set(byte ^ w)}
							class="flex cursor-pointer flex-col items-center gap-1.5 rounded-xl py-2 outline-none focus-visible:ring-3 focus-visible:ring-ring/60"
						>
							<span
								aria-hidden="true"
								class="grid aspect-square w-full max-w-16 place-items-center rounded-full border-3 border-primary font-mono text-lg font-semibold transition-colors sm:text-2xl {byte &
								w
									? 'bg-primary text-primary-foreground'
									: 'bg-card'}">{byte & w ? 1 : 0}</span
							>
							<span class="text-xs text-muted-foreground tabular-nums sm:text-sm"
								><span class="sr-only">Bit for </span>{#if w === 128}<span aria-hidden="true">±</span>{/if}{w}</span
							>
						</button>
					{/each}
				</div>
				<dl class="mt-5 grid gap-x-8 gap-y-4 sm:grid-cols-3" aria-live="polite">
					<div>
						<dt class="text-sm text-muted-foreground"><code class="font-mono">unsigned char</code>, in Rust <code class="font-mono">u8</code></dt>
						<dd class="text-4xl font-semibold tabular-nums" data-testid="unsigned">{byte}</dd>
						<dd class="text-sm text-muted-foreground">{parts.join(' + ') || 'nothing set'}</dd>
					</div>
					<div>
						<dt class="text-sm text-muted-foreground"><code class="font-mono">signed char</code>, in Rust <code class="font-mono">i8</code></dt>
						<dd class="text-4xl font-semibold tabular-nums" data-testid="signed">{signed[byte]}</dd>
						<dd class="text-sm text-muted-foreground">
							{byte > 127 ? ['-128', ...parts.slice(1)].join(' + ') : parts.join(' + ') || 'nothing set'}
						</dd>
					</div>
					<div>
						<dt class="text-sm text-muted-foreground">Written in hex</dt>
						<dd class="font-mono text-4xl font-semibold">0x{byte.toString(16).toUpperCase().padStart(2, '0')}</dd>
						<dd class="text-sm text-muted-foreground">four bits a digit</dd>
					</div>
				</dl>
				<p class="mt-5 min-h-14 border-t pt-4 text-lg" aria-live="polite">{byteSays(byte)}</p>
			</section>
		{:else if view.id === 'order'}
			<section class="surface grid gap-5 p-4 sm:p-6">
				<Choice label="The machine is" options={endings} value={ending.id} onchoose={(id) => choose({ order: id })} />
				<Code source={example('order.c')} />
				<div data-belt="blue">
					<p class="mb-2 text-sm text-muted-foreground">In memory, from the first address on</p>
					<ol class="grid max-w-xl grid-cols-4 gap-1.5 sm:gap-2">
						{#each ending.bytes as b, i (i)}
							<li>
								<span
									class="grid h-16 place-items-center rounded-xl bg-(--silk-core) font-mono text-2xl font-semibold text-(--silk-dot)"
									data-testid="byte">{b}</span
								>
								<span class="mt-1 block text-center font-mono text-sm text-muted-foreground">+{i}</span>
							</li>
						{/each}
					</ol>
				</div>
				<p class="border-t pt-4 text-lg" aria-live="polite">{ending.says}</p>
			</section>
		{:else if view.id === 'tenths'}
			<section class="surface-solid grid gap-5 p-4 sm:p-6">
				<div class="flex flex-wrap items-end justify-between gap-4">
					<Choice label="Calculated with" options={precisions} value={precision.id} onchoose={(id) => choose({ type: id })} />
					<p class="font-mono text-xl font-semibold" data-testid="equal">
						0.1 + 0.2 == 0.3 is <span class={precision.equal ? 'text-success' : 'text-destructive'}>{precision.equal}</span>
					</p>
				</div>
				<ul class="grid gap-4">
					{#each precision.rows as t (t.name)}
						<li class="grid gap-x-4 gap-y-1 sm:grid-cols-[6rem_minmax(0,1fr)]">
							<span class="font-mono font-semibold">{t.name}</span>
							<div>
								<p class="font-mono text-sm leading-6 break-all">
									<span class="text-(--code-string)">{t.bits[0]}</span>
									<span class="text-(--code-type)">{t.bits.slice(1, 1 + precision.exponent)}</span>
									<span class="text-(--code-keyword)">{t.bits.slice(1 + precision.exponent)}</span>
								</p>
								<p class="font-mono text-sm break-all">{t.value}</p>
							</div>
						</li>
					{/each}
				</ul>
				<p class="text-sm text-muted-foreground">
					The bits are <span class="font-semibold text-(--code-string)">sign</span>,
					<span class="font-semibold text-(--code-type)">exponent</span> and
					<span class="font-semibold text-(--code-keyword)">fraction</span>. Below them is the number they stand for, to its last digit.
				</p>
				<p class="border-t pt-4 text-lg" aria-live="polite">{precision.says} Compare with a tolerance, and count money in cents.</p>
			</section>
		{:else}
			<section class="surface grid gap-5 p-4 sm:p-6">
				<Choice label="Trap" options={traps} value={trap.id} onchoose={(id) => choose({ trap: id })} />
				<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[repeat(2,minmax(0,1fr))]">
					<Code source={example(trap.file)} />
					<div aria-live="polite">
						<h2 class="text-sm font-semibold text-muted-foreground">The program prints</h2>
						<p class="mt-1 font-mono text-2xl font-semibold" data-testid="prints">{trap.prints}</p>
						<p class="mt-4 border-t pt-4 text-lg leading-relaxed">{trap.says}</p>
					</div>
				</div>
			</section>
		{/if}
	</div>

	{#snippet more()}
		<h2 class="mb-2 text-xl font-semibold">What happens at the end of the range?</h2>
		<p class="max-w-3xl">
			Unsigned numbers start again at 0; C promises that. For an int there is no promise at all: its overflow is undefined, and
			<a class="underline underline-offset-4" href="/explained/optimizer?function=bigger">the optimizer makes use of it</a>. Rust stops with a
			panic in a debug build and wraps around in a release build; <code class="font-mono text-sm">checked_add</code> and
			<code class="font-mono text-sm">wrapping_add</code> say what you mean.
		</p>
	{/snippet}
</Explainer>
