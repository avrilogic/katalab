<script lang="ts">
	import { onMount } from 'svelte';
	import { mode } from 'mode-watcher';

	let { mine, theirs, language }: { mine: string; theirs: string; language: string } = $props();

	let box: HTMLDivElement;

	onMount(() => {
		let end = () => {};
		let gone = false;
		import('./monaco.js').then(({ monaco, options, applyTheme }) => {
			if (gone) return;
			applyTheme(mode.current === 'dark');
			const original = monaco.editor.createModel(mine, language);
			const modified = monaco.editor.createModel(theirs, language);
			const diff = monaco.editor.createDiffEditor(box, {
				...options,
				readOnly: true,
				originalEditable: false,
				renderSideBySide: true,
				useInlineViewWhenSpaceIsLimited: true,
				renderOverviewRuler: false
			});
			const compared = new Promise<void>((done) => {
				diff.onDidUpdateDiff(() => done());
				setTimeout(done, 5000);
			});
			diff.setModel({ original, modified });
			// Closed at once: Monaco fails if it is taken away while comparing.
			end = () =>
				void compared.then(() => {
					diff.dispose();
					original.dispose();
					modified.dispose();
				});
		});
		return () => {
			gone = true;
			end();
		};
	});
</script>

<div bind:this={box} class="h-full w-full" data-testid="compare"></div>
