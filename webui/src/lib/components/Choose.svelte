<script lang="ts">
	// One out of a few, with the select of shadcn-svelte. Never a native one.
	import * as Select from '#lib/components/ui/select/index.js';
	import { cn } from '#lib/utils.js';

	let {
		value = $bindable(),
		options,
		placeholder = 'Choose',
		class: className,
		...rest
	}: {
		value: string;
		options: readonly (readonly [value: string, name: string])[];
		/** While nothing is chosen. */
		placeholder?: string;
		id?: string;
		disabled?: boolean;
		size?: 'sm' | 'default';
		class?: string;
		'aria-label'?: string;
	} = $props();
	const name = $derived(options.find(([v]) => v === value)?.[1]);
</script>

<Select.Root type="single" bind:value items={options.map(([value, label]) => ({ value, label }))}>
	<!-- A long name is cut off, it does not widen the page. -->
	<Select.Trigger class={cn('max-w-full min-w-0', className)} {...rest}><span class="truncate">{name ?? placeholder}</span></Select.Trigger>
	<Select.Content>
		{#each options as [v, label] (v)}<Select.Item value={v} {label}>{label}</Select.Item>{/each}
	</Select.Content>
</Select.Root>
