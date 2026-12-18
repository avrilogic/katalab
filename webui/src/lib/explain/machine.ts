/**
 * A very small x86-64 machine for the explainers of the assembly course
 * (spec 011, story 4): it runs a few instructions in Intel syntax, as they are
 * written on the page, and keeps every state, so that the page can step
 * through them. It knows only what the explainers use; the exercises run on
 * the real processor in the runner.
 */

export const names64 = ['rax', 'rbx', 'rcx', 'rdx', 'rsi', 'rdi', 'rbp', 'rsp', 'r8', 'r9', 'r10', 'r11', 'r12', 'r13', 'r14', 'r15'] as const;
export type Reg = (typeof names64)[number];

/** The parts of a register: name → its register, offset in bits, width in bits. */
const parts: Record<string, [Reg, number, number]> = {};
const legacy: [Reg, string, string, string, string?][] = [
	['rax', 'eax', 'ax', 'al', 'ah'],
	['rbx', 'ebx', 'bx', 'bl', 'bh'],
	['rcx', 'ecx', 'cx', 'cl', 'ch'],
	['rdx', 'edx', 'dx', 'dl', 'dh'],
	['rsi', 'esi', 'si', 'sil'],
	['rdi', 'edi', 'di', 'dil'],
	['rbp', 'ebp', 'bp', 'bpl'],
	['rsp', 'esp', 'sp', 'spl']
];
for (const [r, d, w, b, h] of legacy) {
	parts[r] = [r, 0, 64];
	parts[d] = [r, 0, 32];
	parts[w] = [r, 0, 16];
	parts[b] = [r, 0, 8];
	if (h) parts[h] = [r, 8, 8];
}
for (let n = 8; n <= 15; n++) {
	const r = `r${n}` as Reg;
	parts[r] = [r, 0, 64];
	parts[`${r}d`] = [r, 0, 32];
	parts[`${r}w`] = [r, 0, 16];
	parts[`${r}b`] = [r, 0, 8];
}

const MASK = (1n << 64n) - 1n;
const mask = (bits: number) => (1n << BigInt(bits)) - 1n;
const signed = (v: bigint, bits: number) => (v >= 1n << BigInt(bits - 1) ? v - (1n << BigInt(bits)) : v);

export interface Flags {
	ZF: boolean;
	SF: boolean;
	CF: boolean;
	OF: boolean;
}

export interface MachineState {
	/** The index of the next instruction in the program's lines; -1 when it has ended. */
	line: number;
	regs: Record<Reg, bigint>;
	flags: Flags;
	/** Bytes of memory by address: the stack and the data of the program. */
	memory: Map<bigint, number>;
	/** What the program wrote with the system call write. */
	output: string;
	/** Set once the program ended with exit. */
	exit?: number;
	/** What the last instruction did, in words. */
	says: string;
	/** The registers, flags and addresses the last instruction changed. */
	changed: Set<string>;
}

type Operand = { kind: 'reg'; name: string } | { kind: 'imm'; value: bigint } | { kind: 'mem'; base?: string; index?: string; scale: number; disp: bigint; size: number } | { kind: 'label'; name: string };

interface Instruction {
	op: string;
	args: Operand[];
	text: string;
}

/** The start of the stack in the explainers: an address that reads well. */
export const STACK_TOP = 0x7ff0n;

function operand(t: string): Operand {
	t = t.trim();
	const sized = /^(byte|word|dword|qword)\s+ptr\s+/i.exec(t);
	const size = sized ? { byte: 1, word: 2, dword: 4, qword: 8 }[sized[1]!.toLowerCase() as 'byte']! : 8;
	if (sized) t = t.slice(sized[0].length);
	if (t.startsWith('[') && t.endsWith(']')) {
		let base: string | undefined, index: string | undefined;
		let scale = 1,
			disp = 0n;
		for (const m of t.slice(1, -1).replace(/\s+/g, '').matchAll(/([+-]?)([^+-]+)/g)) {
			const [, sign, term] = m;
			if (/^\w+\*\d$/.test(term!)) {
				[index, scale] = [term!.split('*')[0]!, Number(term!.split('*')[1])];
			} else if (term! in parts) {
				base = term;
			} else {
				disp += (sign === '-' ? -1n : 1n) * BigInt(term!);
			}
		}
		return { kind: 'mem', base, index, scale, disp, size };
	}
	if (t in parts) return { kind: 'reg', name: t };
	if (/^-?(0x[0-9a-f]+|\d+)$/i.test(t)) return { kind: 'imm', value: t.startsWith('-') ? -BigInt(t.slice(1)) : BigInt(t) };
	return { kind: 'label', name: t };
}

