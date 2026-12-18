// The editor with only what KataLab uses. Everything else of the package
// stays out of the build; import this file lazily.
import * as monaco from 'monaco-editor/editor/editor.api.js';
import EditorWorker from 'monaco-editor/editor/editor.worker.js?worker';
import 'monaco-editor/features/codeEditor/register.js';
import 'monaco-editor/features/codicon/register.js';
import 'monaco-editor/features/bracketMatching/register.js';
import 'monaco-editor/features/caretOperations/register.js';
import 'monaco-editor/features/clipboard/register.js';
import 'monaco-editor/features/comment/register.js';
import 'monaco-editor/features/contextmenu/register.js';
import 'monaco-editor/features/cursorUndo/register.js';
import 'monaco-editor/features/diffEditor/register.js';
import 'monaco-editor/features/find/register.js';
import 'monaco-editor/features/folding/register.js';
import 'monaco-editor/features/hover/register.js';
import 'monaco-editor/features/indentation/register.js';
import 'monaco-editor/features/lineSelection/register.js';
import 'monaco-editor/features/linesOperations/register.js';
import 'monaco-editor/features/multicursor/register.js';
import 'monaco-editor/features/smartSelect/register.js';
import 'monaco-editor/features/toggleTabFocusMode/register.js';
import 'monaco-editor/features/wordHighlighter/register.js';
import 'monaco-editor/features/wordOperations/register.js';
import 'monaco-editor/languages/definitions/cpp/register.js';
import 'monaco-editor/languages/definitions/rust/register.js';
// Go and Python, for the problems of spec 009; their ids are the languages' names.
import 'monaco-editor/languages/definitions/go/register.js';
import 'monaco-editor/languages/definitions/python/register.js';
import { asmConfiguration, asmLanguage } from './asm-grammar.js';

self.MonacoEnvironment = { getWorker: () => new EditorWorker() };

// x86-64 in Intel syntax, for the assembly course (spec 011).
monaco.languages.register({ id: 'asm', extensions: ['.s'] });
monaco.languages.setMonarchTokensProvider('asm', asmLanguage);
monaco.languages.setLanguageConfiguration('asm', asmConfiguration);

export { monaco };

/** A colour of the theme as Monaco wants it: #rrggbb. */
function hex(name: string): string {
	const ctx = document.createElement('canvas').getContext('2d', { willReadFrequently: true })!;
	ctx.fillStyle = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
	ctx.fillRect(0, 0, 1, 1);
	const [r, g, b] = ctx.getImageData(0, 0, 1, 1).data;
	return '#' + [r!, g!, b!].map((v) => v.toString(16).padStart(2, '0')).join('');
}

/** Gives the editors the colours of the theme that is on. */
export function applyTheme(dark: boolean) {
	monaco.editor.defineTheme('katalab', {
		base: dark ? 'vs-dark' : 'vs',
		inherit: true,
		rules: [
			{ token: 'keyword', foreground: hex('--code-keyword').slice(1) },
			{ token: 'type', foreground: hex('--code-type').slice(1) },
			{ token: 'string', foreground: hex('--code-string').slice(1) },
			{ token: 'number', foreground: hex('--code-string').slice(1) },
			{ token: 'comment', foreground: hex('--muted-foreground').slice(1) }
		],
		colors: {
			'editor.background': hex('--card'),
			'editor.foreground': hex('--foreground'),
			'editorWidget.background': hex('--popover'),
			'editorWidget.border': hex('--border'),
			focusBorder: hex('--ring'),
			'editorGutter.background': hex('--card'),
			'editorLineNumber.foreground': hex('--muted-foreground'),
			'editor.lineHighlightBorder': '#00000000',
			'editor.lineHighlightBackground': hex('--muted') + '80'
		}
	});
	monaco.editor.setTheme('katalab');
}

export const options = {
	automaticLayout: true,
	fontFamily: getComputedStyle(document.documentElement).getPropertyValue('--font-mono'),
	fontLigatures: false,
	fontSize: 14,
	lineHeight: 22,
	tabSize: 4,
	minimap: { enabled: false },
	scrollBeyondLastLine: false,
	padding: { top: 12, bottom: 12 },
	renderLineHighlight: 'line',
	stickyScroll: { enabled: false },
	fixedOverflowWidgets: true
} satisfies monaco.editor.IEditorOptions & monaco.editor.IGlobalEditorOptions & { tabSize: number };

/** The model of an exercise; it lives as long as the page, with its undo. */
export function modelOf(id: string, language: string, source: string): monaco.editor.ITextModel {
	const uri = monaco.Uri.parse(`kata:/${id}`);
	return monaco.editor.getModel(uri) ?? monaco.editor.createModel(source, language, uri);
}
