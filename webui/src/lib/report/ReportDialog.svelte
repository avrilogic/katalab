<script lang="ts">
	import { page } from '$app/state';
	import { errorText, reports } from '#lib/api.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { ReportKind } from '#lib/gen/katalab/v1/report_pb.js';
	import { session } from '#lib/session.svelte.js';
	import { canCapture, capture, shrink } from './image.js';
	import { reporting } from './report.svelte.js';

	// A report to the operator (docu/reports.md). What goes along is written in
	// the dialog, word for word, and goes only with the box ticked.
	const kinds = [
		{ kind: ReportKind.BUG, name: 'Bug', ask: 'What did you do, what happened, and what did you expect?' },
		{ kind: ReportKind.IDEA, name: 'Idea', ask: 'What would you like to have, and what for?' },
		{ kind: ReportKind.QUESTION, name: 'Question', ask: 'What would you like to know?' }
	];

	let kind = $state(ReportKind.BUG);
	let title = $state('');
	let text = $state('');
	let contact = $state('');
	let withDetails = $state(true);
	let image = $state.raw<Blob>();
	let preview = $state('');
	let problem = $state('');
	let busy = $state(false);
	let capturing = $state(false);
	/** The number of the report that has been sent. */
	let sent = $state<number>();
	let files = $state<HTMLInputElement | null>(null);

	// A retry of the same report keeps its id, so that it arrives once.
	let requestId = '';
	let tried = '';

	const exerciseId = $derived(page.route.id === '/[course]/[...exercise]' ? `${page.params.course}/${page.params.exercise}` : '');
	const details = $derived({
		page: (page.url.pathname + page.url.search).slice(0, 500),
		exerciseId,
		lastResult: exerciseId ? reporting.lastResult : '',
		browser: navigator.userAgent.slice(0, 500)
	});
	const shown = $derived(
		[
			{ name: 'Page', value: details.page },
			{ name: 'Exercise', value: details.exerciseId },
			{ name: 'Last result', value: details.lastResult },
			{ name: 'Browser', value: details.browser }
		].filter((d) => d.value)
	);

	function show(blob: Blob | undefined) {
		if (preview) URL.revokeObjectURL(preview);
		image = blob;
		preview = blob ? URL.createObjectURL(blob) : '';
	}

	async function take(source: Blob | null | undefined) {
		problem = '';
		if (!source) return;
		try {
			show(await shrink(source));
		} catch {
			problem = 'This file cannot be used as a screenshot. Choose a PNG, JPEG or WebP image.';
		}
	}

	async function shoot() {
		capturing = true;
		problem = '';
		try {
			// The dialog steps aside first, or it would be all there is to see.
			await new Promise((done) => setTimeout(done, 250));
			await take(await capture());
		} catch {
			problem = 'The screenshot did not work. You can choose an image instead.';
		} finally {
			capturing = false;
		}
	}

	function paste(e: ClipboardEvent) {
		const file = [...(e.clipboardData?.files ?? [])].find((f) => f.type.startsWith('image/'));
		if (!file) return;
		e.preventDefault();
		void take(file);
	}

	async function send(e: SubmitEvent) {
		e.preventDefault();
		if (busy) return;
		busy = true;
		problem = '';
		try {
			const report = { kind, title, text, contact: session.me ? '' : contact, details: withDetails ? details : undefined };
			const same = JSON.stringify([report, preview]);
			if (same !== tried) requestId = crypto.randomUUID();
			tried = same;
			const screenshot = image && new Uint8Array(await image.arrayBuffer());
			sent = (await reports.submitReport({ ...report, requestId, screenshot })).number;
			title = text = '';
			show(undefined);
		} catch (err) {
			problem = errorText(err);
		} finally {
			busy = false;
		}
	}
</script>

<Dialog.Root
	bind:open={
		() => reporting.open && !capturing,
		(open) => {
			if (!capturing) reporting.open = open;
		}
	}
	onOpenChangeComplete={(open) => {
		// The next one starts afresh; what was typed and not sent stays.
		if (!open && !capturing) sent = undefined;
	}}
