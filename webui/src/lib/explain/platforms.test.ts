import { describe, expect, it } from 'vitest';
import recorded from './recorded.json' with { type: 'json' };
import { bytesFor, codeFor, functions, instructionsFor, jobs, onWindows, operations, platforms, registers, whoDoes, type Job } from './platforms.js';

describe.each(platforms)('$name', ({ id }) => {
	const all = registers[id];
	const says = recorded.processors[id];
	const full = (part: string) => all.find((r) => r.parts.some((p) => p.name === part))?.id;

	it('passes arguments where the compiler does', () => {
		const listed = [1, 2, 3, 4, 5, 6, 7, 8].map((n) => all.find((r) => r.jobs.includes(`arg${n}` as Job))?.id).filter(Boolean);
		expect(listed).toEqual(says.arguments.map(full));
	});
	it('keeps the registers that the compiler saves, and no others', () => {
		const frame = all.find((r) => r.jobs.includes('frame'))!.id;
		// x29 always is the frame pointer, so the compiler is not asked about it.
		const kept = all.filter((r) => r.group === 'kept' || (r.id === frame && id !== 'arm')).map((r) => r.id);
		expect(kept.sort()).toEqual([...says.kept].sort());
	});
	it('has every register once', () => {
		const names = all.flatMap((r) => r.parts.map((p) => p.name));
		expect(new Set(names).size).toBe(names.length);
		// 16 and rip, rflags; x0 to x30 and sp, xzr, pc, nzcv; x0 to x31 and pc.
		expect(all).toHaveLength({ x86: 18, arm: 35, riscv: 33 }[id]);
		if (id === 'riscv') {
			const numbers = all.flatMap((r) => r.says.match(/^Number x(\d+)/)?.[1] ?? []).map(Number);
			expect(numbers.sort((a, b) => a - b)).toEqual(Array.from({ length: 32 }, (_, i) => i));
		}
	});
	it('has instructions that the assembler has read for every operation', () => {
		expect(operations.map((o) => o.id).sort()).toEqual(Object.keys(says.bytes).sort());
		for (const o of operations) {
			expect(instructionsFor(o.id, id), o.id).toMatch(/^[a-z]/);
			const each = bytesFor(o.id, id) / instructionsFor(o.id, id).split('\n').length;
			if (id === 'arm') expect(each, o.id).toBe(4);
			else expect(each, o.id).toBeGreaterThanOrEqual(id === 'x86' ? 1 : 2);
		}
	});
	it('uses only registers that the page knows', () => {
		const used = functions.map((f) => codeFor(f.id, id)).join('\n').match(/\b([re][a-ds][xip]|r\d+\w?|[xwast]\d+|sp|ra|xzr)\b/g)!;
		for (const u of used) expect(full(u), u).toBeDefined();
	});
});

it('answers for every job on every platform', () => {
	for (const j of Object.keys(jobs) as Job[]) for (const w of whoDoes(j)) expect(w.register ?? w.instead, `${j} on ${w.platform}`).toBeTruthy();
});

it('says about the functions what is there', () => {
	expect(codeFor('larger', 'x86')).toMatch(/cmp .*\n.*cmovg/);
	expect(codeFor('larger', 'arm')).toContain('csel');
	expect(codeFor('larger', 'riscv')).toContain('blt');
	expect(codeFor('sum', 'x86')).toMatch(/add rax, qword ptr \[rdi \+ 8\*rcx\]/);
	expect(codeFor('sum', 'arm')).toMatch(/ldr \w+, \[x0\], #8\n\s+subs/);
	expect(codeFor('sum', 'riscv')).toMatch(/bne a0, a1/);
	expect(codeFor('call', 'x86')).toContain('push rbx');
	expect(codeFor('call', 'arm')).toContain('stp x30, x19');
	expect(codeFor('call', 'riscv')).toMatch(/sd ra, .*\n\s+sd s0/);
});

it('says about Windows what the compiler does there', () => {
	expect(onWindows.arguments).toEqual(['ecx', 'edx', 'r8d', 'r9d']);
	expect(onWindows.kept.filter((r) => !recorded.processors.x86.kept.includes(r))).toEqual(['rsi', 'rdi']);
});
