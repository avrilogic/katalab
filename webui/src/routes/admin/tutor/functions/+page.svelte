<script lang="ts">
	import { setup } from '#lib/admin/setup.svelte.js';
	import FunctionSettings from '#lib/tutor/FunctionSettings.svelte';
</script>

<svelte:head><title>Functions · Tutor · KataLab</title></svelte:head>

<h1 class="mb-4 text-3xl font-semibold">Functions</h1>
<FunctionSettings data={setup.data!} reload={setup.load} />
