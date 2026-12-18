// The registers and common instructions of three processors side by side.
// What a compiler can confirm (which registers carry arguments, which a
// function saves, what the instructions are) is recorded, and
// platforms.test.ts holds the lists here against it.
import { example } from './examples.js';
import recorded from './recorded.json' with { type: 'json' };

export const platforms = [
	{ id: 'x86', name: 'x86-64', note: 'Intel, AMD' },
	{ id: 'arm', name: 'ARM64', note: 'AArch64' },
	{ id: 'riscv', name: 'RISC-V', note: 'RV64' }
] as const;
export type PlatformId = (typeof platforms)[number]['id'];

/** What a register can be for, named the same on every platform. */
export const jobs = {
	arg1: '1st argument',
	arg2: '2nd argument',
	arg3: '3rd argument',
	arg4: '4th argument',
	arg5: '5th argument',
	arg6: '6th argument',
	arg7: '7th argument',
	arg8: '8th argument',
	result: 'Result',
	result2: 'Second half of a 16 byte result',
	number: 'Number of a system call',
	stack: 'Stack pointer',
	frame: 'Frame pointer',
	back: 'Return address',
	next: 'Place in the program',
	flags: 'Flags',
	zero: 'Always zero'
} as const;
export type Job = keyof typeof jobs;

/** What a platform does where it has no register for a job. */
const instead: Partial<Record<PlatformId, Partial<Record<Job, string>>>> = {
	x86: {
		arg7: 'on the stack',
		arg8: 'on the stack',
		back: 'on the stack, call puts it there',
		zero: 'none, xor eax, eax makes one'
	},
	riscv: { flags: 'none, branches compare by themselves' }
};

export const groups = [
	{ id: 'calls', name: 'Arguments and result', about: 'A called function may change them.' },
	{ id: 'free', name: 'Free to use', about: 'A called function may change them.' },
	{ id: 'kept', name: 'Kept across a call', about: 'A function that uses one must give it back as it was.' },
	{ id: 'special', name: 'With a fixed job', about: 'Not for just any value.' }
] as const;
export type Group = (typeof groups)[number]['id'];

export interface Register {
	/** Its name in full width. */
	id: string;
	name: string;
	group: Group;
	/** Its names by width in bits, the widest first. */
	parts: { name: string; bits: number }[];
	jobs: Job[];
	says: string;
}

const list = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, i) => from + i);
const register = (group: Group, parts: [string, number][], says: string, ...does: Job[]): Register => ({
	id: parts[0]![0],
	name: parts[0]![0],
	group,
	parts: parts.map(([name, bits]) => ({ name, bits })),
	jobs: does,
	says
});

const legacy = (x: string): [string, number][] => [[`r${x}x`, 64], [`e${x}x`, 32], [`${x}x`, 16], [`${x}l`, 8]];
const index = (x: string): [string, number][] => [[`r${x}`, 64], [`e${x}`, 32], [x, 16], [`${x}l`, 8]];
const high = (n: number): [string, number][] => [[`r${n}`, 64], [`r${n}d`, 32], [`r${n}w`, 16], [`r${n}b`, 8]];
const arm = (n: number): [string, number][] => [[`x${n}`, 64], [`w${n}`, 32]];
const nth = (n: number) => `arg${n}` as Job;
const saved = 'Holds a value over a call. Who wants to use it saves the old value on the stack first and puts it back before returning.';

