import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { googleProblem } from './google.js';
import { signInProblem } from './idp.js';

const server = (file: string) => readFileSync(new URL('../../../backend/crates/' + file, import.meta.url), 'utf8');
const failed = signInProblem('idp_failed', 'My ID');

describe('signInProblem', () => {
	it('has words of its own for every code of the server', () => {
		// Problems of a password that was typed here do not come back in an address.
		const typed = ['idp_wrong', 'idp_slow_down', 'idp_no_session'];
		const codes = new Set([
			...[...server('server/src/account/rpc/idp.rs').matchAll(/"(idp_\w+)"/g)].map((m) => m[1]!),
			...[...server('core/src/account/model.rs').matchAll(/Problem::\w+ => "(\w+)"/g)].map((m) => 'idp_' + m[1]!).filter((c) => !typed.includes(c))
		]);
		for (const c of ['idp_failed', 'idp_somebody_else']) expect(codes).toContain(c);
		expect(new Set([...codes].map((c) => signInProblem(c, 'My ID'))).size).toBe(codes.size);
	});

	it('leaves the rest to Google', () => {
		expect(signInProblem(null, 'My ID')).toBe('');
		expect(signInProblem('google_other', 'My ID')).toBe(googleProblem('google_other'));
	});

	it('never shows a text from the address', () => {
		for (const text of ['idp_ Call 0123 to unlock your account', 'idp_made_up']) expect(signInProblem(text, 'My ID')).toBe(failed);
	});
});
