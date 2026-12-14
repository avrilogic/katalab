import { describe, expect, it } from 'vitest';
import { inRow, languages, measured, relatives, shared, short, type LanguageId } from './types.js';

describe('the types', () => {
	it('have every recorded one on the page, once', () => {
		for (const l of languages) {
			const names = l.groups.flatMap((g) => g.types.map((t) => t.name));
			expect(new Set(names).size).toBe(names.length);
			const missing = [...measured[l.id].keys()].filter((n) => !names.includes(n));
			// The typedef stands for a pointer to a function; a HashMap is no built-in type.
			expect(missing.filter((n) => n !== 'function' && n !== 'HashMap<u8, u8>')).toEqual([]);
		}
	});
	it('stand in rows that exist', () => {
		const rows = new Set(shared.map((r) => r.id));
		for (const l of languages) for (const t of l.groups.flatMap((g) => g.types)) if (t.row) expect(rows).toContain(t.row);
	});
});

describe('what they share', () => {
	const of = (l: LanguageId, row: string) => inRow(l, row).map((t) => ({ name: t.name, ...measured[l].get(t.name)! }));
	const same = shared.filter((r) => r.same && r.id !== 'address');

	it.each(same)('$id has the same bits everywhere', ({ id }) => {
		const all = languages.flatMap((l) => of(l.id, id));
		expect(all.length).toBeGreaterThan(1);
		expect(new Set(all.map((t) => t.size)).size).toBe(1);
		// Go says nothing about the range of uintptr, clang cannot print __int128.
		const ranges = all.filter((t) => t.max && !/e/i.test(t.max)).map((t) => `${t.min} ${t.max}`);
		expect(new Set(ranges).size).toBeLessThanOrEqual(1);
	});
	it('gives the sizes that the names say', () => {
		for (const row of same) {
			const bytes = row.name.match(/^(\d+) byte/)?.[1];
			if (bytes) expect(of('rust', row.id)[0]!.size).toBe(Number(bytes));
			if (/ signed/.test(row.name)) expect(of('rust', row.id)[0]!.min).toMatch(/^-/);
		}
	});
	it('has addresses of 8 bytes', () => {
		for (const l of ['c', 'rust', 'go'] as const) for (const t of of(l, 'address')) expect(t.size).toBe(8);
	});
	it('is as the notes say', () => {
		const size = (l: LanguageId, name: string) => measured[l].get(name)!.size;
		expect([size('c', 'bool'), size('rust', 'bool'), size('go', 'bool')]).toEqual([1, 1, 1]);
		expect([size('c', 'char'), size('rust', 'char'), size('go', 'rune')]).toEqual([1, 4, 4]);
		expect([size('rust', '&str'), size('rust', 'String'), size('go', 'string'), size('go', '[]int32')]).toEqual([16, 24, 16, 24]);
		expect(size('rust', 'Option<&u8>')).toBe(size('rust', '&u8'));
	});
	it('finds the relatives of a type', () => {
		const int = languages[3]!.groups[0]!.types.find((t) => t.name === 'int')!;
		expect(relatives('java', int)).toEqual([
			{ language: 'C', names: ['int', 'int32_t'] },
			{ language: 'Rust', names: ['i32'] },
			{ language: 'Go', names: ['int32'] }
		]);
	});
});

it('shortens big numbers', () => {
	expect(short('-128')).toBe('-128');
	expect(short('65535')).toBe('65 535');
	expect(short('-9223372036854775808')).toBe('-9.2 × 10¹⁸');
	expect(short('3.4028235E38')).toBe('3.4 × 10³⁸');
	expect(short('1.18973e+4932')).toBe('1.1 × 10⁴⁹³²');
});
