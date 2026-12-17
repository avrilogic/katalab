// Spec 009, story 1 in a browser: a problem in the language of one's choice.
import { readFileSync } from 'node:fs';
import { describe, expect, inject, it } from 'vitest';
import { faults, heading, modes, result, shot, type, visitor } from './app.js';

const solution = readFileSync(new URL('../../../backend/problems/fresh-streak/solution.py', import.meta.url), 'utf8');

describe('a problem', () => {
	it.each(modes)('opens in the last language, with examples and limits, for %s', async (colorScheme) => {
		const page = await visitor('/algorithms/fresh-streak', { colorScheme });
		await page.waitForURL('**/algorithms/fresh-streak/python');
		await expect.poll(() => heading(page).textContent()).toBe('Fresh Streak');
		await page.getByTestId('examples').getByText('log = "abcab"').waitFor();
		await page.getByRole('navigation', { name: 'Language' }).getByRole('link', { name: 'Go' }).click();
		await page.waitForURL('**/algorithms/fresh-streak/go');
		await page.getByTestId('editor').getByText('func longestFresh').waitFor();
		expect(await faults(page)).toEqual([]);
		await shot(page, `problem-${colorScheme}`);
		// The next time it opens in Go.
		await page.goto('/algorithms/fresh-streak');
		await page.waitForURL('**/algorithms/fresh-streak/go');
	});

	it('fits a phone', async () => {
		const page = await visitor('/algorithms/fresh-streak/python', { viewport: { width: 360, height: 740 } });
		await page.getByTestId('examples').waitFor();
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
	});
});

describe.runIf(inject('hasRunner'))('a problem, run and submitted', () => {
	it('shows the examples, then is solved', async () => {
		const page = await visitor('/algorithms/fresh-streak/python');
		await page.getByTestId('editor').getByText('def longest_fresh').waitFor();
		await page.getByRole('button', { name: 'Run examples' }).click();
		await result(page).getByTestId('cases').getByText('Example 1: failed').waitFor();
		await page.getByTestId('editor').click();
		await type(page, solution);
		await page.getByRole('button', { name: 'Submit' }).click();
		await expect.poll(async () => (await result(page).getByTestId('cases-summary').textContent())?.replace(/\s+/g, ' '), { timeout: 20_000 }).toContain('11 of 11 cases passed');
		await result(page).getByText('Solved').first().waitFor();
		await page.getByRole('navigation', { name: 'Language' }).getByRole('link', { name: 'Python ✓' }).waitFor();
		await page.getByRole('button', { name: 'Compare with the solution' }).click();
		await page.getByTestId('explanation').getByText('window', { exact: false }).first().waitFor();
	});
});

describe('the roadmap', () => {
	it.each(modes)('shows the patterns and the problems of one, for %s', async (colorScheme) => {
		const page = await visitor('/algorithms', { colorScheme });
		const map = page.getByTestId('roadmap');
		await map.getByRole('link', { name: /Arrays and hashing.*0 of 9.*next/ }).waitFor();
		await map.getByRole('link', { name: /Two pointers.*0 of 8.*open/ }).waitFor();
		await map.getByRole('link', { name: /Sliding window/ }).click();
		await page.waitForURL('**/algorithms?pattern=sliding-window');
		const pattern = page.getByTestId('pattern');
		await expect.poll(() => pattern.getByRole('heading').textContent()).toBe('Sliding window');
		expect(await pattern.getByRole('listitem').allTextContents()).toEqual([
			expect.stringContaining('Buy Low, Sell High'),
			expect.stringContaining('Best Market Days'),
			expect.stringContaining('Fresh Streak'),
			expect.stringContaining('Shortest Shift'),
			expect.stringContaining('Hidden Shuffle'),
			expect.stringContaining('Repaint the Fence'),
			expect.stringContaining('Cut From the Banner'),
			expect.stringContaining('Highest Wave')
		]);
		expect(await faults(page)).toEqual([]);
		await shot(page, `roadmap-${colorScheme}`);
	});

	it('fits a phone', async () => {
		const page = await visitor('/algorithms', { viewport: { width: 360, height: 740 } });
		await page.getByTestId('roadmap').waitFor();
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
	});
});
