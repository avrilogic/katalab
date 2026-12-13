<script lang="ts">
	import { mode, setMode, userPrefersMode } from 'mode-watcher';
	import Moon from '@lucide/svelte/icons/moon';
	import Sun from '@lucide/svelte/icons/sun';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { buttonVariants } from '#lib/components/ui/button/index.js';

	const modes = [
		{ id: 'light', name: 'Light' },
		{ id: 'dark', name: 'Dark' },
		{ id: 'system', name: 'Like the system' }
	] as const;
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger class={buttonVariants({ variant: 'ghost', size: 'icon-sm' })} aria-label="Appearance">
		{#if mode.current === 'dark'}<Moon />{:else}<Sun />{/if}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-44">
		<DropdownMenu.RadioGroup
			value={userPrefersMode.current}
			onValueChange={(v) => setMode(v as (typeof modes)[number]['id'])}
		>
			{#each modes as m (m.id)}
				<DropdownMenu.RadioItem value={m.id}>{m.name}</DropdownMenu.RadioItem>
			{/each}
		</DropdownMenu.RadioGroup>
	</DropdownMenu.Content>
</DropdownMenu.Root>
