import { describe, expect, it } from 'vitest';
import { after, before, buffers, collides, constants, duration, floats, pointers, read, readers, strikes, writes } from './embedded.js';

describe('an interrupt', () => {
	const [plain, guarded] = readers;
	it('tears a number only between the two bytes', () => {
		expect(plain.code).toMatch(/^lds r24, ticks\nlds r25, ticks\+1\nret$/);
		const results = Object.fromEntries(strikes.map((s) => [s.id, read(plain.code, s.id)]));
		expect(results.before).toMatchObject({ value: after, torn: false });
		expect(results.after).toMatchObject({ value: before, torn: false });
		expect(results.between).toMatchObject({ low: 0xff, high: 1, value: 511, torn: true });
	});
	it('waits while it is held back', () => {
		expect(guarded.code).toMatch(/^cli\nlds .*\nlds .*\nsei\nret$/);
		for (const s of strikes) expect(read(guarded.code, s.id).torn).toBe(false);
		const held = read(guarded.code, 'between');
		expect(held.value).toBe(before);
		// It runs after sei.
		expect(held.at).toBe(guarded.code.split('\n').indexOf('ret'));
	});
});

describe('a register', () => {
	it('is written once without volatile and three times with it', () => {
		expect(pointers.map((p) => writes(p.code))).toEqual([1, 3]);
	});
});

describe('an int', () => {
	it('makes a minute last 49.7 days', () => {
		expect(constants[0].says).toContain("overflow in expression; result is -5'536");
		expect(duration(constants[0].milliseconds)).toBe('49.7 days');
		expect(constants[1].milliseconds).toBe(60_000);
		expect(duration(60_000)).toBe('1 minute');
	});
});

describe('the memory', () => {
	it('is too small for the biggest buffer', () => {
		expect(buffers.map((b) => collides(Number(b.id)))).toEqual([false, false, true]);
	});
	it('has no unit for numbers with a point', () => {
		expect(floats.float).toContain('call __mulsf3');
		expect(floats.fixed).not.toContain('call');
	});
});
