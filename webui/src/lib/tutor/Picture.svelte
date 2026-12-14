<script lang="ts">
	// Draws what came as data. Every text of it is text to Svelte.
	import ArrowRight from '@lucide/svelte/icons/arrow-right';
	import BookOpen from '@lucide/svelte/icons/book-open';
	import Maximize from '@lucide/svelte/icons/maximize-2';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import type { TutorPicture } from '#lib/gen/katalab/v1/tutor_pb.js';
	import LivesPicture from './LivesPicture.svelte';
	import MemoryPicture from './MemoryPicture.svelte';
	import { safeLink } from './text.js';

	let { picture, onlines }: { picture: TutorPicture; onlines?: (first: number) => void } = $props();
	let large = $state(false);
</script>

{#snippet drawing(lines?: (first: number) => void)}
	{#if picture.kind.case === 'memory' && picture.kind.value.steps.length}
		<MemoryPicture memory={picture.kind.value} onlines={lines} />
	{:else if picture.kind.case === 'lives'}
		<LivesPicture lives={picture.kind.value} />
	{/if}
{/snippet}

{#if picture.kind.case === 'page'}
	{@const href = safeLink(picture.kind.value.href)}
	{#if href}
		<a {href} class="flex items-center gap-3 rounded-lg border bg-muted/50 px-3 py-3 text-sm hover:bg-accent" data-testid="picture-page">
			<BookOpen class="size-4 shrink-0" />
			<span class="mr-auto"
				><span class="text-muted-foreground">See it step by step:</span> <span class="font-semibold">{picture.title}</span></span
			>
			<ArrowRight class="size-4 shrink-0" />
		</a>
	{/if}
{:else if picture.kind.case}
	<figure class="rounded-lg border p-3" data-testid="picture">
		<figcaption class="mb-2 flex items-center gap-2 text-sm font-semibold">
			<span class="mr-auto min-w-0 wrap-break-word">{picture.title}</span>
			<Button size="icon-sm" variant="ghost" onclick={() => (large = true)} aria-label="Show it large" title="Show it large"
				><Maximize /></Button
			>
		</figcaption>
		{@render drawing(onlines)}
	</figure>
	<Dialog.Root bind:open={large}>
		<Dialog.Content class="max-h-[92vh] overflow-y-auto sm:max-w-3xl">
			<Dialog.Header>
				<Dialog.Title>{picture.title}</Dialog.Title>
				<Dialog.Description class="sr-only">The picture of the tutor, large</Dialog.Description>
			</Dialog.Header>
			<div>{@render drawing()}</div>
		</Dialog.Content>
	</Dialog.Root>
{/if}
