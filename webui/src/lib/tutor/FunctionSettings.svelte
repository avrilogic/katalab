<script lang="ts">
	// What the tutor does, with which model and which instructions.
	import Plus from '@lucide/svelte/icons/plus';
	import { toast } from 'svelte-sonner';
	import { errorText, tutorAdmin } from '#lib/api.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import { NativeSelect, NativeSelectOption } from '#lib/components/ui/native-select/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import { TutorPlace, type GetTutorAdminResponse, type TryTutorResponse, type TutorFunction } from '#lib/gen/katalab/v1/tutor_pb.js';
	import { dollars, placeNames } from './admin.js';
	import Answer from './Answer.svelte';
	import Change from './Change.svelte';
	import Picture from './Picture.svelte';
	import { piecesOf } from './text.js';

	let { data, reload }: { data: GetTutorAdminResponse; reload: () => Promise<void> } = $props();

	function modelName(id: string): string {
		const m = data.models.find((m) => m.id === id);
		return m ? `${m.name} (${data.providers.find((p) => p.id === m.providerId)?.name})` : '';
	}

	let open = $state(false);
	let before = $state.raw<TutorFunction>();
	let form = $state({ name: '', place: '', instructions: '', modelId: '', secondModelId: '', maxOutput: 3000, adminsOnly: false, enabled: true, mayChange: false, mayDraw: true });
	let busy = $state(false);

	function edit(f?: TutorFunction) {
		before = f;
		form = f
			? { ...f, place: String(f.place) }
			: {
					name: '',
					place: String(TutorPlace.EXERCISE),
					instructions: '',
					modelId: data.models[0]?.id ?? '',
					secondModelId: '',
					maxOutput: 3000,
					adminsOnly: true,
					enabled: true,
					mayChange: false,
					mayDraw: true
				};
		answer = undefined;
		open = true;
	}

	async function act(what: () => Promise<unknown>) {
		busy = true;
		try {
			await what();
			await reload();
			open = false;
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			busy = false;
		}
	}
	function save(e: SubmitEvent) {
		e.preventDefault();
		const { name, instructions, modelId, secondModelId, adminsOnly, enabled, mayChange, mayDraw } = form;
		void act(() =>
			tutorAdmin.saveTutorFunction({
				function: {
					id: before?.id ?? '',
					name,
					place: Number(form.place),
					instructions,
					modelId,
					secondModelId,
					maxOutput: Number(form.maxOutput),
					adminsOnly,
					enabled,
					mayChange,
					mayDraw
				}
			})
		);
	}

	let exercise = $state('rustlings/move_semantics1');
	let question = $state('Explain the error.');
	let answer = $state.raw<TryTutorResponse>();
	let trying = $state(false);
	async function attempt() {
		trying = true;
		answer = undefined;
		try {
			answer = await tutorAdmin.tryTutor({
				modelId: form.modelId,
				instructions: form.instructions,
				exerciseId: exercise,
				question,
				maxOutput: Number(form.maxOutput),
				mayChange: form.mayChange,
				mayDraw: form.mayDraw
			});
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			trying = false;
		}
	}
</script>

<div class="mb-4 flex items-center gap-4">
	<p class="mr-auto text-sm text-muted-foreground">
		A function without a model does not appear. The rules of KataLab, such as never giving away the solution, always hold as well.
	</p>
	<Button onclick={() => edit()} disabled={!data.models.length}><Plus /> New function</Button>
</div>

