import { expect, it } from 'vitest';
import { dollars, fromField, toField } from './admin.js';

it('writes and reads amounts', () => {
	expect([0n, 1_250_000n, 80_000_000n, 15_400n, 12n].map(dollars)).toEqual(['$0.00', '$1.25', '$80.00', '$0.0154', '$0.000012']);
	for (const [text, want] of [
		['2', 2_000_000n],
		['0.1', 100_000n],
		['0,01', 10_000n],
		[' 5 ', 5_000_000n],
		['', undefined],
		['-1', undefined],
		['1e3', undefined],
		['ten', undefined]
	] as const) {
		expect(fromField(text), text).toBe(want);
	}
	expect(fromField(toField(123_456n))).toBe(123_456n);
});
