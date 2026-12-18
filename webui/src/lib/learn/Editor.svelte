<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { mode } from 'mode-watcher';
	import type { Desk } from './learn.svelte.js';
	import type { Mark } from './messages.js';

	interface Lines {
		first: number;
		last: number;
	}
	let {
		desk,
		marks,
		pointed = [],
		onselect,
		linked = 0,
		onpoint,
		stepped = 0
	}: {
		desk: Desk;
		marks: Mark[];
		/** Lines the tutor talks about. */
		pointed?: Lines[];
		/** The lines of the selection, or nothing if nothing is selected. */
		onselect?: (lines: Lines | undefined) => void;
		/** A line that "Show the assembly" points at; 0 for none (spec 011). */
		linked?: number;
		/** The line under the mouse, or else that of the cursor; 0 for none. */
		onpoint?: (line: number) => void;
		/** The line of the stepper's current instruction; 0 for none (spec 011). */
		stepped?: number;
	} = $props();

	type Parts = typeof import('./monaco.js');
	type Code = ReturnType<Parts['monaco']['editor']['create']>;

	let box: HTMLDivElement;
	let parts = $state.raw<Parts>();
	let editor = $state.raw<Code>();
	let failed = $state(false);
	let lines: ReturnType<Code['createDecorationsCollection']> | undefined;
	let notes: ReturnType<Code['createDecorationsCollection']> | undefined;
	let link: ReturnType<Code['createDecorationsCollection']> | undefined;
	let step: ReturnType<Code['createDecorationsCollection']> | undefined;

	onMount(() => {
		let gone = false;
		import('./monaco.js').then(
			(m) => {
				if (gone) return;
				parts = m;
				m.applyTheme(mode.current === 'dark');
				editor = m.monaco.editor.create(box, { ...m.options, model: null, ariaLabel: 'Code' });
				lines = editor.createDecorationsCollection();
				notes = editor.createDecorationsCollection();
				link = editor.createDecorationsCollection();
				step = editor.createDecorationsCollection();
				let cursor = 0;
				editor.onDidChangeCursorPosition(({ position }) => {
					cursor = position.lineNumber;
					onpoint?.(cursor);
				});
				editor.onMouseMove(({ target }) => onpoint?.(target.position?.lineNumber ?? cursor));
				editor.onMouseLeave(() => onpoint?.(cursor));
				editor.onDidChangeCursorSelection(({ selection: s }) => {
					// A selection that ends before the first character of a line does not mean that line.
					const last = s.endColumn === 1 && s.endLineNumber > s.startLineNumber ? s.endLineNumber - 1 : s.endLineNumber;
					onselect?.(s.isEmpty() ? undefined : { first: s.startLineNumber, last });
				});
			},
			() => (failed = true)
		);
		return () => {
			gone = true;
			editor?.dispose();
		};
	});

	$effect(() => {
		const dark = mode.current === 'dark';
		// After the class on <html> has changed.
		if (parts) requestAnimationFrame(() => parts!.applyTheme(dark));
	});

	// Another exercise: its model with undo, cursor and scroll position.
	$effect(() => {
		if (!parts || !editor) return;
		const [e, d] = [editor, desk];
		const model = parts.modelOf(d.id, d.language, untrack(() => d.draft.source));
		e.setModel(model);
		if (d.view) e.restoreViewState(d.view as Parameters<Code['restoreViewState']>[0]);
		e.focus();
		const typing = model.onDidChangeContent(() => d.draft.write(model.getValue()));
		return () => {
			typing.dispose();
			d.view = e.saveViewState();
		};
	});

	// The text changed elsewhere: reset, or the other version of a conflict.
	$effect(() => {
		const source = desk.draft.source;
		const model = editor?.getModel();
		if (!model || model.getValue() === source) return;
		// As an edit of its own, so that one keystroke takes it back.
		model.pushStackElement();
		model.pushEditOperations([], [{ range: model.getFullModelRange(), text: source }], () => null);
		model.pushStackElement();
	});

	$effect(() => {
		const model = editor?.getModel();
		if (!parts || !model) return;
		void desk;
		const { MarkerSeverity, Range } = parts.monaco;
		const last = model.getLineCount();
		const here = marks.filter((m) => m.line >= 1 && m.line <= last);
		parts.monaco.editor.setModelMarkers(
			model,
			'run',
			here.map((m) => {
				const word = model.getWordAtPosition({ lineNumber: m.line, column: m.column });
				return {
					severity: m.severity === 'error' ? MarkerSeverity.Error : MarkerSeverity.Warning,
					message: m.message,
					startLineNumber: m.line,
					endLineNumber: m.line,
					startColumn: word?.startColumn ?? m.column,
					endColumn: word?.endColumn ?? m.column + 1
				};
			})
		);
		lines?.set(
			here.map((m) => ({
				range: new Range(m.line, 1, m.line, 1),
				options: { isWholeLine: true, className: `kata-line-${m.severity}` }
			}))
		);
	});

	$effect(() => {
		const model = editor?.getModel();
		if (!parts || !model) return;
		void desk;
		const { Range } = parts.monaco;
		const count = model.getLineCount();
		notes?.set(
			pointed
				.filter((p) => p.last <= count)
				.map((p) => ({
					range: new Range(p.first, 1, p.last, 1),
					options: { isWholeLine: true, className: 'kata-line-tutor', linesDecorationsClassName: 'kata-note' }
				}))
		);
	});

	$effect(() => {
		const model = editor?.getModel();
		if (!parts || !model) return;
		void desk;
		const { Range } = parts.monaco;
		link?.set(
			linked >= 1 && linked <= model.getLineCount()
				? [{ range: new Range(linked, 1, linked, 1), options: { isWholeLine: true, className: 'kata-line-tutor' } }]
				: []
		);
	});

	$effect(() => {
		const model = editor?.getModel();
		if (!parts || !model) return;
		void desk;
		const { Range } = parts.monaco;
		const on = stepped >= 1 && stepped <= model.getLineCount();
		step?.set(on ? [{ range: new Range(stepped, 1, stepped, 1), options: { isWholeLine: true, className: 'kata-line-step', linesDecorationsClassName: 'kata-note' } }] : []);
		if (on) editor?.revealLineInCenterIfOutsideViewport(stepped);
	});

	export function reveal(line: number, column: number) {
		editor?.setPosition({ lineNumber: line, column });
		editor?.revealLineInCenter(line);
		editor?.focus();
	}
	export function focus() {
		editor?.focus();
	}
</script>

<div bind:this={box} class="h-full w-full" data-testid="editor"></div>
{#if failed}
	<p class="p-4 text-sm text-destructive">The editor could not be loaded. Please reload the page.</p>
{/if}