/** Reads a program: one instruction or label per line, comments after #. */
export function parse(source: string): { lines: string[]; code: (Instruction | undefined)[]; labels: Map<string, number> } {
	const lines = source.split('\n');
	const labels = new Map<string, number>();
	const code = lines.map((l, i) => {
		const t = l.replace(/#.*$/, '').trim();
		if (!t) return undefined;
		if (t.endsWith(':')) {
			labels.set(t.slice(0, -1), i);
			return undefined;
		}
		const [op, ...rest] = t.split(/\s+/);
		const joined = rest.join(' ');
		const args = joined ? joined.split(/,(?![^[]*\])/).map(operand) : [];
		return { op: op!.toLowerCase(), args, text: t };
	});
	return { lines, code, labels };
}

const hex = (v: bigint) => '0x' + (v & MASK).toString(16);

/** Reads `size` bytes at an address, little endian; bytes nobody wrote are 0. */
export function load(memory: Map<bigint, number>, at: bigint, size = 8): bigint {
	let v = 0n;
	for (let i = size - 1; i >= 0; i--) v = (v << 8n) | BigInt(memory.get(at + BigInt(i)) ?? 0);
	return v;
}

/** Whether any of the bytes of a word was written. */
export const known = (memory: Map<bigint, number>, at: bigint, size = 8) =>
	Array.from({ length: size }, (_, i) => memory.has(at + BigInt(i))).some(Boolean);

function store(memory: Map<bigint, number>, at: bigint, v: bigint, size: number) {
	for (let i = 0; i < size; i++) memory.set(at + BigInt(i), Number((v >> BigInt(8 * i)) & 0xffn));
}

/** Runs a program from its first line and returns every state, the first one before anything ran. */
export function run(source: string, start: Partial<Record<Reg, bigint>> = {}, most = 200): MachineState[] {
	const { code, labels } = parse(source);
	const regs = Object.fromEntries(names64.map((r) => [r, 0n])) as Record<Reg, bigint>;
	Object.assign(regs, { rsp: STACK_TOP }, start);
	let s: MachineState = {
		line: next(code, 0),
		regs,
		flags: { ZF: false, SF: false, CF: false, OF: false },
		memory: new Map(),
		output: '',
		says: 'Before the first instruction.',
		changed: new Set()
	};
	const out = [s];
	while (s.line >= 0 && out.length < most) {
		s = step(s, code, labels);
		out.push(s);
	}
	return out;
}

function next(code: (Instruction | undefined)[], from: number): number {
	for (let i = from; i < code.length; i++) if (code[i]) return i;
	return -1;
}

function step(prev: MachineState, code: (Instruction | undefined)[], labels: Map<string, number>): MachineState {
	const ins = code[prev.line]!;
	const s: MachineState = { ...prev, regs: { ...prev.regs }, flags: { ...prev.flags }, memory: new Map(prev.memory), changed: new Set() };
	let to = next(code, prev.line + 1);
	const address = (m: Extract<Operand, { kind: 'mem' }>) =>
		((m.base ? s.regs[parts[m.base]![0]] : 0n) + (m.index ? s.regs[parts[m.index]![0]] * BigInt(m.scale) : 0n) + m.disp) & MASK;
	const read = (o: Operand): bigint => {
		if (o.kind === 'imm') return o.value & MASK;
		if (o.kind === 'reg') {
			const [r, off, bits] = parts[o.name]!;
			return (s.regs[r] >> BigInt(off)) & mask(bits);
		}
		if (o.kind === 'mem') return load(s.memory, address(o), o.size);
		return BigInt(labels.get(o.name) ?? 0);
	};
	const width = (o: Operand) => (o.kind === 'reg' ? parts[o.name]![2] : o.kind === 'mem' ? o.size * 8 : 64);
	const write = (o: Operand, v: bigint) => {
		if (o.kind === 'reg') {
			const [r, off, bits] = parts[o.name]!;
			// A write to a 32-bit register clears the upper half; smaller ones keep the rest.
			s.regs[r] = bits === 32 ? v & mask(32) : bits === 64 ? v & MASK : (s.regs[r] & ~(mask(bits) << BigInt(off)) & MASK) | ((v & mask(bits)) << BigInt(off));
			s.changed.add(r);
		} else if (o.kind === 'mem') {
			const a = address(o);
			store(s.memory, a, v, o.size);
			s.changed.add(hex(a));
		}
	};
	const push = (v: bigint) => {
		s.regs.rsp -= 8n;
		store(s.memory, s.regs.rsp, v, 8);
		s.changed.add('rsp').add(hex(s.regs.rsp));
	};
	const pop = () => {
		const v = load(s.memory, s.regs.rsp);
		s.regs.rsp += 8n;
		s.changed.add('rsp');
		return v;
	};
	const setFlags = (result: bigint, bits: number, cf: boolean, of: boolean) => {
		const r = result & mask(bits);
		const f = { ZF: r === 0n, SF: (r >> BigInt(bits - 1)) === 1n, CF: cf, OF: of };
		for (const k of ['ZF', 'SF', 'CF', 'OF'] as const) if (f[k] !== s.flags[k]) s.changed.add(k);
		s.flags = f;
	};
	const sub = (a: bigint, b: bigint, bits: number) => {
		const r = (a - b) & mask(bits);
		setFlags(r, bits, a < b, (signed(a, bits) - signed(b, bits)) !== signed(r, bits));
		return r;
	};
	const taken = (cc: string) =>
		({
			e: s.flags.ZF,
			z: s.flags.ZF,
			ne: !s.flags.ZF,
			nz: !s.flags.ZF,
			l: s.flags.SF !== s.flags.OF,
			ge: s.flags.SF === s.flags.OF,
			g: !s.flags.ZF && s.flags.SF === s.flags.OF,
			le: s.flags.ZF || s.flags.SF !== s.flags.OF,
			b: s.flags.CF,
			ae: !s.flags.CF,
			a: !s.flags.CF && !s.flags.ZF,
			be: s.flags.CF || s.flags.ZF
		})[cc];
	const [a, b] = ins.args;
	switch (ins.op) {
		case 'mov':
			write(a!, read(b!));
			s.says = `${ins.text}: ${a!.kind === 'reg' ? a.name : 'memory'} becomes ${hex(read(b!))}.`;
			break;
		case 'lea':
			write(a!, address(b as Extract<Operand, { kind: 'mem' }>));
			s.says = `${ins.text}: the address is computed, nothing is read.`;
			break;
		case 'add': {
			const w = width(a!);
			const x = read(a!),
				y = read(b!) & mask(w),
				r = (x + y) & mask(w);
			setFlags(r, w, x + y > mask(w), signed(x, w) + signed(y, w) !== signed(r, w));
			write(a!, r);
			s.says = `${ins.text}: the sum, and the flags tell about it.`;
			break;
		}
		case 'sub':
			write(a!, sub(read(a!), read(b!) & mask(width(a!)), width(a!)));
			s.says = `${ins.text}: the difference, and the flags tell about it.`;
			break;
		case 'cmp':
			sub(read(a!), read(b!) & mask(width(a!)), width(a!));
			s.says = `${ins.text}: subtracts without keeping the result; only the flags change.`;
			break;
		case 'imul':
			write(a!, (read(a!) * read(b!)) & MASK);
			s.says = `${ins.text}: the product.`;
			break;
		case 'push':
			push(read(a!));
			s.says = `${ins.text}: rsp goes down by 8, and the value is stored there.`;
			break;
		case 'pop':
			write(a!, pop());
			s.says = `${ins.text}: the value at rsp is loaded, and rsp goes up by 8.`;
			break;
		case 'call':
			push(BigInt(to));
			s.says = `${ins.text}: pushes the address to come back to (in this model the number of a line: ${hex(BigInt(to))} is line ${to + 1}), then jumps.`;
			to = next(code, labels.get((a as { name: string }).name)!);
			break;
		case 'ret':
			to = Number(pop());
			s.says = 'ret: pops the address of return and jumps back there.';
			break;
		case 'leave':
			s.regs.rsp = s.regs.rbp;
			s.regs.rbp = pop();
			s.changed.add('rbp');
			s.says = 'leave: rsp back to rbp, then the old rbp popped.';
			break;
		case 'syscall':
			if (s.regs.rax === 1n) {
				let text = '';
				for (let i = 0n; i < s.regs.rdx; i++) text += String.fromCharCode(s.memory.get(s.regs.rsi + i) ?? 0);
				s.output += text;
				s.regs.rax = s.regs.rdx;
				s.changed.add('rax');
				s.says = `syscall: the kernel writes ${s.regs.rdx} bytes to the file in rdi and returns their number in rax.`;
			} else if (s.regs.rax === 60n) {
				s.exit = Number(s.regs.rdi & 0xffn);
				to = -1;
				s.says = `syscall: the kernel ends the program with the exit code ${s.exit}.`;
			}
			break;
		default:
			if (ins.op.startsWith('j')) {
				const cc = ins.op.slice(1);
				const go = cc === 'mp' || taken(cc);
				if (go) to = next(code, labels.get((a as { name: string }).name)!);
				s.says = `${ins.text}: ${cc === 'mp' ? 'always jumps' : go ? 'the flags say yes: it jumps' : 'the flags say no: it goes on'}.`;
			} else {
				throw new Error(`the machine of the explainers does not know ${ins.op}`);
			}
	}
	s.line = to;
	return s;
}

/** A value as the explainers show it: hex, and signed if that differs. */
export const shown = (v: bigint) => {
	const h = hex(v);
	const sv = signed(v & MASK, 64);
	return sv < 0n ? `${h} (${sv})` : h;
};