>
	<Dialog.Content class="max-h-[90dvh] overflow-y-auto sm:max-w-lg" data-testid="report">
		<Dialog.Header>
			<Dialog.Title>{sent === undefined ? 'Report a problem' : 'Thank you'}</Dialog.Title>
			<Dialog.Description>
				{sent === undefined
					? 'Something is broken, missing or unclear? This goes to the person who runs KataLab.'
					: `Your report has the number #${sent}.`}
			</Dialog.Description>
		</Dialog.Header>

		{#if sent !== undefined}
			{#if session.me}<p>If there is an answer, it stands at the bell{session.site?.mail ? `, and comes by mail to ${session.me.email}` : ''}.</p>{/if}
			<Dialog.Footer><Button onclick={() => (reporting.open = false)}>Close</Button></Dialog.Footer>
		{:else}
			<form class="grid min-w-0 gap-4" onsubmit={send} onpaste={paste}>
				<div class="flex flex-wrap gap-2" role="group" aria-label="What is it?">
					{#each kinds as k (k.kind)}
						<Button type="button" size="sm" variant={kind === k.kind ? 'default' : 'outline'} aria-pressed={kind === k.kind} onclick={() => (kind = k.kind)}
							>{k.name}</Button
						>
					{/each}
				</div>
				<div class="grid gap-2">
					<Label for="report-title">In one line</Label>
					<Input id="report-title" bind:value={title} required maxlength={200} />
				</div>
				<div class="grid gap-2">
					<Label for="report-text">Description</Label>
					<Textarea id="report-text" class="max-h-60" rows={5} bind:value={text} required maxlength={10_000} placeholder={kinds.find((k) => k.kind === kind)?.ask} />
				</div>
				{#if !session.me}
					<div class="grid gap-2">
						<Label for="report-contact">How to reach you, if you want an answer (optional)</Label>
						<Input id="report-contact" bind:value={contact} maxlength={200} />
					</div>
				{/if}

				<div class="grid gap-2">
					{#if preview}
						<img src={preview} alt="What you send along" class="max-h-40 w-fit max-w-full rounded-md border object-contain" />
						<Button type="button" size="sm" variant="outline" class="w-fit" onclick={() => show(undefined)}>Remove the screenshot</Button>
					{:else}
						<div class="flex flex-wrap items-center gap-2">
							{#if canCapture()}<Button type="button" size="sm" variant="outline" onclick={shoot}>Take a screenshot</Button>{/if}
							<Button type="button" size="sm" variant="outline" onclick={() => files?.click()}>Choose an image</Button>
							<span class="text-xs text-muted-foreground">Optional. Check that nothing private is on it.</span>
						</div>
					{/if}
					<input
						bind:this={files}
						type="file"
						accept="image/png,image/jpeg,image/webp"
						hidden
						onchange={(e) => {
							void take(e.currentTarget.files?.[0]);
							e.currentTarget.value = '';
						}}
					/>
				</div>

				<div class="grid gap-2 rounded-lg bg-muted p-3">
					<div class="flex items-center gap-2">
						<Checkbox id="report-details" bind:checked={withDetails} />
						<Label for="report-details">Send this along</Label>
					</div>
					<dl class={['grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 text-xs', !withDetails && 'line-through']} data-testid="details">
						{#each shown as d (d.name)}
							<dt>{d.name}</dt>
							<dd class="min-w-0 break-words">{d.value}</dd>
						{/each}
					</dl>
				</div>

				{#if problem}<p class="text-destructive" role="alert">{problem}</p>{/if}
				<Dialog.Footer>
					<Button type="button" variant="outline" onclick={() => (reporting.open = false)}>Cancel</Button>
					<Button type="submit" disabled={busy || !title.trim() || !text.trim()}>{busy ? 'Sending…' : 'Send'}</Button>
				</Dialog.Footer>
			</form>
		{/if}
	</Dialog.Content>
</Dialog.Root>
