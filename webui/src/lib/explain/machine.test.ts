import { describe, expect, it } from 'vitest';
import { load, run, STACK_TOP } from './machine.js';

describe('the machine of the explainers', () => {
	it('keeps the parts of a register as the processor does', () => {
		const s = run('mov rax, -1\nmov al, 0x12\nmov ax, 0x3456\nmov eax, 7');
		expect(s[1]!.regs.rax).toBe((1n << 64n) - 1n);
		expect(s[2]!.regs.rax).toBe(0xffffffffffffff12n);
		expect(s[3]!.regs.rax).toBe(0xffffffffffff3456n);
		// A write to eax clears the upper half.
		expect(s[4]!.regs.rax).toBe(7n);
		expect(s.at(-1)!.line).toBe(-1);
	});

	it('sets the flags of cmp, and jumps by them, signed and unsigned', () => {
		const s = run('mov rax, -1\nmov rbx, 1\ncmp rax, rbx\njl less\nmov rcx, 2\nless:\njb below\nmov rdx, 3\nbelow:');
		const after = s[3]!;
		expect(after.flags).toEqual({ ZF: false, SF: true, CF: false, OF: false });
		expect(s.at(-1)!.regs.rcx).toBe(0n); // jl was taken: -1 < 1 signed
		expect(s.at(-1)!.regs.rdx).toBe(3n); // jb was not: -1 is huge unsigned
	});

	it('calls and returns over the stack, with a frame', () => {
		const prog = `mov rdi, 5
call twice
mov rbx, rax
jmp end
twice:
push rbp
mov rbp, rsp
sub rsp, 16
mov qword ptr [rbp - 8], rdi
mov rax, qword ptr [rbp - 8]
add rax, rax
leave
ret
end:`;
		const s = run(prog);
		const inside = s.find((x) => x.says.startsWith('sub rsp'))!;
		expect(inside.regs.rsp).toBe(STACK_TOP - 8n - 8n - 16n);
		expect(load(inside.memory, STACK_TOP - 8n)).toBe(2n); // the line to come back to
		expect(s.at(-1)!.regs.rbx).toBe(10n);
		expect(s.at(-1)!.regs.rsp).toBe(STACK_TOP);
	});

	it('addresses memory with base, index, scale and displacement', () => {
		const s = run('mov qword ptr [rdi + rcx*8 + 16], 42\nlea rax, [rdi + rcx*8 + 16]\nmov rbx, qword ptr [rax]', { rdi: 0x1000n, rcx: 2n });
		expect(s.at(-1)!.regs.rax).toBe(0x1020n);
		expect(s.at(-1)!.regs.rbx).toBe(42n);
	});

	it('writes and ends with system calls', () => {
		const s = run('mov qword ptr [rsi], 0x0a48\nmov rax, 1\nmov rdi, 1\nmov rdx, 2\nsyscall\nmov rax, 60\nmov rdi, 3\nsyscall\nmov rbx, 9', { rsi: 0x100n });
		expect(s.at(-1)!.output).toBe('H\n');
		expect(s.at(-1)!.exit).toBe(3);
		expect(s.at(-1)!.regs.rbx).toBe(0n);
	});

	it('reads memory byte by byte, little endian', () => {
		const s = run('mov qword ptr [rdi], 0x0000000b0000000a\nmov eax, dword ptr [rdi + 4]', { rdi: 0x1000n });
		expect(s.at(-1)!.regs.rax).toBe(0xbn);
	});
});
