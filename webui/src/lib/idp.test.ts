import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { googleProblem } from './google.js';
import { signInProblem } from './idp.js';

const server = readFileSync(new URL('../../../backend/internal/account/rpc/idp.go', import.meta.url), 'utf8');
const failed = signInProblem('idp_failed', 'My ID');

describe('signInProblem', () => {
	it('has words of its own for every code of the server', () => {
		const codes = [...server.matchAll(/"(idp_\w+)"/g)].map((m) => m[1]!);
		expect(codes).toContain('idp_failed');
		expect(new Set(codes.map((c) => signInProblem(c, 'My ID'))).size).toBe(codes.length);
	});

	it('leaves the rest to Google', () => {
		expect(signInProblem(null, 'My ID')).toBe('');
		expect(signInProblem('google_other', 'My ID')).toBe(googleProblem('google_other'));
	});

	it('never shows a text from the address', () => {
		for (const text of ['idp_ Call 0123 to unlock your account', 'idp_made_up']) expect(signInProblem(text, 'My ID')).toBe(failed);
	});
});
