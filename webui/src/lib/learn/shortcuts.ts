export type Action = 'run' | 'next' | 'previous' | 'unsolved' | 'search' | 'hint' | 'sidebar' | 'reset' | 'tutor' | 'help';

/** Every shortcut, in the order the help shows them. */
export const shortcuts: { action: Action; code: string; keys: string; does: string }[] = [
	{ action: 'run', code: 'Enter', keys: 'Ctrl+Enter', does: 'Run the code' },
	{ action: 'next', code: 'KeyJ', keys: 'Alt+J', does: 'Next exercise' },
	{ action: 'previous', code: 'KeyK', keys: 'Alt+K', does: 'Previous exercise' },
	{ action: 'unsolved', code: 'KeyN', keys: 'Alt+N', does: 'Next unsolved exercise' },
	{ action: 'search', code: 'KeyP', keys: 'Alt+P', does: 'Search an exercise' },
	{ action: 'hint', code: 'KeyI', keys: 'Alt+I', does: 'Show or hide the hint' },
	{ action: 'sidebar', code: 'KeyB', keys: 'Alt+B', does: 'Show or hide the sidebar' },
	{ action: 'reset', code: 'KeyR', keys: 'Alt+R', does: 'Start over with the original' },
	{ action: 'tutor', code: 'KeyT', keys: 'Alt+T', does: 'Task or tutor' },
	{ action: 'help', code: 'KeyH', keys: 'Alt+H', does: 'This list' }
];

type Key = Pick<KeyboardEvent, 'code' | 'altKey' | 'ctrlKey' | 'metaKey' | 'shiftKey'>;

/**
 * The action of a key press. It goes by the key's position, because Alt with
 * a letter writes a special character on a Mac. AltGr counts as Ctrl and Alt
 * on Windows and must stay free for brackets.
 */
export function actionOf(e: Key): Action | undefined {
	if (e.shiftKey) return;
	const enter = e.code === 'Enter' || e.code === 'NumpadEnter';
	if (enter) return (e.ctrlKey || e.metaKey) && !e.altKey ? 'run' : undefined;
	if (!e.altKey || e.ctrlKey || e.metaKey) return;
	return shortcuts.find((s) => s.code === e.code)?.action;
}

/** The keys as they are called on this computer. */
export function keysFor(action: Action, mac = typeof navigator !== 'undefined' && /Mac|iP/.test(navigator.platform)): string {
	const keys = shortcuts.find((s) => s.action === action)!.keys;
	return mac ? keys.replace('Ctrl+Enter', '⌘ Enter').replace('Alt+', '⌥ ') : keys;
}
