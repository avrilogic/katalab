<script lang="ts">
	import { bytesOf, registerProgram, registerStarts, statesOf } from '#lib/explain/asm-explainers.js';
	import Choice from '#lib/explain/Choice.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import MachineView from '#lib/explain/MachineView.svelte';
	import { choose, chosen, chosenNumber } from '#lib/explain/state.svelte.js';

	const start = $derived(chosen(registerStarts, 'start'));
	const source = $derived(registerProgram(start.value));
	const states = $derived(statesOf(source));
	const at = $derived(Math.min(chosenNumber('step', 9999, 0), states.length - 1));
</script>

<Explainer id="registers">
	<div class="mb-4"><Choice label="rax at the start" options={registerStarts} value={start.id} onchoose={(id) => choose({ start: id, step: '0' })} /></div>
	<MachineView {source} {states} {at} registers={['rax', 'r8']}>
		{#snippet extra(s)}
			<div>
				<h2 class="mb-1.5 text-sm font-semibold text-muted-foreground">The eight bytes of rax, the highest first</h2>
				<ol class="flex flex-wrap gap-1.5 font-mono" data-testid="bytes" data-belt="blue">
					{#each bytesOf(s.regs.rax, states[Math.max(at - 1, 0)]!.regs.rax) as b, i (i)}
						<li class="grid w-11 justify-items-center gap-0.5">
							<span class="grid h-11 w-full place-items-center rounded-xl text-base font-semibold {b.changed && at > 0 ? 'bg-(--silk-core) text-(--silk-dot)' : 'bg-muted'}"
								>{b.byte}</span
							>
							<span class="text-[0.65rem] text-muted-foreground">{i === 7 ? 'al' : i === 6 ? 'ah' : i >= 4 ? 'eax' : ''}</span>
						</li>
					{/each}
				</ol>
			</div>
		{/snippet}
	</MachineView>
	{#snippet more()}
		<p>
			All registers, what each is for, and the same on ARM64 and RISC-V: <a class="font-semibold underline underline-offset-4" href="/explained/platforms">the registers and instructions of each platform</a>.
		</p>
	{/snippet}
</Explainer>
