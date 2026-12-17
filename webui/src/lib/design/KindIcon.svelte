<script lang="ts">
	import Archive from '@lucide/svelte/icons/archive';
	import Cloud from '@lucide/svelte/icons/cloud';
	import Cog from '@lucide/svelte/icons/cog';
	import Database from '@lucide/svelte/icons/database';
	import Globe from '@lucide/svelte/icons/globe';
	import Monitor from '@lucide/svelte/icons/monitor-smartphone';
	import Rows from '@lucide/svelte/icons/rows-3';
	import Search from '@lucide/svelte/icons/search';
	import Server from '@lucide/svelte/icons/server';
	import Signpost from '@lucide/svelte/icons/signpost';
	import Split from '@lucide/svelte/icons/split';
	import Zap from '@lucide/svelte/icons/zap';
	import type { Component } from 'svelte';

	// The icon of a kind of box; inside an SVG it takes x, y and size.
	let { kind, ...rest }: { kind: string; x?: number; y?: number; size?: number; class?: string } = $props();
	const icons: Record<string, Component<Record<string, unknown>>> = {
		client: Monitor,
		dns: Signpost,
		cdn: Globe,
		load_balancer: Split,
		service: Server,
		cache: Zap,
		database: Database,
		queue: Rows,
		object_storage: Archive,
		worker: Cog,
		search_index: Search,
		external: Cloud
	};
	const Icon = $derived(icons[kind] ?? Server);
</script>

<Icon {...rest} aria-hidden="true" />
