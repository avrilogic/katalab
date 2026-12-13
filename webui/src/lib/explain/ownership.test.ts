import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { drawn, languages, lineOf, origins } from './ownership.js';

const example = (name: string) => readFileSync(`src/lib/explain/examples/${name}`, 'utf8');
const all = languages.flatMap((l) => l.programs.map((p) => ({ key: `${l.id} ${p.id}`, ...p })));

describe.each(all)('$key', (program) => {
	const source = example(program.file);
	it('stands on lines of the program, and every line but a brace is there once', () => {
		for (const step of program.steps) {
			expect(lineOf(source, step), step.code).toBeGreaterThan(0);
			if (step.code !== '}') expect(source.split('\n').filter((l) => l.trim() === step.code)).toHaveLength(1);
		}
	});
	it('draws an address only where there is something, or where it is gone', () => {
		for (const step of program.steps) {
			const targets = step.stack.flatMap((f) => f.variables).map((v) => v.to);
			if (targets.includes('heap')) expect(step.heap).toBeDefined();
			if (step.heap?.state === 'lost') expect(targets).toEqual([]);
		}
	});
});

describe('what the tools say', () => {
	const says = (key: string) => all.find((p) => p.key === key)!.says;
	const line = (key: string, code: string) => {
		const p = all.find((x) => x.key === key)!;
		return lineOf(example(p.file), p.steps.find((s) => s.code.startsWith(code))!);
	};
	it('is what the titles claim', () => {
		expect(says('c ok')).toBe('4');
		expect(says('rust ok')).toBe('4');
		expect(says('c leak')).toContain('Direct leak of 12 byte(s)');
		expect(says('c after')).toContain('heap-use-after-free');
		expect(says('c local')).toContain("stack memory associated with local variable 'list' returned");
		expect(says('rust moved')).toContain('borrow of moved value: `mine`');
	});
	it('names the lines of the steps', () => {
		expect(says('c after')).toContain(`in main owner_after.c:${line('c after', 'printf')}`);
		expect(says('c after')).toContain(`freed by\n    in main owner_after.c:${line('c after', 'free')}`);
		expect(says('c local')).toContain(`owner_local.c:${line('c local', 'return')}:`);
		expect(says('rust moved')).toContain(`owner_moved.rs:${line('rust moved', 'println')}:`);
	});
});

it('finds the variables that hold an address', () => {
	const stack = [
		{ name: 'main', variables: [{ name: 'a', value: '1' }] },
		{ name: 'f', variables: [{ name: 'b', value: '2' }, { name: 'c', to: 'heap' as const }] }
	];
	const { head, row, gap } = drawn;
	expect(origins(stack)).toEqual([{ name: 'f.c', to: 'heap', y: head + row + gap + head + row + row / 2 }]);
});
