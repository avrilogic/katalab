import { describe, expect, it } from 'vitest';
import { applyChange, rowsOf } from './change.js';

const source = 'one\ntwo\nthree\nfour\n';
const edit = { firstLine: 2, old: ['two'], new: ['2', '2b'], before: 'one', after: 'three' };
const insert = { firstLine: 4, old: [], new: ['3b'], before: 'three', after: 'four' };

describe('a change', () => {
	it('is put into the code', () => {
		expect(applyChange(source, [edit])).toBe('one\n2\n2b\nthree\nfour\n');
		expect(applyChange(source, [edit, insert])).toBe('one\n2\n2b\nthree\n3b\nfour\n');
		expect(applyChange(source, [{ ...edit, new: [] }])).toBe('one\nthree\nfour\n');
		expect(applyChange('a', [{ firstLine: 1, old: ['a'], new: ['b'], before: '', after: '' }])).toBe('b');
		expect(applyChange('a', [{ firstLine: 2, old: [], new: ['b'], before: 'a', after: '' }])).toBe('a\nb');
		expect(applyChange('one\r\ntwo\r\nthree', [edit])).toBe('one\r\n2\r\n2b\r\nthree');
	});

	it('does not go to another place', () => {
		expect(applyChange('zero\n' + source, [edit])).toBeUndefined();
		expect(applyChange(source.replace('two', 'TWO'), [edit])).toBeUndefined();
		expect(applyChange(source.replace('four', 'FOUR'), [insert])).toBeUndefined();
		expect(applyChange('one', [edit])).toBeUndefined();
		expect(applyChange('', [insert])).toBeUndefined();
		// Elsewhere the code may be another one.
		expect(applyChange(source + 'five', [edit])).toBe('one\n2\n2b\nthree\nfour\nfive');
	});

	it('is shown as a comparison', () => {
		expect(rowsOf(edit).map((r) => `${r.kind} ${r.line ?? '-'} ${r.text}`)).toEqual([
			'same 1 one',
			'old 2 two',
			'new - 2',
			'new - 2b',
			'same 3 three'
		]);
	});
});
