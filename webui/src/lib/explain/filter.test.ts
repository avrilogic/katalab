import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { explainers, languages, levels } from './explainers.js';
import { addressOf, filterOf, known, passing, type Topics } from './filter.js';

const read = (name: string) => JSON.parse(readFileSync(`../backend/exercises/${name}.json`, 'utf8'));
const { areas, concepts } = read('concepts');
const topics: Topics = { areas, concepts, of: new Map(read('explainers').map((x: { id: string; concepts: string[] }) => [x.id, x.concepts])) };
const ids = (address: string) => passing(explainers, known(filterOf(new URLSearchParams(address)), topics), topics).map((e) => e.id);

describe('the filter of the overview', () => {
	it('lets everything through at first, and what it does not know', () => {
		expect(ids('')).toHaveLength(explainers.length);
		expect(ids('language=cobol&level=expert&area=cooking&tag=soup')).toHaveLength(explainers.length);
	});
	it('finds every page with machine code under assembly', () => {
		expect(ids('language=asm')).toEqual([
			'optimizer', 'ffi', 'threads', 'linking', 'embedded', 'registers', 'flags', 'addressing', 'stack-frame', 'calling-convention', 'syscall', 'platforms'
		]);
	});
	it('combines its parts', () => {
		expect(ids('language=rust&area=memory&level=beginner')).toEqual(['data-types', 'ownership']);
		expect(ids('tag=ownership')).toEqual(['ownership']);
		expect(ids('tag=ownership&language=python')).toEqual([]);
		// The concept wins over an area beside it.
		expect(known({ tag: 'ownership', area: 'algorithms' }, topics).area).toBe('memory');
	});
	it('leaves no language and no level empty', () => {
		for (const l of languages) expect(ids(`language=${l.id}`), l.id).not.toEqual([]);
		for (const l of levels) expect(ids(`level=${l.id}`), l.id).not.toEqual([]);
	});
	it('writes the address that it reads', () => {
		for (const a of ['', '?language=cpp', '?language=asm&tag=registers&level=beginner', '?area=memory']) {
			expect(addressOf(filterOf(new URLSearchParams(a)))).toBe('/explained' + a);
		}
	});
});
