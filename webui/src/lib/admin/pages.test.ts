import { existsSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { groups, isAdminPath, movedTo } from './pages.js';

const pages = groups.flatMap((g) => g.pages);

describe('the pages of the administration', () => {
	it('exist', () => {
		for (const p of pages) {
			expect(existsSync(new URL(`../../routes${p.href}/+page.svelte`, import.meta.url)), p.href).toBe(true);
			expect(isAdminPath(p.href)).toBe(true);
		}
	});
	it('are found at their old addresses', () => {
		expect(movedTo('/accounts')).toBe('/admin/accounts');
		expect(movedTo('/tutor')).toBe('/admin/tutor');
		for (const path of ['/account', '/rustlings', '/constructor', '/admin']) expect(movedTo(path)).toBeUndefined();
	});
	it('are told from a course with a similar name', () => {
		expect(isAdminPath('/administration')).toBe(false);
	});
});