export const registers: Record<PlatformId, Register[]> = {
	x86: [
		register('calls', index('di'), 'Carries the first argument. The string instructions write to the address in it.', 'arg1'),
		register('calls', index('si'), 'Carries the second argument. The string instructions read from the address in it.', 'arg2'),
		register('calls', legacy('d'), 'Carries the third argument. mul leaves the upper half of its product here and div the remainder.', 'arg3', 'result2'),
		register('calls', legacy('c'), 'Carries the fourth argument. A shift by a variable amount takes the amount from cl. A system call overwrites it.', 'arg4'),
		register('calls', high(8), 'Carries the fifth argument.', 'arg5'),
		register('calls', high(9), 'Carries the sixth argument. From the seventh on they lie on the stack.', 'arg6'),
		register('calls', legacy('a'), 'Carries the result. Bits 8 to 15 have a name too: ah. For a system call it holds the number of the call, and then the answer.', 'result', 'number'),
		register('free', high(10), 'For values in between. A system call takes its fourth argument here instead of in rcx.'),
		register('free', high(11), 'For values in between. A system call overwrites it.'),
		register('kept', legacy('b'), saved),
		...list(12, 15).map((n) => register('kept', high(n), saved)),
		register('special', index('sp'), 'Points at the top of the stack. push and call make it smaller, pop and ret larger. A multiple of 16 at every call.', 'stack'),
		register('special', index('bp'), 'Points at the frame of the running function, if the compiler keeps one; else one more register for values. In both cases a function must give it back.', 'frame'),
		register('special', [['rip', 64]], 'The address of the next instruction. Only jumps, calls and returns change it; [rip + name] reads memory relative to it.', 'next'),
		register('special', [['rflags', 64]], 'What the last calculation or comparison was like: zero, negative, carry, overflow. Most arithmetic sets it, conditional jumps read it.', 'flags')
	],
	arm: [
		register('calls', arm(0), 'Carries the first argument and the result.', 'arg1', 'result'),
		register('calls', arm(1), 'Carries the second argument, and the second half of a result of 16 bytes.', 'arg2', 'result2'),
		...list(2, 7).map((n) =>
			register('calls', arm(n), n === 7 ? 'Carries argument 8. From the ninth on they lie on the stack.' : `Carries argument ${n + 1}.`, nth(n + 1))
		),
		register('free', arm(8), 'Holds the address for a result too large for registers. For a system call on Linux it holds the number of the call.', 'number'),
		...list(9, 15).map((n) => register('free', arm(n), 'For values in between.')),
		...list(16, 17).map((n) => register('free', arm(n), `Also called ip${n - 16}. The linker may use it for a jump that is too far for one instruction, so it can change in any call.`)),
		...list(19, 28).map((n) => register('kept', arm(n), saved)),
		register('special', [['sp', 64], ['wsp', 32]], 'Points at the top of the stack. A call does not move it, the function does. It must be a multiple of 16 whenever it is used as an address.', 'stack'),
		register('special', arm(29), 'Also called fp. Points at the frame of the running function; a function must give it back.', 'frame'),
		register('special', arm(30), 'Also called lr, the link register. bl writes the return address here, not onto the stack, and ret jumps to it. A function that calls another one saves it first.', 'back'),
		register('special', [['xzr', 64], ['wzr', 32]], 'Reads as zero, and what is written to it is gone. In the machine code it has the same number 31 as sp; the instruction decides which one is meant.', 'zero'),
		register('special', arm(18), 'Belongs to the platform. Windows and Apple use it themselves; leave it alone in code that should run everywhere.'),
		register('special', [['pc', 64]], 'The address of the running instruction. It cannot be written like the others, only by branches.', 'next'),
		register('special', [['nzcv', 64]], 'The four flags: negative, zero, carry, overflow. Only instructions that say so set them: cmp, adds, subs.', 'flags')
	],
	riscv: [
		register('calls', [['a0', 64]], 'Number x10. Carries the first argument and the result.', 'arg1', 'result'),
		register('calls', [['a1', 64]], 'Number x11. Carries the second argument, and the second half of a result of 16 bytes.', 'arg2', 'result2'),
		...list(2, 6).map((n) => register('calls', [[`a${n}`, 64]], `Number x${n + 10}. Carries argument ${n + 1}.`, nth(n + 1))),
		register('calls', [['a7', 64]], 'Number x17. Carries argument 8; from the ninth on they lie on the stack. For a system call it holds the number of the call.', 'arg8', 'number'),
		...list(0, 6).map((n) => register('free', [[`t${n}`, 64]], `Number x${n < 3 ? n + 5 : n + 25}. For values in between.`)),
		...list(1, 11).map((n) => register('kept', [[`s${n}`, 64]], `Number x${n < 2 ? 9 : n + 16}. ${saved}`)),
		register('special', [['sp', 64]], 'Number x2. Points at the top of the stack. A call does not move it, the function does, by multiples of 16.', 'stack'),
		register('special', [['s0', 64]], 'Number x8, also called fp. Points at the frame, if the compiler keeps one; else one more register to keep values in. In both cases a function must give it back.', 'frame'),
		register('special', [['ra', 64]], 'Number x1. call writes the return address here, not onto the stack, and ret jumps to it. A function that calls another one saves it first.', 'back'),
		register('special', [['zero', 64]], 'Number x0. Reads as zero, and what is written to it is gone. That saves instructions: beqz is beq with this register, neg is a subtraction from it.', 'zero'),
		register('special', [['gp', 64]], 'Number x3, the global pointer. The linker uses it to reach global variables with short instructions.'),
		register('special', [['tp', 64]], 'Number x4, the thread pointer. Points at the variables that each thread has for itself.'),
		register('special', [['pc', 64]], 'The address of the running instruction. Only jumps and branches change it; auipc reads it.', 'next')
	]
};

/** What does a job on each platform: a register, or what happens instead. */
export function whoDoes(job: Job): { platform: PlatformId; name: string; register?: string; instead?: string }[] {
	return platforms.map((p) => {
		const found = registers[p.id].find((r) => r.jobs.includes(job));
		return found ? { platform: p.id, name: p.name, register: found.id } : { platform: p.id, name: p.name, instead: instead[p.id]?.[job] };
	});
}

