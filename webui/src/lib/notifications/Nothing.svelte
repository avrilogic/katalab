<script lang="ts">
	import BellIcon from '@lucide/svelte/icons/bell';
	import * as Empty from '#lib/components/ui/empty/index.js';

	let { title = 'Nothing new', text = 'When something happens, it stands here, and what is urgent also comes by mail.' }: { title?: string; text?: string } =
		$props();
</script>

<Empty.Root>
	<Empty.Header>
		<Empty.Media variant="icon"><BellIcon /></Empty.Media>
		<Empty.Title>{title}</Empty.Title>
		<Empty.Description>{text}</Empty.Description>
	</Empty.Header>
</Empty.Root>
