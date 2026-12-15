<script lang="ts">
	import type { Snippet } from 'svelte';
	import * as Card from '#lib/components/ui/card/index.js';
	import Silk from '#lib/silk/Silk.svelte';
	import Legal from './Legal.svelte';

	// The frame of the pages around signing in.
	let { title, description, children }: { title: string; description?: string; children: Snippet } = $props();
</script>

<svelte:head><title>{title} · KataLab</title></svelte:head>

<Silk class="fixed inset-x-0 top-1/4 -z-10 h-[60vh] w-full" />
<main class="flex min-h-screen flex-col items-center justify-center gap-4 p-4">
	<a href="/" class="flex items-center gap-2 rounded-lg bg-background px-3 py-1 text-xl font-semibold"><img src="/mark.svg" alt="" class="size-7" />KataLab</a>
	<Card.Root class="w-full max-w-sm">
		<Card.Header>
			<Card.Title class="text-2xl font-semibold"><h1>{title}</h1></Card.Title>
			{#if description}<Card.Description>{description}</Card.Description>{/if}
		</Card.Header>
		<Card.Content>{@render children()}</Card.Content>
	</Card.Root>
	<Legal class="rounded-lg bg-background px-3 py-1" />
</main>
