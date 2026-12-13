<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { toast } from 'svelte-sonner';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import * as AlertDialog from '#lib/components/ui/alert-dialog/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button, buttonVariants } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { errorText, isStale, notices } from '#lib/api.js';
	import { when } from '#lib/format.js';
	import { NoticeState, type Notice } from '#lib/gen/katalab/v1/notice_pb.js';
	import NoticeFields from '#lib/notice/NoticeFields.svelte';
	import { actions, look } from '#lib/notice/notice.js';

	const id = $derived(page.params.id!);
	let notice = $state<Notice>();
	let content = $state({ title: '', text: '', webhookUrl: '' });
	let error = $state('');
	let busy = $state('');

	const can = $derived(notice ? actions(notice) : undefined);
	const changed = $derived(
		!!notice &&
			(content.title !== notice.title || content.text !== notice.text || content.webhookUrl !== notice.webhookUrl)
	);

	function show(n: Notice | undefined) {
		if (!n) return;
		notice = n;
		content = { title: n.title, text: n.text, webhookUrl: n.webhookUrl };
	}

	async function load(id: string) {
		error = '';
		try {
			show((await notices.getNotice({ id })).notice);
		} catch (err) {
			notice = undefined;
			error = errorText(err);
		}
	}
	$effect(() => {
		load(id);
	});

	/** Runs one action and shows the notice it returns. */
	async function act(name: string, call: (ref: { id: string; version: bigint }) => Promise<{ notice?: Notice }>) {
		busy = name;
		try {
			show((await call({ id: notice!.id, version: notice!.version })).notice);
			return true;
		} catch (err) {
			toast.error(errorText(err));
			// Show what is there now, unless that would throw away typed text.
			if (isStale(err) && !changed) await load(id);
			return false;
		} finally {
			busy = '';
		}
	}

	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (await act('save', (ref) => notices.editNotice({ ...ref, ...content }))) toast.success('Saved');
	}

	async function send() {
		if (!(await act('send', (ref) => notices.sendNotice(ref)))) return;
		if (notice?.state === NoticeState.DELIVERED) toast.success('Delivered');
		else toast.error(notice?.lastError || 'Not delivered');
	}

	async function remove() {
		busy = 'remove';
		try {
			await notices.deleteNotice({ id: notice!.id, version: notice!.version });
			await goto('/');
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = '';
		}
	}
</script>

<svelte:head><title>{notice?.title ?? 'Notice'} · katalab</title></svelte:head>

<p class="mb-3 text-sm"><a class="text-muted-foreground hover:underline" href="/">← Notices</a></p>

{#if error}
	<Alert.Root variant="destructive"><Alert.Description>{error}</Alert.Description></Alert.Root>
{:else if notice && can}
	<Card.Root>
		<Card.Header>
			<Card.Title class="text-lg break-words"><h1>{notice.title}</h1></Card.Title>
			<Card.Description>
				Written {when(notice.createdAt)}{#if notice.deliveredAt}, delivered {when(notice.deliveredAt)}{/if}
			</Card.Description>
			<Card.Action>
				<Badge variant="outline" class={look(notice.state).class}>{look(notice.state).label}</Badge>
			</Card.Action>
		</Card.Header>
		<Card.Content class="grid gap-4">
			{#if notice.stalled}
				<Alert.Root>
					<Alert.Title>This delivery was cut off</Alert.Title>
					<Alert.Description>
						The service stopped while sending, so it is unknown whether the notice arrived. Check the receiver before
						you send it again.
					</Alert.Description>
				</Alert.Root>
			{:else if notice.state === NoticeState.FAILED}
				<Alert.Root variant="destructive">
					<Alert.Title>Not delivered (attempt {notice.attempts})</Alert.Title>
					<Alert.Description>{notice.lastError}</Alert.Description>
				</Alert.Root>
			{/if}
			{#if can.edit}
				<form id="edit" class="grid gap-4" onsubmit={save}><NoticeFields bind:content /></form>
			{:else}
				<p class="whitespace-pre-wrap">{notice.text || '(no text)'}</p>
				<p class="text-sm break-all text-muted-foreground">{notice.webhookUrl}</p>
			{/if}
		</Card.Content>
		<Card.Footer class="flex flex-wrap gap-2">
			{#if can.edit}
				<Button type="submit" form="edit" variant="outline" disabled={!!busy || !changed}>Save</Button>
			{/if}
			{#if can.approve}
				<Button disabled={!!busy || changed} onclick={() => act('approve', (ref) => notices.approveNotice(ref))}>
					Approve
				</Button>
			{/if}
			{#if can.send}
				<Button disabled={!!busy} onclick={send}>
					{#if busy === 'send'}<Spinner /> Sending…{:else}{notice.attempts ? 'Send again' : 'Send'}{/if}
				</Button>
			{/if}
			{#if can.remove}
				<AlertDialog.Root>
					<AlertDialog.Trigger class={buttonVariants({ variant: 'ghost', class: 'ml-auto text-destructive' })}>
						Delete
					</AlertDialog.Trigger>
					<AlertDialog.Content>
						<AlertDialog.Header>
							<AlertDialog.Title>Delete this notice?</AlertDialog.Title>
							<AlertDialog.Description>It cannot be brought back.</AlertDialog.Description>
						</AlertDialog.Header>
						<AlertDialog.Footer>
							<AlertDialog.Cancel>Keep it</AlertDialog.Cancel>
							<AlertDialog.Action variant="destructive" onclick={remove}>Delete</AlertDialog.Action>
						</AlertDialog.Footer>
					</AlertDialog.Content>
				</AlertDialog.Root>
			{/if}
		</Card.Footer>
	</Card.Root>
{/if}
