<script lang="ts">
	import Art from './Art.svelte';
	import { explainers, hrefOf } from './explainers.js';

	let { heading = 'h3', most = explainers.length }: { heading?: 'h2' | 'h3'; most?: number } = $props();
</script>

<ul class="grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
	{#each explainers.slice(0, most) as e (e.id)}
		<li>
			<a href={hrefOf(e)} class="surface group block h-full overflow-hidden transition-colors hover:border-ring">
				<Art id={e.id} />
				<div class="p-5">
					<svelte:element this={heading} class="text-lg leading-snug font-semibold group-hover:underline">{e.question}</svelte:element>
					<p class="mt-1 text-muted-foreground">{e.summary}</p>
				</div>
			</a>
		</li>
	{/each}
</ul>
