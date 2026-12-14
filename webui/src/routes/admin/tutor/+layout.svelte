<script lang="ts">
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { setup } from '#lib/admin/setup.svelte.js';

	let { children } = $props();
</script>

{#if setup.error}
	<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{setup.error}</Alert.Description></Alert.Root>
{/if}
{#if setup.data?.settings}{@render children()}{/if}
