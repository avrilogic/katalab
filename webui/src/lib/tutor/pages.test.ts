// The pages the tutor may point at exist, in the states it names.
import { readdirSync, readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { explainers } from '#lib/explain/explainers.js';
import { safeLink } from './text.js';

const read = (path: string) => readFileSync(path, 'utf8');
const pages = JSON.parse(read('../backend/crates/core/src/tutor/pages.json')) as { id: string; href: string; title: string }[];
const data = readdirSync('src/lib/explain')
	.filter((f) => f.endsWith('.ts') && !f.endsWith('.test.ts'))
	.map((f) => read(`src/lib/explain/${f}`))
	.join('\n');

it('leads to pages that exist, with their question as title', () => {
	for (const p of pages) {
		const url = new URL(p.href, 'http://localhost');
		const explainer = explainers.find((e) => url.pathname === `/explained/${e.id}`);
		expect(explainer?.question, p.id).toBe(p.title);
		expect(safeLink(p.href), p.id).toBe(p.href);
		const source = read(`src/routes${url.pathname}/+page.svelte`);
		for (const [key, id] of url.searchParams) {
			expect(source, p.id).toMatch(new RegExp(`chosen(<\\w+>)?\\([^)]*'${key}'\\)`));
			expect(source + data, `${p.id}: ${id}`).toContain(`id: '${id}'`);
		}
	}
});

it('knows every page', () => {
	for (const e of explainers) expect(pages.some((p) => p.href.split('?')[0] === `/explained/${e.id}`), e.id).toBe(true);
});
