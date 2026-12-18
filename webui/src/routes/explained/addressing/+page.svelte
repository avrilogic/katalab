<script lang="ts">
	import { addressProgram, ARRAY, forms, indexes, statesOf } from '#lib/explain/asm-explainers.js';
	import Choice from '#lib/explain/Choice.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import MachineView from '#lib/explain/MachineView.svelte';
	import { choose, chosen, chosenNumber } from '#lib/explain/state.svelte.js';

	const form = $derived(chosen(forms, 'form'));
	const index = $derived(chosen(indexes, 'index', '1'));
	const source = $derived(addressProgram(index.id, form));
	const states = $derived(statesOf(source, { rdi: ARRAY }));
	const at = $derived(Math.min(chosenNumber('step', 9999, 0), states.length - 1));
	const marked = $derived(at >= 6 ? states[at]!.regs.rdx : undefined);
</script>

<Explainer id="addressing">
	<div class="mb-4 flex flex-wrap gap-4">
		<Choice label="What is read" options={forms} value={form.id} onchoose={(id) => choose({ form: id, step: '0' })} />
		<Choice label="Index in rcx" options={indexes} value={index.id} onchoose={(id) => choose({ index: id, step: '0' })} />
	</div>
	<MachineView {source} {states} {at} registers={['rdi', 'rcx', 'rdx', 'rax']} memory={{ from: ARRAY, words: form.size === 4 ? 8 : 4, size: form.size, marked }} />
</Explainer>
