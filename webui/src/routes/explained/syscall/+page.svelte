<script lang="ts">
	import { exitCodes, statesOf, syscallProgram } from '#lib/explain/asm-explainers.js';
	import Choice from '#lib/explain/Choice.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import MachineView from '#lib/explain/MachineView.svelte';
	import { choose, chosen, chosenNumber } from '#lib/explain/state.svelte.js';

	const code = $derived(chosen(exitCodes, 'exit'));
	const source = $derived(syscallProgram(code.id));
	const states = $derived(statesOf(source, { rsi: 0x2000n }));
	const at = $derived(Math.min(chosenNumber('step', 9999, 0), states.length - 1));
</script>

<Explainer id="syscall">
	<div class="mb-4"><Choice label="The end" options={exitCodes} value={code.id} onchoose={(id) => choose({ exit: id, step: '0' })} /></div>
	<MachineView {source} {states} {at} registers={['rax', 'rdi', 'rsi', 'rdx', 'rbx']} memory={{ from: 0x2000n, words: 1, size: 8 }} />
	{#snippet more()}
		<p>
			On ARM64 and RISC-V the numbers and registers are others: <a class="font-semibold underline underline-offset-4" href="/explained/platforms?register=rax">every platform beside each other</a>.
		</p>
	{/snippet}
</Explainer>
