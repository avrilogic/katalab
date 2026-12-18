/**
 * The programs of the explainers of the assembly course (spec 011, story 4)
 * and what the pages show of them. They run on the machine of machine.ts,
 * in the browser; asm-explainers.test.ts holds the texts against it.
 */
import { run, STACK_TOP, type MachineState, type Reg } from './machine.js';

const hex = (v: bigint) => '0x' + v.toString(16);

// --- What is in a register?

export const registerStarts = [
	{ id: 'ones', name: 'All bits set', value: -1n },
	{ id: 'bytes', name: '0x1122334455667788', value: 0x1122334455667788n }
] as const;

export function registerProgram(start: bigint): string {
	return `mov rax, ${start < 0n ? '-1' : hex(start)}    # all 64 bits
mov al, 0x12        # the lowest 8 bits
mov ax, 0x3456      # the lowest 16 bits
mov ah, 0x99        # bits 8 to 15
mov eax, 7          # 32 bits: the upper half is cleared
mov r8, rax         # a copy in r8`;
}

/** The eight bytes of a register, the highest first, and which of them the last step changed. */
export function bytesOf(now: bigint, before: bigint): { byte: string; changed: boolean }[] {
	return Array.from({ length: 8 }, (_, i) => {
		const shift = BigInt(8 * (7 - i));
		const b = (now >> shift) & 0xffn,
			was = (before >> shift) & 0xffn;
		return { byte: b.toString(16).padStart(2, '0'), changed: b !== was };
	});
}

// --- What happens on the stack in a call?

export const frameArguments = [
	{ id: '5', name: 'twice(5)' },
	{ id: '21', name: 'twice(21)' },
	{ id: '-3', name: 'twice(-3)' }
] as const;

export function frameProgram(arg: string): string {
	return `main:
    mov rdi, ${arg}           # the argument
    call twice
    mov rbx, rax        # the result
    jmp done
twice:
    push rbp            # save the caller's frame
    mov rbp, rsp        # our frame starts here
    sub rsp, 16         # room for locals
    mov qword ptr [rbp - 8], rdi
    mov rax, qword ptr [rbp - 8]
    add rax, rax
    leave               # mov rsp, rbp and pop rbp
    ret
done:`;
}

/** What each word of the stack is, by address, for the stack frame. */
export function frameLabels(): Map<bigint, string> {
	return new Map([
		[STACK_TOP - 8n, 'return address'],
		[STACK_TOP - 16n, 'saved rbp'],
		[STACK_TOP - 24n, 'local [rbp - 8]'],
		[STACK_TOP - 32n, 'room [rbp - 16]']
	]);
}

// --- Where do the arguments of a function go?

export const argumentRegisters: Reg[] = ['rdi', 'rsi', 'rdx', 'rcx', 'r8', 'r9'];
export const argumentCounts = [1, 2, 3, 4, 5, 6].map((n) => ({ id: String(n), name: String(n) }));

export function callProgram(count: number): string {
	const args = argumentRegisters.slice(0, count);
	return [
		...args.map((r, i) => `mov ${r}, ${(i + 1) * 10}`.padEnd(20) + `# argument ${i + 1}`),
		'call sum',
		'jmp done',
		'sum:',
		`    mov rax, ${args[0]}`.padEnd(20) + '# the result goes into rax',
		...args.slice(1).map((r) => `    add rax, ${r}`),
		'    ret',
		'done:'
	].join('\n');
}

// --- How does cmp decide a jump?

export const compareLeft = [
	{ id: '5', name: '5', value: 5n },
	{ id: '-1', name: '-1', value: -1n },
	{ id: 'max', name: '2⁶³ − 1', value: (1n << 63n) - 1n },
	{ id: '0', name: '0', value: 0n }
] as const;
export const compareRight = [
	{ id: '5', name: '5', value: 5n },
	{ id: '1', name: '1', value: 1n },
	{ id: '-1', name: '-1', value: -1n }
] as const;

export function compareProgram(a: bigint, b: bigint): string {
	const lit = (v: bigint) => (v < 0n ? String(v) : hex(v));
	return `mov rax, ${lit(a)}
mov rbx, ${lit(b)}
cmp rax, rbx        # rax - rbx, only the flags are kept`;
}

/** The conditional jumps the page lists, with how they read the flags. */
export const jumps = [
	{ name: 'je', reads: 'ZF', means: 'equal', test: (f: MachineState['flags']) => f.ZF },
	{ name: 'jne', reads: 'not ZF', means: 'not equal', test: (f: MachineState['flags']) => !f.ZF },
	{ name: 'jl', reads: 'SF ≠ OF', means: 'less, signed', test: (f: MachineState['flags']) => f.SF !== f.OF },
	{ name: 'jg', reads: 'not ZF and SF = OF', means: 'greater, signed', test: (f: MachineState['flags']) => !f.ZF && f.SF === f.OF },
	{ name: 'jb', reads: 'CF', means: 'below, unsigned', test: (f: MachineState['flags']) => f.CF },
	{ name: 'ja', reads: 'not CF and not ZF', means: 'above, unsigned', test: (f: MachineState['flags']) => !f.CF && !f.ZF }
] as const;

// --- How does an instruction find its memory?

export const indexes = [0, 1, 2, 3].map((n) => ({ id: String(n), name: String(n) }));
export const forms = [
	{ id: 'longs', name: 'long[]: [rdi + rcx*8]', operand: '[rdi + rcx*8]', size: 8 },
	{ id: 'ints', name: 'int[]: [rdi + rcx*4]', operand: 'dword ptr [rdi + rcx*4]', size: 4 },
	{ id: 'field', name: 'second field: [rdi + rcx*8 + 8]', operand: '[rdi + rcx*8 + 8]', size: 8 }
] as const;
export const ARRAY = 0x1000n;

export function addressProgram(index: string, form: (typeof forms)[number]): string {
	return `mov qword ptr [rdi], 0x0000000b0000000a
mov qword ptr [rdi + 8], 0x0000000d0000000c
mov qword ptr [rdi + 16], 0x0000000f0000000e
mov qword ptr [rdi + 24], 0x0000001100000010
mov rcx, ${index}          # the index
lea rdx, ${form.operand.replace('dword ptr ', '')}    # the address alone
mov ${form.size === 4 ? 'eax' : 'rax'}, ${form.operand}`;
}

// --- How does a program talk to the kernel?

export const exitCodes = [
	{ id: '0', name: 'exit(0)' },
	{ id: '1', name: 'exit(1)' },
	{ id: '42', name: 'exit(42)' }
] as const;

export function syscallProgram(code: string): string {
	return `mov qword ptr [rsi], 0x0a2149482020   # the bytes of "  HI!\\n"
mov rax, 1          # write
mov rdi, 1          # to standard output
mov rdx, 6          # 6 bytes from the address in rsi
syscall
mov rax, 60         # exit
mov rdi, ${code}
syscall
mov rbx, 1          # never runs`;
}

/** Every state of a program of the explainers. */
export const statesOf = (source: string, start: Partial<Record<Reg, bigint>> = {}) => run(source, start);
