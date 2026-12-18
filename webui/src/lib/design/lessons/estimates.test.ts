import { describe, expect, it } from 'vitest';
import { bytes, count, estimate, lines, power } from './estimates.js';

describe('estimates', () => {
	it('writes numbers as powers of ten', () => {
		expect(power(1e7)).toBe('10⁷');
		expect(power(2e7)).toBe('2 × 10⁷');
		expect(power(86_400)).toBe('8.6 × 10⁴');
		expect(power(99_999)).toBe('10⁵');
		expect(power(7)).toBe('7');
	});
	it('writes bytes in decimal units', () => {
		expect(bytes(1_000)).toBe('1 KB');
		expect(bytes(2e13)).toBe('20 TB');
		expect(bytes(3.65e16)).toBe('36.5 PB');
		expect(bytes(512)).toBe('512 B');
	});
	it('says large counts in words', () => {
		expect(count(1_157.4)).toBe('1,157');
		expect(count(2.5e7)).toBe('25 million');
		expect(count(3e9)).toBe('3 billion');
	});
	it('works out a photo service', () => {
		const r = estimate({ users: 1e7, actions: 1, bytes: 2e6, years: 5, peak: 5 });
		expect(r.perDay).toBe(1e7);
		expect(r.average).toBeCloseTo(115.74, 1);
		expect(r.roughAverage).toBe(100);
		expect(r.peak).toBeCloseTo(578.7, 1);
		expect(r.bytesPerDay).toBe(2e13);
		expect(r.bytesTotal).toBe(2e13 * 365 * 5);
		expect(r.bandwidth).toBeCloseTo(2.3148e8, -4);
	});
	it('solves the check of the lesson within its range', () => {
		const r = estimate({ users: 1e6, actions: 2, bytes: 3e6, years: 5, peak: 1 });
		expect(r.bytesTotal / 1e15).toBeCloseTo(10.95);
	});
	it('keeps the rough average within a factor of 1.2 of the exact one', () => {
		const r = estimate({ users: 1e8, actions: 20, bytes: 1e3, years: 1, peak: 2 });
		expect(r.average / r.roughAverage).toBeGreaterThan(1);
		expect(r.average / r.roughAverage).toBeLessThan(1.2);
	});
	it('shows every line with its arithmetic', () => {
		const l = lines({ users: 1e7, actions: 1, bytes: 2e6, years: 5, peak: 5 });
		expect(l.map((x) => x.label)).toEqual([
			'Items a day',
			'Average a second',
			'Peak a second',
			'Storage a day',
			'Storage in 5 years',
			'Incoming on average'
		]);
		expect(l[0]!.sum).toBe('10⁷ users × 1');
		expect(l[1]!.result).toContain('about 100');
		expect(l[4]!.result).toBe('36.5 PB');
	});
});
