<script lang="ts">
	import { argumentCounts, argumentRegisters, callProgram, statesOf } from '#lib/explain/asm-explainers.js';
	import Choice from '#lib/explain/Choice.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import MachineView from '#lib/explain/MachineView.svelte';
	import { choose, chosen, chosenNumber } from '#lib/explain/state.svelte.js';

	const count = $derived(chosen(argumentCounts, 'arguments', '3'));
	const source = $derived(callProgram(Number(count.id)));
	const states = $derived(statesOf(source));
	const at = $derived(Math.min(chosenNumber('step', 9999, 0), states.length - 1));
</script>

<Explainer id="calling-convention">
	<div class="mb-4"><Choice label="Arguments" options={argumentCounts} value={count.id} onchoose={(id) => choose({ arguments: id, step: '0' })} /></div>
	<MachineView {source} {states} {at} registers={[...argumentRegisters, 'rax', 'rsp']} stack labels={new Map([[0x7ff0n - 8n, 'return address']])}>
		{#snippet extra()}
			<p class="text-sm text-muted-foreground">
				A seventh argument would go onto the stack. The called function may change <span class="font-mono">rax, rcx, rdx, rsi, rdi, r8 to r11</span>; it
				must give back <span class="font-mono">rbx, rbp, r12 to r15</span> as it got them.
			</p>
		{/snippet}
	</MachineView>
	{#snippet more()}
		<p>
			Other processors, other registers: <a class="font-semibold underline underline-offset-4" href="/explained/platforms">the rules of x86-64, ARM64 and RISC-V beside each other</a>.
		</p>
	{/snippet}
</Explainer>
