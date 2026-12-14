<script lang="ts">
	import { setup } from '#lib/admin/setup.svelte.js';
	import ModelSettings from '#lib/tutor/ModelSettings.svelte';
</script>

<svelte:head><title>Models · Tutor · KataLab</title></svelte:head>

<h1 class="mb-4 text-3xl font-semibold">Models</h1>
<ModelSettings data={setup.data!} reload={setup.load} />
