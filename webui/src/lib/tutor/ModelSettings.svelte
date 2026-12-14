<script lang="ts">
	// Providers and their models.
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
	import { TutorProviderKind, type GetTutorAdminResponse, type TutorModel, type TutorProvider } from '#lib/gen/katalab/v1/tutor_pb.js';
	import { dollars, fromField, presets, toField } from './admin.js';

	let { data, reload }: { data: GetTutorAdminResponse; reload: () => Promise<void> } = $props();

	const kinds = [
		{ kind: TutorProviderKind.ANTHROPIC, name: 'Anthropic' },
		{ kind: TutorProviderKind.OPENAI, name: 'OpenAI, or a server that speaks like it' }
	];

	let busy = $state(false);
	async function act(what: () => Promise<unknown>, done?: string): Promise<boolean> {
		busy = true;
		try {
			await what();
			await reload();
			if (done) toast.success(done);
			return true;
		} catch (err) {
			toast.error(errorText(err));
			return false;
		} finally {
			busy = false;
		}
	}

	let provider = $state<{ id: string; name: string; kind: string; url: string; key: string; enabled: boolean; hasKey: boolean }>();
	function editProvider(p?: TutorProvider) {
		provider = p
			? { id: p.id, name: p.name, kind: String(p.kind), url: p.url, key: '', enabled: p.enabled, hasKey: p.hasKey }
			: { id: '', name: 'Anthropic', kind: String(TutorProviderKind.ANTHROPIC), url: data.allowedUrls[0] ?? '', key: '', enabled: true, hasKey: false };
	}
	async function saveProvider(e: SubmitEvent) {
		e.preventDefault();
		const { key, ...p } = provider!;
		if (await act(() => tutorAdmin.saveTutorProvider({ provider: { ...p, kind: Number(p.kind) }, key }), 'Saved')) provider = undefined;
	}

	let model = $state<{
		id: string;
		providerId: string;
		name: string;
		input: string;
		cached: string;
		output: string;
		effort: string;
		enabled: boolean;
	}>();
	function editModel(providerId: string, m?: TutorModel) {
		model = m
			? {
					id: m.id,
					providerId,
					name: m.name,
					input: toField(m.inputPrice),
					cached: toField(m.cachedPrice),
					output: toField(m.outputPrice),
					effort: m.effort,
					enabled: m.enabled
				}
			: { id: '', providerId, name: '', input: '', cached: '', output: '', effort: '', enabled: true };
	}
	async function saveModel(e: SubmitEvent) {
		e.preventDefault();
		const { input, cached, output, ...m } = model!;
		const [inputPrice, cachedPrice, outputPrice] = [input, cached, output].map(fromField);
		if (inputPrice === undefined || cachedPrice === undefined || outputPrice === undefined) {
			toast.error('A price is a number like 0.50');
			return;
		}
		if (await act(() => tutorAdmin.saveTutorModel({ model: { ...m, inputPrice, cachedPrice, outputPrice } }), 'Saved')) model = undefined;
	}

	let testing = $state('');
	async function test(m: TutorModel) {
		testing = m.id;
		try {
			const { text, cost } = await tutorAdmin.tryTutor({ modelId: m.id });
			toast.success(`${m.name} answers (${dollars(cost)}): ${text}`);
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			testing = '';
		}
	}
</script>

<div class="mb-4 flex items-center gap-4">
	<p class="mr-auto text-sm text-muted-foreground">A key is stored encrypted and never shown again.</p>
	<Button onclick={() => editProvider()}><Plus /> New provider</Button>
</div>