/** The same question on each platform, in the order of `platforms`. */
export const compared: { what: string; answers: [string, string, string] }[] = [
	{ what: 'Registers for whole numbers', answers: ['16', '31, and one that is always zero', '31, and one that is always zero'] },
	{ what: 'Names for a part', answers: ['rax 64, eax 32, ax 16, al 8 bits', 'x0 64, w0 32 bits', 'none, the instruction says how much: add or addw'] },
	{ what: 'A result of 32 bits', answers: ['clears the upper half', 'clears the upper half', 'fills the upper half with its sign'] },
	{ what: 'Arguments', answers: ['rdi, rsi, rdx, rcx, r8, r9', 'x0 to x7', 'a0 to a7'] },
	{ what: 'Result', answers: ['rax', 'x0', 'a0'] },
	{ what: 'A function must give back', answers: ['rbx, rbp, r12 to r15, rsp', 'x19 to x28, x29, sp', 's0 to s11, sp'] },
	{ what: 'A call leaves the return address', answers: ['on the stack', 'in x30 (lr)', 'in ra'] },
	{ what: 'Comparing', answers: ['sets flags, as most arithmetic does', 'sets flags, only if asked to', 'has no flags, the branch compares'] },
	{ what: 'Length of an instruction', answers: ['1 to 15 bytes', 'always 4 bytes', '4 bytes, 2 for common ones'] },
	{ what: 'Numbers with a point: arguments', answers: ['xmm0 to xmm7', 'v0 to v7', 'fa0 to fa7'] },
	{ what: 'Numbers with a point: kept in a call', answers: ['none', 'the lower 8 bytes of v8 to v15', 'fs0 to fs11'] },
	{
		what: 'A system call on Linux',
		answers: ['number in rax, then rdi, rsi, rdx, r10, r8, r9', 'number in x8, then x0 to x5', 'number in a7, then a0 to a5']
	},
	{ what: 'The number of write on Linux', answers: ['1', '64', '64'] }
];

export const operations: { id: string; name: string; note?: string }[] = [
	{ id: 'copy', name: 'Copy a register' },
	{ id: 'constant', name: 'Put in a number' },
	{ id: 'load', name: 'Load 8 bytes', note: 'from an address plus 8' },
	{ id: 'store', name: 'Store 8 bytes', note: 'at an address plus 8' },
	{ id: 'byte', name: 'Load one byte', note: 'the rest becomes zero' },
	{ id: 'element', name: 'Load an element', note: 'of an array of 8 byte values' },
	{ id: 'global', name: 'Address of a global' },
	{ id: 'add', name: 'Add' },
	{ id: 'subtract', name: 'Subtract' },
	{ id: 'multiply', name: 'Multiply' },
	{ id: 'shift', name: 'Shift left by 3', note: 'times 8' },
	{ id: 'less', name: 'Jump if less', note: 'signed' },
	{ id: 'zero', name: 'Jump if zero' },
	{ id: 'jump', name: 'Jump' },
	{ id: 'call', name: 'Call a function' },
	{ id: 'return', name: 'Return' },
	{ id: 'push', name: 'Push a register', note: 'ARM64 and RISC-V move sp by 16 to keep it aligned' },
	{ id: 'pop', name: 'Pop a register' },
	{ id: 'syscall', name: 'System call' }
];

/** The pieces of arch_ops, as the assembler has read them. */
const pieces = Object.fromEntries(
	platforms.map((p) => [
		p.id,
		Object.fromEntries(
			example(`arch_ops.${p.id}.s`)
				.split(/^op_/m)
				.slice(1)
				.map((x) => [x.slice(0, x.indexOf(':')), x.trimEnd().split('\n').slice(1).map((l) => l.trim()).join('\n')])
		)
	])
) as Record<PlatformId, Record<string, string>>;

export const instructionsFor = (op: string, platform: PlatformId) => pieces[platform][op]!;
export const bytesFor = (op: string, platform: PlatformId) => (recorded.processors[platform].bytes as Record<string, number>)[op]!;

export const functions = [
	{
		id: 'larger',
		name: 'A decision',
		says: {
			x86: 'cmp sets the flags, and cmovg copies only if they say greater. No jump at all.',
			arm: 'The same idea in one instruction less: csel picks one of two registers by the flags.',
			riscv: 'No flags: blt compares the two registers itself and jumps over the copy.'
		}
	},
	{
		id: 'sum',
		name: 'A loop over an array',
		says: {
			x86: 'One instruction loads from memory and adds. The address is the base plus 8 times the index.',
			arm: 'Only loads and stores touch memory, so ldr comes before add. It moves the address on by 8 in the same step, and subs counts down and sets the flags.',
			riscv: 'Only loads and stores touch memory. The compiler computes the end of the array in front of the loop, and bne compares the address with it.'
		}
	},
	{
		id: 'call',
		name: 'A call in between',
		says: {
			x86: 'a must survive the call, so it goes into rbx, whose old value is pushed first. The return address is on the stack anyway.',
			arm: 'a goes into x19. The call overwrites x30 with its own return address, so the old one is saved too, both with one stp.',
			riscv: 'a goes into s0. There is no push: sp moves first, then sd stores ra and s0 one by one.'
		}
	}
] as const;

export const codeFor = (id: (typeof functions)[number]['id'], platform: PlatformId) => recorded.processors[platform].code[id];
/** What clang says about Windows on x86-64. */
export const onWindows = recorded.processors.windows;
