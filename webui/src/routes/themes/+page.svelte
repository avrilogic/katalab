<script lang="ts">
	// Every component in the chosen theme, and all themes side by side. Look
	// here after a change in themes.css.
	import { setTheme, theme } from 'mode-watcher';
	import CircleAlert from '@lucide/svelte/icons/circle-alert';
	import Search from '@lucide/svelte/icons/search';
	import { toast } from 'svelte-sonner';
	import * as Accordion from '#lib/components/ui/accordion/index.js';
	import * as Alert from '#lib/components/ui/alert/index.js';
	import * as Avatar from '#lib/components/ui/avatar/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { Checkbox } from '#lib/components/ui/checkbox/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import * as Field from '#lib/components/ui/field/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import * as InputGroup from '#lib/components/ui/input-group/index.js';
	import { Kbd } from '#lib/components/ui/kbd/index.js';
	import { Label } from '#lib/components/ui/label/index.js';
	import * as Popover from '#lib/components/ui/popover/index.js';
	import { Progress } from '#lib/components/ui/progress/index.js';
	import * as RadioGroup from '#lib/components/ui/radio-group/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Separator } from '#lib/components/ui/separator/index.js';
	import * as Sheet from '#lib/components/ui/sheet/index.js';
	import { Skeleton } from '#lib/components/ui/skeleton/index.js';
	import { Slider } from '#lib/components/ui/slider/index.js';
	import { Spinner } from '#lib/components/ui/spinner/index.js';
	import { Switch } from '#lib/components/ui/switch/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import { Textarea } from '#lib/components/ui/textarea/index.js';
	import * as ToggleGroup from '#lib/components/ui/toggle-group/index.js';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import { defaultTheme, themes } from '#lib/themes.js';

	const variants = ['default', 'secondary', 'outline', 'ghost', 'destructive', 'link'] as const;
	const meanings = ['success', 'warning', 'info', 'destructive', 'muted-foreground'] as const;
	const charts = [1, 2, 3, 4, 5];

	const current = $derived(theme.current || defaultTheme);
	let choice = $state('one');
	let pick = $state('a');
	let amount = $state(40);
	let on = $state(true);
</script>

<svelte:head><title>Themes · KataLab</title></svelte:head>

<h1 class="mb-1 text-xl font-semibold tracking-tight">Themes</h1>
<p class="mb-4 text-sm text-muted-foreground">Pick one; the rest of the page shows the components in it.</p>