{#if !data.providers.length}
	<p class="surface p-6">There is no provider yet. Without one, nobody sees the tutor.</p>
{/if}
<div class="grid gap-4">
	{#each data.providers as p (p.id)}
		<section class="surface p-5" aria-label={p.name}>
			<div class="flex flex-wrap items-center gap-2">
				<h3 class="text-lg font-semibold">{p.name}</h3>
				{#if !p.enabled}<Badge variant="secondary">Off</Badge>{/if}
				{#if !p.hasKey}<Badge variant="secondary">No key</Badge>{/if}
				<span class="mr-auto text-sm text-muted-foreground">{p.url}</span>
				<Button size="sm" variant="outline" onclick={() => editProvider(p)}>Edit</Button>
				<Button size="sm" variant="outline" onclick={() => editModel(p.id)}><Plus /> Model</Button>
			</div>
			<ul class="mt-3 divide-y">
				{#each data.models.filter((m) => m.providerId === p.id) as m (m.id)}
					<li class="flex flex-wrap items-center gap-x-4 gap-y-1 py-2 text-sm">
						<span class="font-mono">{m.name}</span>
						{#if !m.enabled}<Badge variant="secondary">Off</Badge>{/if}
						<span class="mr-auto text-muted-foreground">
							{dollars(m.inputPrice)} in, {dollars(m.cachedPrice)} cached, {dollars(m.outputPrice)} out for a million tokens{m.effort
								? `, effort ${m.effort}`
								: ''}
						</span>
						<Button size="sm" variant="ghost" disabled={!!testing || !m.enabled || !p.enabled} onclick={() => test(m)}>
							{#if testing === m.id}<Spinner />{/if} Test</Button
						>
						<Button size="sm" variant="ghost" onclick={() => editModel(p.id, m)}>Edit</Button>
					</li>
				{:else}
					<li class="py-2 text-sm text-muted-foreground">No model yet.</li>
				{/each}
			</ul>
		</section>
	{/each}
</div>

<Dialog.Root bind:open={() => !!provider, (open) => !open && (provider = undefined)}>
	<Dialog.Content>
		{#if provider}
			<form class="grid gap-4" onsubmit={saveProvider}>
				<Dialog.Header>
					<Dialog.Title>{provider.id ? 'Provider' : 'New provider'}</Dialog.Title>
					<Dialog.Description>Learners read its name when they agree to where their questions go.</Dialog.Description>
				</Dialog.Header>
				<div class="grid gap-2">
					<Label for="p-name">Name</Label>
					<Input id="p-name" required maxlength={80} bind:value={provider.name} />
				</div>
				<div class="grid gap-2">
					<Label for="p-kind">Kind</Label>
					<NativeSelect id="p-kind" class="w-full" bind:value={provider.kind}>
						{#each kinds as k (k.kind)}<NativeSelectOption value={String(k.kind)}>{k.name}</NativeSelectOption>{/each}
					</NativeSelect>
				</div>
				<div class="grid gap-2">
					<Label for="p-url">Address</Label>
					<NativeSelect id="p-url" class="w-full" bind:value={provider.url}>
						{#each data.allowedUrls as u (u)}<NativeSelectOption value={u}>{u}</NativeSelectOption>{/each}
					</NativeSelect>
					<p class="text-xs text-muted-foreground">The operator adds further ones with KATALAB_TUTOR_URLS.</p>
				</div>
				<div class="grid gap-2">
					<Label for="p-key">Key</Label>
					<Input id="p-key" type="password" placeholder={provider.hasKey ? 'Empty: keep the one there is' : ''} bind:value={provider.key} />
				</div>
				<div class="flex items-center gap-2">
					<Switch id="p-on" bind:checked={provider.enabled} />
					<Label for="p-on">On</Label>
				</div>
				<Dialog.Footer>
					{#if provider.id}
						<Button
							type="button"
							variant="destructive"
							class="sm:mr-auto"
							disabled={busy}
							onclick={async () => (await act(() => tutorAdmin.deleteTutorProvider({ id: provider!.id }))) && (provider = undefined)}
							>Delete</Button
						>
					{/if}
					<Button type="submit" disabled={busy}>Save</Button>
				</Dialog.Footer>
			</form>
		{/if}
	</Dialog.Content>
</Dialog.Root>

<Dialog.Root bind:open={() => !!model, (open) => !open && (model = undefined)}>
	<Dialog.Content>
		{#if model}
			<form class="grid gap-4" onsubmit={saveModel}>
				<Dialog.Header>
					<Dialog.Title>{model.id ? 'Model' : 'New model'}</Dialog.Title>
					<Dialog.Description>The limits count with these prices, so they must be right.</Dialog.Description>
				</Dialog.Header>
				{#if !model.id && data.providers.find((p) => p.id === model?.providerId)?.kind === TutorProviderKind.ANTHROPIC}
					<div class="flex flex-wrap items-center gap-2 text-sm">
						<span class="text-muted-foreground">Fill in, prices of December 2026:</span>
						{#each presets as p (p.name)}
							<Button type="button" size="xs" variant="outline" onclick={() => (model = { ...model!, ...p })}>{p.name}</Button>
						{/each}
					</div>
				{/if}
				<div class="grid gap-2">
					<Label for="m-name">Its name at the provider</Label>
					<Input id="m-name" required maxlength={120} bind:value={model.name} />
				</div>
				<fieldset class="grid grid-cols-3 gap-3">
					<legend class="mb-2 text-sm font-medium">Dollars for a million tokens</legend>
					<div class="grid gap-2">
						<Label for="m-in">Input</Label>
						<Input id="m-in" required inputmode="decimal" bind:value={model.input} />
					</div>
					<div class="grid gap-2">
						<Label for="m-cached">Cached</Label>
						<Input id="m-cached" required inputmode="decimal" bind:value={model.cached} />
					</div>
					<div class="grid gap-2">
						<Label for="m-out">Output</Label>
						<Input id="m-out" required inputmode="decimal" bind:value={model.output} />
					</div>
				</fieldset>
				<div class="grid gap-2">
					<Label for="m-effort">Effort</Label>
					<NativeSelect id="m-effort" class="w-full" bind:value={model.effort}>
						<NativeSelectOption value="">As the provider sets it</NativeSelectOption>
						{#each ['low', 'medium', 'high'] as e (e)}<NativeSelectOption value={e}>{e}</NativeSelectOption>{/each}
					</NativeSelect>
					<p class="text-xs text-muted-foreground">How much it thinks before it answers. Not every model knows this.</p>
				</div>
				<div class="flex items-center gap-2">
					<Switch id="m-on" bind:checked={model.enabled} />
					<Label for="m-on">On</Label>
				</div>
				<Dialog.Footer>
					{#if model.id}
						<Button
							type="button"
							variant="destructive"
							class="sm:mr-auto"
							disabled={busy}
							onclick={async () => (await act(() => tutorAdmin.deleteTutorModel({ id: model!.id }))) && (model = undefined)}>Delete</Button
						>
					{/if}
					<Button type="submit" disabled={busy}>Save</Button>
				</Dialog.Footer>
			</form>
		{/if}
	</Dialog.Content>
</Dialog.Root>
