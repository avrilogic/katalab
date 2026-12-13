<script lang="ts">
	import { goto } from '$app/navigation';
	import Plus from '@lucide/svelte/icons/plus';
	import { toast } from 'svelte-sonner';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as Empty from '#lib/components/ui/empty/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import * as Table from '#lib/components/ui/table/index.js';
	import { errorText, notices } from '#lib/api.js';
	import { when } from '#lib/format.js';
	import { NoticeState, type NoticeSummary } from '#lib/gen/katalab/v1/notice_pb.js';
	import NoticeFields from '#lib/notice/NoticeFields.svelte';
	import { look, states } from '#lib/notice/notice.js';

	let filter = $state(String(NoticeState.UNSPECIFIED));
	let rows = $state<NoticeSummary[]>([]);
	let next = $state('');
	let loaded = $state(false);
	let error = $state('');

	async function load(state: string, pageToken: string) {
		try {
			const page = await notices.listNotices({ state: Number(state), pageToken });
			if (state !== filter) return; // an answer to an older question
			rows = pageToken ? [...rows, ...page.notices] : page.notices;
			next = page.nextPageToken;
			error = '';
			loaded = true;
		} catch (err) {
			error = errorText(err);
		}
	}
	$effect(() => {
		load(filter, '');
	});

	const empty = { title: '', text: '', webhookUrl: '' };
	let writing = $state(false);
	let content = $state({ ...empty });
	let busy = $state(false);

	async function create(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		try {
			const { notice } = await notices.createNotice(content);
			writing = false;
			content = { ...empty };
			await goto(`/notices/${notice!.id}`);
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = false;
		}
	}
</script>

<svelte:head><title>Notices · katalab</title></svelte:head>

<div class="mb-4 flex flex-wrap items-center gap-3">
	<h1 class="mr-auto text-xl font-semibold tracking-tight">Notices</h1>
	<Select.Root type="single" bind:value={filter}>
		<Select.Trigger class="w-40" aria-label="State">
			{Number(filter) ? look(Number(filter)).label : 'Every state'}
		</Select.Trigger>
		<Select.Content>
			<Select.Item value={String(NoticeState.UNSPECIFIED)}>Every state</Select.Item>
			{#each states as s (s)}
				<Select.Item value={String(s)}>{look(s).label}</Select.Item>
			{/each}
		</Select.Content>
	</Select.Root>
	<Button onclick={() => (writing = true)}><Plus /> New notice</Button>
</div>

{#if error}
	<Alert.Root variant="destructive" class="mb-4"><Alert.Description>{error}</Alert.Description></Alert.Root>
{/if}

{#if rows.length}
	<div class="overflow-hidden rounded-lg border bg-card">
		<Table.Root>
			<Table.Header>
				<Table.Row>
					<Table.Head>Title</Table.Head>
					<Table.Head class="w-32">State</Table.Head>
					<Table.Head class="hidden w-48 sm:table-cell">Changed</Table.Head>
				</Table.Row>
			</Table.Header>
			<Table.Body>
				{#each rows as n (n.id)}
					<Table.Row>
						<Table.Cell class="max-w-0 truncate font-medium">
							<a class="hover:underline" href="/notices/{n.id}">{n.title}</a>
						</Table.Cell>
						<Table.Cell><Badge variant="outline" class={look(n.state).class}>{look(n.state).label}</Badge></Table.Cell>
						<Table.Cell class="hidden text-muted-foreground sm:table-cell">{when(n.updatedAt)}</Table.Cell>
					</Table.Row>
				{/each}
			</Table.Body>
		</Table.Root>
	</div>
	{#if next}
		<div class="mt-4 text-center"><Button variant="outline" onclick={() => load(filter, next)}>Show more</Button></div>
	{/if}
{:else if loaded}
	<Empty.Root class="border">
		<Empty.Header>
			<Empty.Title>{Number(filter) ? 'No notice in this state' : 'No notices yet'}</Empty.Title>
			<Empty.Description>A notice is written, approved and then posted to a webhook.</Empty.Description>
		</Empty.Header>
	</Empty.Root>
{/if}

<Dialog.Root bind:open={writing}>
	<Dialog.Content>
		<form class="grid gap-4" onsubmit={create}>
			<Dialog.Header>
				<Dialog.Title>New notice</Dialog.Title>
				<Dialog.Description>It stays a draft until you approve it.</Dialog.Description>
			</Dialog.Header>
			<NoticeFields bind:content />
			<Dialog.Footer>
				<Button type="submit" disabled={busy}>Save draft</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