<div class="mb-8 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
	{#each themes as t (t.id)}
		<button
			type="button"
			data-theme={t.id}
			aria-pressed={current === t.id}
			onclick={() => setTheme(t.id)}
			class="rounded-xl border p-3 text-left outline-none focus-visible:ring-3 focus-visible:ring-ring/50 aria-pressed:border-primary aria-pressed:ring-1 aria-pressed:ring-primary"
		>
			<span class="mb-2 block text-sm font-medium">{t.name}</span>
			<span class="grid gap-2 rounded-lg border bg-card p-3 text-card-foreground">
				<span class="text-sm text-muted-foreground">Muted text on a card</span>
				<span class="flex flex-wrap items-center gap-2 text-xs font-medium">
					<span class="rounded-md bg-primary px-2 py-1 text-primary-foreground">Primary</span>
					<span class="rounded-md bg-secondary px-2 py-1 text-secondary-foreground">Secondary</span>
					<span class="rounded-md bg-accent px-2 py-1 text-accent-foreground">Accent</span>
				</span>
			</span>
		</button>
	{/each}
</div>

<div class="grid items-start gap-4 lg:grid-cols-2">
	<Card.Root>
		<Card.Header>
			<Card.Title>Buttons and badges</Card.Title>
			<Card.Description>Every variant, then sizes and states.</Card.Description>
		</Card.Header>
		<Card.Content class="grid gap-4">
			<div class="flex flex-wrap gap-2">
				{#each variants as variant (variant)}<Button {variant}>{variant}</Button>{/each}
			</div>
			<div class="flex flex-wrap items-center gap-2">
				<Button size="sm">Small</Button>
				<Button size="lg">Large</Button>
				<Button disabled>Disabled</Button>
				<Button disabled><Spinner /> Busy</Button>
			</div>
			<Separator />
			<div class="flex flex-wrap gap-2">
				<Badge>Default</Badge>
				<Badge variant="secondary">Secondary</Badge>
				<Badge variant="destructive">Destructive</Badge>
				{#each meanings as m (m)}<Badge variant="outline" style="color: var(--{m})">{m}</Badge>{/each}
			</div>
		</Card.Content>
	</Card.Root>

	<Card.Root>
		<Card.Header>
			<Card.Title>Fields</Card.Title>
			<Card.Description>Password managers fill none of them.</Card.Description>
		</Card.Header>
		<Card.Content>
			<Field.Group>
				<Field.Field>
					<Field.Label for="t-name">Name</Field.Label>
					<Input id="t-name" placeholder="Placeholder" />
					<Field.Description>A line of help.</Field.Description>
				</Field.Field>
				<Field.Field data-invalid="true">
					<Field.Label for="t-bad">With an error</Field.Label>
					<Input id="t-bad" value="wrong" aria-invalid="true" />
					<Field.Error>Say what is wrong and what to do.</Field.Error>
				</Field.Field>
				<InputGroup.Root>
					<InputGroup.Input placeholder="Search" aria-label="Search" />
					<InputGroup.Addon><Search /></InputGroup.Addon>
					<InputGroup.Addon align="inline-end"><Kbd>K</Kbd></InputGroup.Addon>
				</InputGroup.Root>
				<Select.Root type="single" bind:value={pick}>
					<Select.Trigger class="w-full" aria-label="Choice">Choice {pick.toUpperCase()}</Select.Trigger>
					<Select.Content>
						{#each ['a', 'b', 'c'] as v (v)}<Select.Item value={v}>Choice {v.toUpperCase()}</Select.Item>{/each}
					</Select.Content>
				</Select.Root>
				<Textarea placeholder="More text" aria-label="More text" />
			</Field.Group>
		</Card.Content>
	</Card.Root>

	<Card.Root>
		<Card.Header><Card.Title>Choices</Card.Title></Card.Header>
		<Card.Content class="grid gap-4">
			<div class="flex items-center gap-2"><Switch id="t-on" bind:checked={on} /><Label for="t-on">Switch</Label></div>
			<div class="flex items-center gap-2"><Checkbox id="t-check" checked /><Label for="t-check">Checkbox</Label></div>
			<RadioGroup.Root bind:value={choice} class="flex gap-4">
				{#each ['one', 'two'] as v (v)}
					<div class="flex items-center gap-2"><RadioGroup.Item value={v} id="t-{v}" /><Label for="t-{v}">{v}</Label></div>
				{/each}
			</RadioGroup.Root>
			<ToggleGroup.Root type="single" variant="outline" value="day">
				{#each ['day', 'week', 'month'] as v (v)}<ToggleGroup.Item value={v}>{v}</ToggleGroup.Item>{/each}
			</ToggleGroup.Root>
			<Slider type="single" bind:value={amount} max={100} step={1} aria-label="Amount" />
			<Progress value={amount} aria-label="Progress" />
		</Card.Content>
	</Card.Root>

	<Card.Root>
		<Card.Header><Card.Title>Messages and layers</Card.Title></Card.Header>
		<Card.Content class="grid gap-4">
			<Alert.Root><Alert.Title>Note</Alert.Title><Alert.Description>Something to know.</Alert.Description></Alert.Root>
			<Alert.Root variant="destructive">
				<CircleAlert /><Alert.Title>Failed</Alert.Title>
				<Alert.Description>Something to fix.</Alert.Description>
			</Alert.Root>
			<div class="flex flex-wrap gap-2">
				<Button variant="outline" onclick={() => toast.success('Saved')}>Toast</Button>
				<Dialog.Root>
					<Dialog.Trigger>{#snippet child({ props })}<Button variant="outline" {...props}>Dialog</Button>{/snippet}</Dialog.Trigger>
					<Dialog.Content>
						<Dialog.Header>
							<Dialog.Title>A dialog</Dialog.Title>
							<Dialog.Description>It sits on the popover colour.</Dialog.Description>
						</Dialog.Header>
					</Dialog.Content>
				</Dialog.Root>
				<Sheet.Root>
					<Sheet.Trigger>{#snippet child({ props })}<Button variant="outline" {...props}>Sheet</Button>{/snippet}</Sheet.Trigger>
					<Sheet.Content>
						<Sheet.Header>
							<Sheet.Title>A sheet</Sheet.Title>
							<Sheet.Description>It comes from the side.</Sheet.Description>
						</Sheet.Header>
					</Sheet.Content>
				</Sheet.Root>
				<Popover.Root>
					<Popover.Trigger>{#snippet child({ props })}<Button variant="outline" {...props}>Popover</Button>{/snippet}</Popover.Trigger>
					<Popover.Content class="text-sm">Small and close to its button.</Popover.Content>
				</Popover.Root>
				<Tooltip.Provider>
					<Tooltip.Root>
						<Tooltip.Trigger>{#snippet child({ props })}<Button variant="outline" {...props}>Tooltip</Button>{/snippet}</Tooltip.Trigger>
						<Tooltip.Content>A short hint</Tooltip.Content>
					</Tooltip.Root>
				</Tooltip.Provider>
			</div>
		</Card.Content>
	</Card.Root>

	<Card.Root>
		<Card.Header><Card.Title>Structure</Card.Title></Card.Header>
		<Card.Content class="grid gap-4">
			<Tabs.Root value="first">
				<Tabs.List><Tabs.Trigger value="first">First</Tabs.Trigger><Tabs.Trigger value="second">Second</Tabs.Trigger></Tabs.List>
				<Tabs.Content value="first" class="text-sm">The first tab.</Tabs.Content>
				<Tabs.Content value="second" class="text-sm">The second tab.</Tabs.Content>
			</Tabs.Root>
			<Accordion.Root type="single">
				<Accordion.Item value="x">
					<Accordion.Trigger>Accordion</Accordion.Trigger>
					<Accordion.Content>Its content.</Accordion.Content>
				</Accordion.Item>
			</Accordion.Root>
			<div class="flex items-center gap-3">
				<Avatar.Root><Avatar.Fallback>AB</Avatar.Fallback></Avatar.Root>
				<div class="grid flex-1 gap-2"><Skeleton class="h-4 w-2/3" /><Skeleton class="h-4 w-1/3" /></div>
			</div>
		</Card.Content>
	</Card.Root>

	<Card.Root>
		<Card.Header>
			<Card.Title>Chart colours</Card.Title>
			<Card.Description>Five series, in this order.</Card.Description>
		</Card.Header>
		<Card.Content>
			<div class="flex h-28 items-end gap-3" role="img" aria-label="Five sample bars">
				{#each charts as n (n)}
					<div class="flex-1 rounded-t-md" style="background: var(--chart-{n}); height: {30 + ((n * 37) % 70)}%"></div>
				{/each}
			</div>
			<div class="mt-2 flex gap-3 text-center text-xs text-muted-foreground">
				{#each charts as n (n)}<span class="flex-1">chart-{n}</span>{/each}
			</div>
		</Card.Content>
	</Card.Root>
</div>
