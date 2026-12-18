import { describe, expect, it } from 'vitest';
import { endWords, isSet, show, stackWindow, states, type TraceIn } from './stepper.js';

const all = (over: Record<string, bigint> = {}) =>
	['rax', 'rbx', 'rcx', 'rdx', 'rsi', 'rdi', 'rbp', 'rsp', 'r8', 'r9', 'r10', 'r11', 'r12', 'r13', 'r14', 'r15', 'rip'].map((name) => ({
		name,
		value: over[name] ?? (name === 'rsp' ? 0x7ff0n : 0n)
	}));

// mov ecx, 2 / 1: dec ecx / jnz 1b, as a trace.
const trace: TraceIn = {
	steps: [
		{ line: 3, registers: all({ rip: 0x401000n }), flags: 0x202n, stack: [{ address: 0x7ff0n, value: 1n }] },
		{ line: 5, registers: [{ name: 'rcx', value: 2n }, { name: 'rip', value: 0x401005n }], stack: [] },
		{ line: 6, registers: [{ name: 'rcx', value: 1n }, { name: 'rip', value: 0x401007n }], flags: 0x202n, stack: [] },
		{ line: 5, registers: [{ name: 'rip', value: 0x401005n }], stack: [{ address: 0x7ff8n, value: 0x41424344n }] },
		{ line: 6, registers: [{ name: 'rcx', value: 0n }, { name: 'rip', value: 0x401007n }], flags: 0x246n, stack: [] }
	],
	end: 'exit'
};

describe('the stepper', () => {
	it('rebuilds every state, so that going back shows the counter and the zero flag as they were', () => {
		const s = states(trace);
		expect(s).toHaveLength(5);
		expect(s[4]!.regs.rcx).toBe(0n);
		expect(isSet(s[4]!.flags, 6)).toBe(true);
		// Three steps back.
		expect(s[1]!.regs.rcx).toBe(2n);
		expect(isSet(s[1]!.flags, 6)).toBe(false);
		expect([...s[4]!.changed].sort()).toEqual(['PF', 'ZF', 'rcx']);
		expect(s[0]!.changed.size).toBe(0);
		expect(s[2]!.regs).not.toBe(s[1]!.regs);
	});

	it('shows the stack from rsp upward, with what changed', () => {
		const s = states(trace);
		const w = stackWindow(s[3]!, 2);
		expect(w).toEqual([
			{ address: 0x7ff0n, value: 1n, changed: false },
			{ address: 0x7ff8n, value: 0x41424344n, changed: true }
		]);
		expect(stackWindow(s[0]!, 2)[1]!.value).toBeUndefined();
	});

	it('shows a value as hex, signed, unsigned or characters', () => {
		const minus = (1n << 64n) - 1n;
		expect(show(minus, 'hex')).toBe('0xffffffffffffffff');
		expect(show(minus, 'signed')).toBe('-1');
		expect(show(minus, 'unsigned')).toBe('18446744073709551615');
		expect(show(0x41424344n, 'chars')).toBe('DCBA····');
	});

	it('says how the trace ended', () => {
		expect(endWords('steps', 10000)).toContain('without being traced');
		expect(endWords('SIGSEGV', 4)).toContain('SIGSEGV');
		expect(endWords('', 4)).toContain('broke off');
	});
});
