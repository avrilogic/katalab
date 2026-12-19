import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { googleProblem } from './google.js';

const server = readFileSync(new URL('../../../backend/internal/account/rpc/google.go', import.meta.url), 'utf8');
const failed = googleProblem('google_failed');

describe('googleProblem', () => {
	it('has words of its own for every code of the server', () => {
		const codes = [...server.matchAll(/"(google_\w+)"/g)].map((m) => m[1]!);
		expect(codes).toContain('google_failed');
		expect(new Set(codes.map(googleProblem)).size).toBe(codes.length);
	});

	it('says nothing when nothing went wrong', () => {
		expect(googleProblem(null)).toBe('');
	});

	it('never shows a text from the address', () => {
		for (const text of ['Call 0123 to unlock your account', 'google_made_up', 'constructor', '__proto__']) {
			expect(googleProblem(text)).toBe(failed);
		}
	});
});
