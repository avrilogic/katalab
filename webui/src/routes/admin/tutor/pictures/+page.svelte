<script lang="ts">
	import { setup } from '#lib/admin/setup.svelte.js';
	import PictureSettings from '#lib/tutor/PictureSettings.svelte';
</script>

<svelte:head><title>Pictures · Tutor · KataLab</title></svelte:head>

<h1 class="mb-4 text-3xl font-semibold">Pictures</h1>
<PictureSettings data={setup.data!} reload={setup.load} />
