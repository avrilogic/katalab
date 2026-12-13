<script lang="ts">
	import { setMode, setTheme, theme, userPrefersMode } from 'mode-watcher';
	import Palette from '@lucide/svelte/icons/palette';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { buttonVariants } from '#lib/components/ui/button/index.js';
	import { defaultTheme, themes } from '#lib/themes.js';

	const modes = [
		{ id: 'light', name: 'Light' },
		{ id: 'dark', name: 'Dark' },
		{ id: 'system', name: 'Like the system' }
	] as const;
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger class={buttonVariants({ variant: 'ghost', size: 'icon-sm' })} aria-label="Appearance">
		<Palette />
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="w-44">
		<DropdownMenu.RadioGroup value={theme.current || defaultTheme} onValueChange={setTheme}>
			<DropdownMenu.Label>Theme</DropdownMenu.Label>
			{#each themes as t (t.id)}
				<DropdownMenu.RadioItem value={t.id}>{t.name}</DropdownMenu.RadioItem>
			{/each}
		</DropdownMenu.RadioGroup>
		<DropdownMenu.Separator />
		<DropdownMenu.RadioGroup
			value={userPrefersMode.current}
			onValueChange={(v) => setMode(v as (typeof modes)[number]['id'])}
		>
			<DropdownMenu.Label>Brightness</DropdownMenu.Label>
			{#each modes as m (m.id)}
				<DropdownMenu.RadioItem value={m.id}>{m.name}</DropdownMenu.RadioItem>
			{/each}
		</DropdownMenu.RadioGroup>
	</DropdownMenu.Content>
</DropdownMenu.Root>
