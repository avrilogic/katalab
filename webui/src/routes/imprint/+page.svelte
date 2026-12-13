<script lang="ts">
	import Markdown from '#lib/learn/Markdown.svelte';
	import { session } from '#lib/session.svelte.js';
</script>

<svelte:head><title>Imprint · KataLab</title></svelte:head>

<h1 class="mb-4 text-3xl font-semibold">Imprint</h1>
<div class="surface max-w-3xl p-5 sm:p-8">
	<Markdown text={session.site?.imprint || 'The operator has not provided this text.'} />
</div>
