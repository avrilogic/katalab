<script lang="ts">
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';

	let {
		content = $bindable()
	}: {
		content: { title: string; text: string; webhookUrl: string };
	} = $props();
	const id = $props.id();
</script>

<div class="grid gap-2">
	<Label for="{id}-title">Title</Label>
	<Input id="{id}-title" required maxlength={120} bind:value={content.title} />
</div>
<div class="grid gap-2">
	<Label for="{id}-text">Text</Label>
	<Textarea id="{id}-text" rows={5} maxlength={4000} bind:value={content.text} />
</div>
<div class="grid gap-2">
	<Label for="{id}-url">Webhook address</Label>
	<Input id="{id}-url" type="url" required maxlength={500} placeholder="https://…" bind:value={content.webhookUrl} />
</div>
