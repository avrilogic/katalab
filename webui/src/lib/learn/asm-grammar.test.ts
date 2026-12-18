import { describe, expect, it } from 'vitest';
import { asmLanguage } from './asm-grammar.js';

describe('the grammar of assembly', () => {
	it('knows the registers in all their sizes and the sizes of Intel syntax', () => {
		const r = asmLanguage.registers as string[];
		for (const name of ['rax', 'eax', 'ax', 'al', 'r8', 'r8d', 'r15b', 'rip', 'xmm0']) expect(r).toContain(name);
		expect(asmLanguage.sizes).toContain('qword');
	});

	it('marks comments with # and ;', () => {
		const comment = (asmLanguage.tokenizer.root[0] as [RegExp, string])[0];
		expect(comment.test('# a comment')).toBe(true);
		expect(comment.test('; a comment')).toBe(true);
	});
});