<ul class="surface divide-y">
	{#each data.functions as f (f.id)}
		<li class="flex flex-wrap items-center gap-x-4 gap-y-1 px-5 py-3">
			<div class="mr-auto">
				<p class="font-medium">
					{f.name}
					{#if !f.enabled}<Badge variant="secondary" class="ml-1">Off</Badge>{/if}
					{#if f.adminsOnly}<Badge variant="secondary" class="ml-1">Admins only</Badge>{/if}
				</p>
				<p class="text-sm text-muted-foreground">
					{placeNames[f.place]};
					{#if f.modelId}{modelName(f.modelId)}{f.secondModelId ? `, then ${modelName(f.secondModelId)}` : ''}{:else}no model yet{/if}
				</p>
			</div>
			<Button size="sm" variant="outline" onclick={() => edit(f)} aria-label="Edit {f.name}">Edit</Button>
		</li>
	{/each}
</ul>

<Dialog.Root bind:open>
	<Dialog.Content class="max-h-[92vh] overflow-y-auto sm:max-w-3xl">
		<form class="grid gap-4" onsubmit={save}>
			<Dialog.Header>
				<Dialog.Title>{before ? before.name : 'New function'}</Dialog.Title>
				<Dialog.Description>Changes hold from the next question on.</Dialog.Description>
			</Dialog.Header>
			<div class="grid gap-4 sm:grid-cols-2">
				<div class="grid gap-2">
					<Label for="f-name">Name, as it stands on the button</Label>
					<Input id="f-name" required maxlength={40} bind:value={form.name} />
				</div>
				<div class="grid gap-2">
					<Label for="f-place">Where it shows up</Label>
					<NativeSelect id="f-place" class="w-full" bind:value={form.place} disabled={before?.builtIn}>
						{#each [TutorPlace.ERROR, TutorPlace.SELECTION, TutorPlace.EXERCISE, TutorPlace.SOLVED, TutorPlace.QUESTION, TutorPlace.FOR_YOU] as p (p)}
							<NativeSelectOption value={String(p)}>{placeNames[p]}</NativeSelectOption>
						{/each}
					</NativeSelect>
				</div>
				{#each [{ id: 'f-model', label: 'Model', key: 'modelId' }, { id: 'f-second', label: 'If it fails', key: 'secondModelId' }] as const as m (m.id)}
					<div class="grid gap-2">
						<Label for={m.id}>{m.label}</Label>
						<NativeSelect id={m.id} class="w-full" bind:value={form[m.key]}>
							<NativeSelectOption value="">None</NativeSelectOption>
							{#each data.models as x (x.id)}<NativeSelectOption value={x.id}>{modelName(x.id)}</NativeSelectOption>{/each}
						</NativeSelect>
					</div>
				{/each}
			</div>
			<div class="grid gap-2">
				<div class="flex flex-wrap items-center gap-2">
					<Label for="f-text" class="mr-auto">Instructions</Label>
					{#if before?.original && before.original !== form.instructions}
						<Button type="button" size="xs" variant="outline" onclick={() => (form.instructions = before!.original)}>The original ones</Button>
					{/if}
					{#if before?.former.length}
						<NativeSelect
							size="sm"
							aria-label="Former instructions"
							value=""
							onchange={(e) => {
								const i = e.currentTarget.value;
								if (i) form.instructions = before!.former[Number(i)]!;
								e.currentTarget.value = '';
							}}
						>
							<NativeSelectOption value="">Former ones…</NativeSelectOption>
							{#each before.former as text, i (i)}<NativeSelectOption value={String(i)}>{i + 1}: {text.slice(0, 50)}…</NativeSelectOption>{/each}
						</NativeSelect>
					{/if}
				</div>
				<Textarea id="f-text" required maxlength={8000} class="max-h-72 min-h-32" bind:value={form.instructions} />
			</div>
			<div class="flex flex-wrap items-center gap-x-6 gap-y-3">
				<div class="flex items-center gap-2">
					<Label for="f-max">Longest answer in tokens</Label>
					<Input id="f-max" type="number" min={100} max={16000} required class="w-28" bind:value={form.maxOutput} />
				</div>
				<div class="flex items-center gap-2">
					<Switch id="f-admins" bind:checked={form.adminsOnly} /><Label for="f-admins">Admins only</Label>
				</div>
				<div class="flex items-center gap-2">
					<Switch id="f-change" bind:checked={form.mayChange} /><Label for="f-change">May change code</Label>
				</div>
				<div class="flex items-center gap-2">
					<Switch id="f-draw" bind:checked={form.mayDraw} /><Label for="f-draw">May draw pictures</Label>
				</div>
				<div class="flex items-center gap-2"><Switch id="f-on" bind:checked={form.enabled} /><Label for="f-on">On</Label></div>
			</div>

			<fieldset class="grid gap-3 rounded-lg border p-4">
				<legend class="px-1 text-sm font-medium">Try it before you save</legend>
				<div class="grid gap-3 sm:grid-cols-2">
					<div class="grid gap-2">
						<Label for="t-exercise">Exercise</Label>
						<Input id="t-exercise" bind:value={exercise} />
					</div>
					<div class="grid gap-2">
						<Label for="t-question">Question</Label>
						<Input id="t-question" maxlength={2000} bind:value={question} />
					</div>
				</div>
				<Button type="button" variant="outline" class="justify-self-start" disabled={trying || !form.modelId} onclick={attempt}>
					{#if trying}<Spinner />{/if} Try
				</Button>
				{#if answer}
					<div class="rounded-md bg-muted/50 p-3" data-testid="trial">
						<Answer pieces={piecesOf(answer.text)} />
						{#if answer.message?.change}<div class="mt-3"><Change change={answer.message.change} source="" /></div>{/if}
						{#each answer.message?.pictures ?? [] as p, j (j)}<div class="mt-3"><Picture picture={p} /></div>{/each}
						<p class="mt-3 text-xs text-muted-foreground">This answer has cost {dollars(answer.cost)}.</p>
					</div>
				{/if}
			</fieldset>

			<Dialog.Footer>
				{#if before && !before.builtIn}
					<Button
						type="button"
						variant="destructive"
						class="sm:mr-auto"
						disabled={busy}
						onclick={() => act(() => tutorAdmin.deleteTutorFunction({ id: before!.id }))}>Delete</Button
					>
				{/if}
				<Button type="submit" disabled={busy}>Save</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
