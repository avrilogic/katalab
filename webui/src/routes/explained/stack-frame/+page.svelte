<script lang="ts">
	import { frameArguments, frameLabels, frameProgram, statesOf } from '#lib/explain/asm-explainers.js';
	import Choice from '#lib/explain/Choice.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import MachineView from '#lib/explain/MachineView.svelte';
	import { choose, chosen, chosenNumber } from '#lib/explain/state.svelte.js';

	const arg = $derived(chosen(frameArguments, 'argument'));
	const source = $derived(frameProgram(arg.id));
	const states = $derived(statesOf(source));
	const at = $derived(Math.min(chosenNumber('step', 9999, 0), states.length - 1));
</script>

<Explainer id="stack-frame">
	<div class="mb-4"><Choice label="The call" options={frameArguments} value={arg.id} onchoose={(id) => choose({ argument: id, step: '0' })} /></div>
	<MachineView {source} {states} {at} registers={['rdi', 'rax', 'rsp', 'rbp', 'rbx']} stack labels={frameLabels()} />
</Explainer>
