<script lang="ts">
	import { compareLeft, compareProgram, compareRight, jumps, statesOf } from '#lib/explain/asm-explainers.js';
	import Choice from '#lib/explain/Choice.svelte';
	import Explainer from '#lib/explain/Explainer.svelte';
	import MachineView from '#lib/explain/MachineView.svelte';
	import { choose, chosen, chosenNumber } from '#lib/explain/state.svelte.js';

	const a = $derived(chosen(compareLeft, 'a', '-1'));
	const b = $derived(chosen(compareRight, 'b', '1'));
	const source = $derived(compareProgram(a.value, b.value));
	const states = $derived(statesOf(source));
	const at = $derived(Math.min(chosenNumber('step', 9999, 0), states.length - 1));
</script>

<Explainer id="flags">
	<div class="mb-4 flex flex-wrap gap-4">
		<Choice label="rax" options={compareLeft} value={a.id} onchoose={(id) => choose({ a: id, step: '9' })} />
		<Choice label="rbx" options={compareRight} value={b.id} onchoose={(id) => choose({ b: id, step: '9' })} />
	</div>
	<MachineView {source} {states} {at} registers={['rax', 'rbx']} flags>
		{#snippet extra(s)}
			<table class="w-full text-sm" data-testid="jumps">
				<thead class="text-left text-muted-foreground"><tr><th class="py-1 font-medium">Jump</th><th class="font-medium">Reads</th><th class="font-medium">After this cmp</th></tr></thead>
				<tbody>
					{#each jumps as j (j.name)}
						{@const yes = at === states.length - 1 && j.test(s.flags)}
						<tr class="border-t" data-jump={j.name} data-taken={yes}>
							<td class="py-1 font-mono font-semibold">{j.name}<span class="ml-2 font-sans font-normal text-muted-foreground">{j.means}</span></td>
							<td class="font-mono">{j.reads}</td>
							<td>{at < states.length - 1 ? '…' : yes ? 'jumps' : 'goes on'}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		{/snippet}
	</MachineView>
</Explainer>
