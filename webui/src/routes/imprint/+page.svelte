<script lang="ts">
	import Markdown from '#lib/learn/Markdown.svelte';
	import { session } from '#lib/session.svelte.js';
</script>

<svelte:head><title>Imprint · KataLab</title></svelte:head>

<h1 class="mb-4 text-xl font-semibold tracking-tight">Imprint</h1>
<div class="max-w-2xl">
	<Markdown text={session.site?.imprint || 'The operator has not provided this text.'} />
</div>
