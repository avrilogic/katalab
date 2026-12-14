<script lang="ts">
	// The catalogue: what has helped learners, and what an admin makes of it.
	import Plus from '@lucide/svelte/icons/plus';
	import { toast } from 'svelte-sonner';
	import { errorText, tutorAdmin } from '#lib/api.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { NativeSelect, NativeSelectOption } from '#lib/components/ui/native-select/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import type { GetTutorAdminResponse, TutorSavedPicture } from '#lib/gen/katalab/v1/tutor_pb.js';
	import Picture from './Picture.svelte';

	let { data, reload }: { data: GetTutorAdminResponse; reload: () => Promise<void> } = $props();

	const groups = $derived([
		{ title: 'Waiting for you', list: data.pictures.filter((p) => !p.published), none: 'Nothing waits. Pictures come here when a learner says that they helped.' },
		{ title: 'Published', list: data.pictures.filter((p) => p.published), none: 'Nothing yet, apart from the pictures that come with KataLab.' }
	]);

	let busy = $state(false);
	async function act(what: () => Promise<unknown>, done: string): Promise<boolean> {
		busy = true;
		try {
			await what();
			await reload();
			toast.success(done);
			return true;
		} catch (err) {
			toast.error(errorText(err));
			return false;
		} finally {
			busy = false;
		}
	}
	const publish = (p: TutorSavedPicture, published: boolean) =>
		act(
			() => tutorAdmin.saveTutorPicture({ id: p.id, about: p.about, language: p.language, data: p.data, published }),
			published ? 'Published' : 'Taken back'
		);

	const example = JSON.stringify(
		{
			kind: 'flow',
			title: 'When does the loop end?',
			nodes: [
				{ id: 'test', text: 'i < 3?', choice: true },
				{ id: 'body', text: 'print i' },
				{ id: 'end', text: 'go on' }
			],
			edges: [
				{ from: 'test', to: 'body', text: 'yes' },
				{ from: 'body', to: 'test' },
				{ from: 'test', to: 'end', text: 'no' }
			]
		},
		null,
		2
	);
	let form = $state<{ id: string; about: string; language: string; data: string; published: boolean }>();
	const edit = (p?: TutorSavedPicture) =>
		(form = p
			? { id: p.id, about: p.about, language: p.language, data: p.data, published: p.published }
			: { id: '', about: '', language: '', data: example, published: false });
	async function save(e: SubmitEvent) {
		e.preventDefault();
		if (await act(() => tutorAdmin.saveTutorPicture({ ...form! }), 'Saved')) form = undefined;
	}
</script>

<div class="mb-4 flex items-center gap-4">
	<p class="mr-auto text-sm text-muted-foreground">
		The tutor takes a published picture instead of making a new one. It chooses by the line that says when the picture fits.
	</p>
	<Button onclick={() => edit()}><Plus /> New picture</Button>
</div>

{#each groups as g (g.title)}
	<h2 class="mt-6 mb-3 text-xl font-semibold">{g.title}</h2>
	{#if !g.list.length}<p class="surface p-5 text-sm text-muted-foreground">{g.none}</p>{/if}
	<div class="grid items-start gap-4 lg:grid-cols-2">
		{#each g.list as p (p.id)}
			<article class="surface grid min-w-0 gap-3 p-4" aria-label={p.about}>
				<div class="flex flex-wrap items-center gap-2 text-sm">
					<p class="mr-auto font-medium wrap-anywhere">{p.about}</p>
					{#if p.language}<Badge variant="secondary">{p.language === 'c' ? 'C' : 'Rust'}</Badge>{/if}
					{#if p.published}<Badge variant="secondary">shown {p.shown}×</Badge>{/if}
				</div>
				{#if p.picture}<div class="rounded-lg bg-card"><Picture picture={p.picture} /></div>{/if}
				<div class="flex flex-wrap items-center gap-2">
					<Button size="sm" disabled={busy} variant={p.published ? 'outline' : 'default'} onclick={() => publish(p, !p.published)}
						>{p.published ? 'Take back' : 'Publish'}</Button
					>
					<Button size="sm" variant="outline" disabled={busy} onclick={() => edit(p)}>Edit</Button>
					<Button size="sm" variant="ghost" disabled={busy} onclick={() => act(() => tutorAdmin.deleteTutorPicture({ id: p.id }), 'Discarded')}
						>Discard</Button
					>
					{#if p.exerciseId}
						<a class="ml-auto text-xs text-muted-foreground underline underline-offset-4" href="/{p.exerciseId}">{p.exerciseId}</a>
					{/if}
				</div>
			</article>
		{/each}
	</div>
{/each}

<Dialog.Root bind:open={() => !!form, (open) => !open && (form = undefined)}>
	<Dialog.Content class="max-h-[92vh] overflow-y-auto sm:max-w-2xl">
		{#if form}
			<form class="grid gap-4" onsubmit={save}>
				<Dialog.Header>
					<Dialog.Title>{form.id ? 'Picture' : 'New picture'}</Dialog.Title>
					<Dialog.Description>Look for names and other things that belong to one learner before you publish it.</Dialog.Description>
				</Dialog.Header>
				<div class="grid gap-2">
					<Label for="c-about">When it fits, in a line</Label>
					<Input id="c-about" required maxlength={160} bind:value={form.about} />
				</div>
				<div class="grid gap-2">
					<Label for="c-language">Language</Label>
					<NativeSelect id="c-language" class="w-full" bind:value={form.language}>
						<NativeSelectOption value="">Both</NativeSelectOption>
						<NativeSelectOption value="rust">Rust</NativeSelectOption>
						<NativeSelectOption value="c">C</NativeSelectOption>
					</NativeSelect>
				</div>
				<div class="grid gap-2">
					<Label for="c-data">What it shows, as JSON</Label>
					<Textarea id="c-data" required class="max-h-96 min-h-64 font-mono text-xs" spellcheck={false} bind:value={form.data} />
				</div>
				<Dialog.Footer><Button type="submit" disabled={busy}>Save</Button></Dialog.Footer>
			</form>
		{/if}
	</Dialog.Content>
</Dialog.Root>
