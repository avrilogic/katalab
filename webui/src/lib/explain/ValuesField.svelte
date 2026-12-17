<script lang="ts">
	import { Input } from '#lib/components/ui/input/index.js';

	// A list of numbers the learner types. Only a valid list is handed on; the
	// field keeps what was typed and says what is wrong.
	let {
		label,
		value,
		parse,
		onvalid,
		hint,
		class: className = ''
	}: { label: string; value: string; parse: (text: string) => unknown; onvalid: (text: string) => void; hint: string; class?: string } = $props();
	const id = $props.id();
	let text = $state('');
	let typing = $state(false);
	$effect(() => {
		if (!typing) text = value;
	});
	const ok = $derived(parse(text) !== undefined);
</script>

<div class="grid gap-1.5 {className}">
	<label for={id} class="text-sm text-muted-foreground">{label}</label>
	<Input
		{id}
		bind:value={text}
		aria-invalid={!ok}
		aria-describedby="{id}-hint"
		class="font-mono"
		oninput={() => {
			typing = true;
			if (parse(text) !== undefined) onvalid(text.trim());
		}}
		onblur={() => (typing = false)}
	/>
	<p id="{id}-hint" class="text-xs {ok ? 'text-muted-foreground' : 'text-destructive'}">{hint}</p>
</div>
