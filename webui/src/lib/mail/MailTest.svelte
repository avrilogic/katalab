<script lang="ts">
	// Whether mails go out (docu/mail.md).
	import { toast } from 'svelte-sonner';
	import { errorText, mail } from '#lib/api.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import type { GetMailSettingsResponse } from '#lib/gen/katalab/v1/mail_pb.js';
	import { session } from '#lib/session.svelte.js';

	let settings = $state<GetMailSettingsResponse>();
	let to = $state(session.me?.email ?? '');
	let busy = $state(false);

	$effect(() => {
		mail.getMailSettings({}).then(
			(s) => (settings = s),
			(err) => toast.error(errorText(err))
		);
	});

	async function send(e: SubmitEvent) {
		e.preventDefault();
		busy = true;
		try {
			toast.success(`Test mail sent to ${(await mail.sendTestMail({ to })).to}`);
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = false;
		}
	}
</script>

<form class="mt-3 border-t pt-4" onsubmit={send}>
	<Label for="test-mail">Send a test mail to</Label>
	<div class="mt-2 flex flex-wrap gap-2">
		<Input id="test-mail" type="email" required class="w-auto min-w-64" bind:value={to} />
		<Button type="submit" variant="outline" disabled={busy}>Send</Button>
	</div>
	{#if settings}<p class="mt-2 text-sm text-muted-foreground">Through {settings.host}, from {settings.from}.</p>{/if}
</form>
