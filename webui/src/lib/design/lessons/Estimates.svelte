<script lang="ts">
	import Choice from '#lib/explain/Choice.svelte';
	import Fraction from '#lib/math/Fraction.svelte';
	import { choose, chosen } from '#lib/explain/state.svelte.js';
	import { actions, estimate, lines, peaks, sizes, users, years } from './estimates.js';

	const user = $derived(chosen(users, 'users', '10m'));
	const action = $derived(chosen(actions, 'actions', '1'));
	const size = $derived(chosen(sizes, 'size', 'photo'));
	const year = $derived(chosen(years, 'years', '5'));
	const peak = $derived(chosen(peaks, 'peak', '5'));
	const input = $derived({ users: user.n, actions: action.n, bytes: size.bytes, years: year.n, peak: peak.n });
	const r = $derived(estimate(input));
	const list = $derived(lines(input));
	// Disks of 20 TB, without copies: makes the total tangible.
	const disks = $derived(Math.ceil(r.bytesTotal / 20e12));
</script>

<div class="grid grid-cols-[minmax(0,1fr)] items-start gap-5 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
	<section class="surface grid gap-4 p-4 sm:p-6" aria-label="Controls">
		<Choice label="Daily active users" options={users} value={user.id} onchoose={(id) => choose({ users: id })} />
		<Choice label="Items each user adds a day" options={actions} value={action.id} onchoose={(id) => choose({ actions: id })} />
		<Choice label="Size of an item" options={sizes} value={size.id} onchoose={(id) => choose({ size: id })} />
		<Choice label="Kept for" options={years} value={year.id} onchoose={(id) => choose({ years: id })} />
		<Choice label="Busiest hour against the average" options={peaks} value={peak.id} onchoose={(id) => choose({ peak: id })} />
	</section>
	<section class="surface-solid grid gap-5 p-4 sm:p-6" aria-label="What follows" data-testid="estimates">
		<p class="text-sm text-muted-foreground">
			The calculation, line by line. A day has 86,400 seconds; calculate with 10⁵, which is close enough and easy to divide by.
		</p>
		<ol class="grid gap-2" aria-label="The calculation">
			{#each list as l (l.label)}
				<li class="grid gap-0.5 rounded-xl bg-muted px-3 py-2 sm:grid-cols-[10rem_minmax(0,1fr)] sm:gap-3">
					<span class="text-sm text-muted-foreground">{l.label}</span>
					<span class="text-sm">
						<span class="font-mono">{#if l.by}<Fraction top={l.sum} bottom={l.by} />{:else}{l.sum}{/if}</span>
						<span aria-hidden="true">=</span><span class="sr-only">gives</span>
						<span class="font-mono font-semibold tabular-nums">{l.result}</span>
					</span>
				</li>
			{/each}
		</ol>
		<p class="text-sm" data-testid="verdict">
			Plan the servers for the peak of <span class="font-semibold">{Math.round(r.peak).toLocaleString('en-US')} requests a second</span>, not for the
			average. The data fills about <span class="font-semibold">{disks.toLocaleString('en-US')} {disks === 1 ? 'disk' : 'disks'} of 20 TB</span>, before
			any copies.
		</p>
	</section>
</div>
