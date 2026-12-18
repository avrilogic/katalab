import { describe, expect, it } from 'vitest';
import {
	ARRAY,
	addressProgram,
	argumentRegisters,
	bytesOf,
	callProgram,
	compareLeft,
	compareProgram,
	compareRight,
	forms,
	frameLabels,
	frameProgram,
	jumps,
	registerProgram,
	statesOf,
	syscallProgram
} from './asm-explainers.js';
import { load, run, STACK_TOP } from './machine.js';

describe('the explainers of assembly', () => {
	it('registers: a write to a part keeps the rest, except a write to 32 bits', () => {
		const s = statesOf(registerProgram(-1n));
		const rax = s.map((x) => x.regs.rax);
		expect(rax[2]).toBe(0xffffffffffffff12n);
		expect(rax[4]).toBe(0xffffffffffff9956n);
		expect(rax[5]).toBe(7n);
		expect(bytesOf(rax[2]!, rax[1]!).filter((b) => b.changed)).toHaveLength(1);
		expect(bytesOf(rax[5]!, rax[4]!).filter((b) => b.changed)).toHaveLength(8);
	});

	it('stack frame: return address, saved rbp and the local, then back as before', () => {
		for (const arg of ['5', '21', '-3']) {
			const s = statesOf(frameProgram(arg));
			const deepest = s.reduce((a, b) => (b.regs.rsp < a.regs.rsp ? b : a));
			expect(deepest.regs.rsp).toBe(STACK_TOP - 32n);
			const labels = frameLabels();
			expect([...labels.keys()]).toEqual([STACK_TOP - 8n, STACK_TOP - 16n, STACK_TOP - 24n, STACK_TOP - 32n]);
			// The local holds the argument, the return address points after the call.
			const lines = frameProgram(arg).split('\n');
			expect(lines[Number(load(deepest.memory, STACK_TOP - 8n))]).toContain('mov rbx, rax');
			const end = s.at(-1)!;
			expect(end.regs.rbx).toBe(BigInt.asUintN(64, BigInt(arg) * 2n));
			expect(end.regs.rsp).toBe(STACK_TOP);
			expect(end.regs.rbp).toBe(0n);
		}
	});

	it('calling convention: the arguments in their registers, the result in rax', () => {
		for (let n = 1; n <= 6; n++) {
			const end = statesOf(callProgram(n)).at(-1)!;
			argumentRegisters.slice(0, n).forEach((r, i) => expect(end.regs[r]).toBe(BigInt((i + 1) * 10)));
			expect(end.regs.rax).toBe(BigInt((10 * n * (n + 1)) / 2));
		}
	});

	it('flags: what each jump decides, signed and unsigned, agrees with the machine', () => {
		for (const a of compareLeft)
			for (const b of compareRight) {
				const f = statesOf(compareProgram(a.value, b.value)).at(-1)!.flags;
				const ua = BigInt.asUintN(64, a.value),
					ub = BigInt.asUintN(64, b.value);
				const expected = { je: a.value === b.value, jne: a.value !== b.value, jl: a.value < b.value, jg: a.value > b.value, jb: ua < ub, ja: ua > ub };
				for (const j of jumps) expect(j.test(f), `${a.name} ${j.name} ${b.name}`).toBe(expected[j.name]);
				// And the machine jumps the same way.
				const jumped = run(`${compareProgram(a.value, b.value)}\njl yes\nmov rcx, 1\nyes:`).at(-1)!.regs.rcx === 0n;
				expect(jumped).toBe(expected.jl);
			}
	});

	it('addressing: base plus index times scale plus displacement', () => {
		const want = { longs: [0xb0000000an, 0xd0000000cn, 0xf0000000en, 0x1100000010n], ints: [0xan, 0xbn, 0xcn, 0xdn], field: [0xd0000000cn, 0xf0000000en, 0x1100000010n, 0n] };
		for (const form of forms)
			for (let i = 0; i < 4; i++) {
				const end = statesOf(addressProgram(String(i), form), { rdi: ARRAY }).at(-1)!;
				expect(end.regs.rdx).toBe(ARRAY + BigInt(i * (form.id === 'ints' ? 4 : 8) + (form.id === 'field' ? 8 : 0)));
				expect(end.regs.rax, `${form.id} ${i}`).toBe(want[form.id][i]);
			}
	});

	it('system call: write prints, exit ends, and nothing runs after it', () => {
		const end = statesOf(syscallProgram('42'), { rsi: 0x2000n }).at(-1)!;
		expect(end.output).toBe('  HI!\n');
		expect(end.exit).toBe(42);
		expect(end.regs.rbx).toBe(0n);
	});
});
