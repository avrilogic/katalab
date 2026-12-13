<script lang="ts">
	import type { Snippet } from 'svelte';
	import * as Card from '#lib/components/ui/card/index.js';
	import Legal from './Legal.svelte';

	// The frame of the pages around signing in.
	let { title, description, children }: { title: string; description?: string; children: Snippet } = $props();
</script>

<svelte:head><title>{title} · KataLab</title></svelte:head>

<main class="flex min-h-screen flex-col items-center justify-center gap-4 p-4">
	<a href="/" class="text-lg font-semibold tracking-tight">KataLab</a>
	<Card.Root class="w-full max-w-sm">
		<Card.Header>
			<Card.Title class="text-xl"><h1>{title}</h1></Card.Title>
			{#if description}<Card.Description>{description}</Card.Description>{/if}
		</Card.Header>
		<Card.Content>{@render children()}</Card.Content>
	</Card.Root>
	<Legal />
</main>
