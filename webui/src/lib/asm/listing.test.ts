import { describe, expect, it } from 'vitest';
import { demangle, parse } from './listing.js';

// What gcc -S -masm=intel -g1 writes for a small C file, shortened.
const gcc = `	.file	"exercise.c"
	.intel_syntax noprefix
	.text
.Ltext0:
	.file 0 "/tmp" "exercise.c"
	.globl	twice
	.type	twice, @function
twice:
.LFB0:
	.file 1 "exercise.c"
	.loc 1 2 22
	push	rbp
	mov	rbp, rsp
	.loc 1 3 12
	lea	eax, [rdi+rdi]	# tmp, x
	.loc 1 4 1
	pop	rbp
	ret
.LFE0:
	.size	twice, .-twice
	.globl	main
main:
	.loc 1 6 16
	mov	edi, 21
	call	twice
	.loc 1 7 5
	test	eax, eax
	jne	.L4
	.loc 1 8 1
.L4:
	ret
	.section	.note.GNU-stack,"",@progbits
`;

describe('the listing of "Show the assembly"', () => {
	it('keeps the instructions with their source lines and hides directives', () => {
		const l = parse(gcc);
		expect(l.lines.map((x) => x.text)).toEqual([
			'twice:',
			'    push rbp',
			'    mov rbp, rsp',
			'    lea eax, [rdi+rdi]',
			'    pop rbp',
			'    ret',
			'main:',
			'    mov edi, 21',
			'    call twice',
			'    test eax, eax',
			'    jne .L4',
			'.L4:',
			'    ret'
		]);
		expect(l.lines[3]!.source).toBe(3);
		expect(l.bySource.get(2)).toEqual([1, 2]);
		expect(l.bySource.get(6)).toEqual([7, 8]);
	});

	it('leaves out functions without a line of the learner, and unused labels', () => {
		const l = parse(`	.file 1 "exercise.rs"
	.file 2 "/rustc/abc/library/core/src/fmt/mod.rs"
_ZN4core3fmt9Arguments9new_const17h0123456789abcdefE:
	.loc 2 10 5
	mov rax, rdi
	ret
_ZN8exercise4main17hfedcba9876543210E:
.Lfunc_begin1:
	.loc 1 2 5
	call _ZN4core3fmt9Arguments9new_const17h0123456789abcdefE
	ret
`);
		expect(l.lines.map((x) => x.text)).toEqual(['exercise::main:', '    call core::fmt::Arguments::new_const', '    ret']);
	});

	it('reads legacy Rust names', () => {
		expect(demangle('_ZN8exercise4main17hfedcba9876543210E')).toBe('exercise::main');
		expect(demangle('_ZN52_$LT$exercise..Point$u20$as$u20$core..fmt..Debug$GT$3fmt17h0123456789abcdefE')).toBe(
			'<exercise::Point as core::fmt::Debug>::fmt'
		);
		expect(demangle('main')).toBe('main');
	});
});
