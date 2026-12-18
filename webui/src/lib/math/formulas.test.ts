import { execFileSync } from 'node:child_process';
import { globSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { pieces, rendered } from './formulas.js';

describe('formulas', () => {
	it('are rendered for every text', () => {
		expect(execFileSync('node', ['../scripts/formulas.mjs', '--check'], { encoding: 'utf8' })).toContain('all rendered');
	}, 20_000);

	it('are cut out of a line of text, other dollars stay', () => {
		expect(pieces('This expects $O(n)$.')).toEqual([{ text: 'This expects ' }, { text: '$O(n)$', tex: 'O(n)' }, { text: '.' }]);
		expect(pieces('from $5 to $6 a month')).toEqual([{ text: 'from $5 to $6 a month' }]);
		expect(pieces('')).toEqual([]);
		expect(rendered('never written')).toBeUndefined();
	});

	it('are not written as plain text in the problems', () => {
		for (const f of globSync('../backend/problems/**/{*.md,problem.json}')) {
			const prose = readFileSync(f, 'utf8').replace(/`[^`]*`/g, '').replace(/\$[^$]+\$/g, '');
			expect(prose, f).not.toMatch(/\bO\(|\d\^|[²³ⁿ√₂]/);
		}
	});

	it('are not written with a sign for division in the lessons', () => {
		for (const f of globSync('../backend/design/lessons/*.json')) expect(readFileSync(f, 'utf8'), f).not.toContain('÷');
	});
});
