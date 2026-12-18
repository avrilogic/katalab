<script lang="ts">
	// A fraction of numbers that the page computes; a formula that is known
	// beforehand goes into Formula.svelte.
	let { top, bottom }: { top: string; bottom: string } = $props();
</script>

<span class="inline-grid justify-items-center align-middle leading-tight" role="img" aria-label="{top} divided by {bottom}"
	><span class="px-1" aria-hidden="true">{top}</span><span class="w-full border-t border-current px-1 text-center" aria-hidden="true">{bottom}</span></span
>
