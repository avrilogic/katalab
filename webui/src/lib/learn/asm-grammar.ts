import type { languages } from 'monaco-editor';

/** Registers of x86-64, whole and in parts. */
const registers = [
	...['rax', 'rbx', 'rcx', 'rdx', 'rsi', 'rdi', 'rbp', 'rsp', 'rip'],
	...['eax', 'ebx', 'ecx', 'edx', 'esi', 'edi', 'ebp', 'esp'],
	...['ax', 'bx', 'cx', 'dx', 'si', 'di', 'bp', 'sp'],
	...['al', 'bl', 'cl', 'dl', 'sil', 'dil', 'bpl', 'spl', 'ah', 'bh', 'ch', 'dh'],
	...Array.from({ length: 8 }, (_, i) => i + 8).flatMap((n) => [`r${n}`, `r${n}d`, `r${n}w`, `r${n}b`]),
	...Array.from({ length: 16 }, (_, i) => `xmm${i}`)
];

/** Words of a size and of Intel syntax that are not instructions. */
const sizes = ['byte', 'word', 'dword', 'qword', 'xmmword', 'ptr', 'offset'];

/**
 * Colours for x86-64 in Intel syntax as GNU as reads it (spec 011, FR-008):
 * an instruction or a register is a keyword or a type, directives start with
 * a dot, comments with # or ;.
 */
export const asmLanguage: languages.IMonarchLanguage = {
	ignoreCase: true,
	registers,
	sizes,
	tokenizer: {
		root: [
			[/[#;].*$/, 'comment'],
			[/"([^"\\]|\\.)*"/, 'string'],
			[/'([^'\\]|\\.)'/, 'string'],
			[/^\s*[A-Za-z_.$][\w.$]*:/, 'type.identifier'],
			[/^\s*\d+:/, 'type.identifier'],
			[/\.[A-Za-z_][\w]*/, 'keyword.directive'],
			[/0[xX][0-9a-fA-F]+|0[bB][01]+|\d+[fb]?\b/, 'number'],
			[/[A-Za-z_][\w]*/, { cases: { '@registers': 'type', '@sizes': 'keyword', '@default': 'identifier' } }],
			[/[[\]+\-*,:]/, 'delimiter']
		]
	}
};

/** The first word of a line that holds an instruction is its mnemonic. */
export const asmConfiguration: languages.LanguageConfiguration = {
	comments: { lineComment: '#' },
	brackets: [['[', ']']],
	autoClosingPairs: [
		{ open: '[', close: ']' },
		{ open: '"', close: '"' }
	]
};
