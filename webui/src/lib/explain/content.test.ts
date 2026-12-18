import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { assemblyOf, functions, instructions, lives, machines, saysOf, sizesOf, valuesOf } from './content.js';
import { explainers, explainersOf } from './explainers.js';
import { words } from './highlight.js';

const example = (name: string) => readFileSync(`src/lib/explain/examples/${name}`, 'utf8').trimEnd().split('\n');
const size = (id: (typeof machines)[number]['id'], type: string) => Object.fromEntries(sizesOf(id))[type];

describe('data types', () => {
	it('are as the texts say', () => {
		expect(size('windows', 'long')).toBe(4);
		expect(size('linux-x86', 'long')).toBe(8);
		expect(size('mac', 'long')).toBe(8);
		expect(size('linux-32', 'void *')).toBe(4);
		expect(size('arduino', 'int')).toBe(2);
		expect(size('arduino', 'double')).toBe(size('arduino', 'float'));
		expect(valuesOf('windows').ms).toBe(3_000_000_000 - 2 ** 32);
		for (const m of machines) expect(valuesOf(m.id).ms === 3_000_000_000).toBe(size(m.id, 'long') === 8);
		// Plain char has no sign on Arm Linux only.
		for (const m of machines) expect(valuesOf(m.id).letter).toBe(m.id === 'linux-arm' ? 228 : -28);
	});
});

describe('the optimizer', () => {
	const read = /\[rip \+ flag\]/;
	/** Is the flag read between a label and the jump back to it? */
	const loops = (text: string) => {
		const lines = text.split('\n');
		return lines.some((l, i) => {
			const label = l.match(/^(\.\w+):$/)?.[1];
			const back = label ? lines.findLastIndex((x, j) => j > i && x.endsWith(` ${label}`)) : -1;
			return back > 0 && read.test(lines.slice(i, back).join('\n'));
		});
	};
	it('removes the waiting, and the corrections bring it back', () => {
		expect([0, 1, 2].map((l) => loops(assemblyOf('wait', l)))).toEqual([true, false, false]);
		expect(instructions(assemblyOf('wait', 2))).toBe(1);
		for (const file of ['wait.atomic', 'wait.volatile']) expect([0, 1, 2].map((l) => loops(assemblyOf(file, l)))).toEqual([true, true, true]);
	});
	it('answers 1 for int and compares for unsigned', () => {
		for (const l of [1, 2]) {
			expect(assemblyOf('bigger', l)).toMatch(/mov eax, 1\n\s+ret$/);
			expect(assemblyOf('bigger.unsigned', l)).toContain('cmp edi, -1');
		}
	});
	it('adds up without a loop', () => {
		expect(assemblyOf('sum', 0)).toContain('jmp .LBB0_1');
		expect(assemblyOf('sum', 1)).toContain('imul');
		expect(assemblyOf('sum', 2)).toBe(assemblyOf('sum', 1));
	});
	it('has a text and a file for every version', () => {
		for (const f of functions) {
			for (const v of f.versions) {
				expect((f.says as Record<string, readonly string[]>)[v.id]).toHaveLength(3);
				expect(example(`${v.file}.c`).length).toBeGreaterThan(2);
			}
		}
	});
});

describe('lifetimes', () => {
	it.each(lives)('$id: the ribbons begin and end where the code says', (v) => {
		const lines = example(`lifetimes_${v.id}.rs`);
		for (const { name, from, to } of v.lives as { name: string; from: number; to: number }[]) {
			const first = lines[from - 1]!;
			const last = lines[to - 1]!;
			if (name === 'result') {
				expect(first).toContain('result = earlier');
				expect(last).toContain('println!("{result}")');
			} else {
				expect(first).toContain(`let ${name} =`);
				// The brace of the block it stands in.
				const depth = (l: string) => l.length - l.trimStart().length;
				expect(last.trim()).toBe('}');
				expect(depth(last)).toBe(depth(first) - 4);
			}
		}
	});
	it.each(lives)('$id: marks the line that the compiler names', (v) => {
		const { compiles, says } = saysOf(v.id);
		expect(compiles).toBe(!('marked' in v));
		if ('marked' in v) expect(says).toContain(`.rs:${v.marked}:`);
		else expect(says).toBe('apple');
		if ('gone' in v) expect(says).toMatch(new RegExp(`${v.gone} \\|.*\\n.*dropped here`));
	});
});

describe('the list', () => {
	// The algorithms course is a course of problems: its lessons are its patterns.
	const lessonIds = (course: string) =>
		course === 'algorithms'
			? (JSON.parse(readFileSync('../backend/problems/course.json', 'utf8')) as { patterns: { id: string }[] }).patterns.map((p) => p.id)
			: (
					JSON.parse(readFileSync(course === 'assembly' ? '../backend/asm/course.json' : `../backend/exercises/${course}/course.json`, 'utf8')) as {
						lessons: { id: string }[];
					}
				).lessons.map((l) => l.id);
	it('names lessons that exist', () => {
		for (const e of explainers) for (const [course, lesson] of e.lessons) expect(lessonIds(course)).toContain(lesson);
		expect(explainersOf('rustlings', '16_lifetimes').map((e) => e.id)).toEqual(['lifetimes']);
		expect(explainersOf('algorithms', 'heap').map((e) => e.id)).toEqual(['heap']);
	});
});

it('highlighting changes no character', () => {
	for (const line of [...example('lifetimes_after.rs'), ...example('wait.atomic.c'), ...example('trap_end.c'), ...example('order.c')]) {
		expect(words(line).map((w) => w.text).join('')).toBe(line);
	}
});
