/**
 * The stepper of the assembly course (spec 011, story 2): every state of a
 * trace, rebuilt once from its changes, so that going back and forth is an
 * index into a list.
 */

export const registers = ['rax', 'rbx', 'rcx', 'rdx', 'rsi', 'rdi', 'rbp', 'rsp', 'r8', 'r9', 'r10', 'r11', 'r12', 'r13', 'r14', 'r15', 'rip'] as const;
export type Register = (typeof registers)[number];

/** The flags the stepper shows, with their bit in rflags. */
export const flags = [
	{ name: 'ZF', bit: 6, about: 'zero: the result was 0' },
	{ name: 'SF', bit: 7, about: 'sign: the result was negative' },
	{ name: 'CF', bit: 0, about: 'carry: unsigned overflow or borrow' },
	{ name: 'OF', bit: 11, about: 'overflow: signed overflow' },
	{ name: 'PF', bit: 2, about: 'parity: an even number of ones in the lowest byte' }
] as const;

export interface TraceIn {
	steps: { line: number; registers: { name: string; value: bigint }[]; flags?: bigint; stack: { address: bigint; value: bigint }[] }[];
	end: string;
}

export interface State {
	line: number;
	regs: Record<Register, bigint>;
	flags: bigint;
	/** Every word of the stack known so far, by address. */
	stack: Map<bigint, bigint>;
	/** What this step changed against the one before. */
	changed: Set<string>;
	changedWords: Set<bigint>;
}

export function states(t: TraceIn): State[] {
	const out: State[] = [];
	let regs = Object.fromEntries(registers.map((r) => [r, 0n])) as Record<Register, bigint>;
	let fl = 0n;
	let stack = new Map<bigint, bigint>();
	for (const [i, s] of t.steps.entries()) {
		const changed = new Set<string>();
		if (s.registers.length) {
			regs = { ...regs };
			for (const r of s.registers) {
				if (r.name in regs) {
					if (i > 0 && r.name !== 'rip') changed.add(r.name);
					regs[r.name as Register] = r.value;
				}
			}
		}
		if (s.flags !== undefined) {
			if (i > 0) for (const f of flags) if (((fl ^ s.flags) >> BigInt(f.bit)) & 1n) changed.add(f.name);
			fl = s.flags;
		}
		const changedWords = new Set<bigint>();
		if (s.stack.length) {
			stack = new Map(stack);
			for (const w of s.stack) {
				if (i > 0) changedWords.add(w.address);
				stack.set(w.address, w.value);
			}
		}
		out.push({ line: s.line, regs, flags: fl, stack, changed, changedWords });
	}
	return out;
}

export type View = 'hex' | 'signed' | 'unsigned' | 'chars';

const mask = (1n << 64n) - 1n;

/** A 64-bit value as hex, signed, unsigned or as the characters of its bytes. */
export function show(v: bigint, view: View): string {
	v &= mask;
	switch (view) {
		case 'hex':
			return '0x' + v.toString(16);
		case 'unsigned':
			return v.toString();
		case 'signed':
			return (v >= 1n << 63n ? v - (1n << 64n) : v).toString();
		case 'chars': {
			// Little endian: the lowest byte first, as in memory.
			let s = '';
			for (let i = 0n; i < 8n; i++) {
				const b = Number((v >> (8n * i)) & 0xffn);
				s += b >= 0x20 && b < 0x7f ? String.fromCharCode(b) : '·';
			}
			return s;
		}
	}
}

/** Whether a flag is set. */
export const isSet = (rflags: bigint, bit: number) => ((rflags >> BigInt(bit)) & 1n) === 1n;

/** The words from rsp upward that the stepper shows, the top of the stack first. */
export function stackWindow(s: State, words = 12): { address: bigint; value: bigint | undefined; changed: boolean }[] {
	return Array.from({ length: words }, (_, i) => {
		const address = s.regs.rsp + 8n * BigInt(i);
		return { address, value: s.stack.get(address), changed: s.changedWords.has(address) };
	});
}

/** What the end of a trace means, in words. */
export function endWords(end: string, count: number): string {
	if (end === 'exit') return `${count} steps, to the end of the program.`;
	if (end === 'steps') return `The first ${count} steps; the program went on without being traced.`;
	if (end === 'bytes') return `The first ${count} steps; the trace was full.`;
	if (end.startsWith('SIG')) return `${count} steps, up to the crash (${end}).`;
	return `${count} steps; the run broke off.`;
}
