// Spec 008, stories 1 and 2 in a browser: concept pages, the map, reset.
import { describe, expect, inject, it } from 'vitest';
import { check, newPerson } from '../api/client.js';
import { device, faults, file, heading, modes, shot, visitor } from './app.js';

describe('concepts', () => {
	it('can be seen by guests, with an invitation instead of a map', async () => {
		const page = await visitor('/concepts');
		await page.getByTestId('teaser').waitFor();
		await page.getByRole('link', { name: /Lifetimes/ }).click();
		await page.waitForURL('**/concepts/lifetimes');
		expect(await heading(page).textContent()).toBe('Lifetimes');
		// Both courses, and the explainer about it.
		await page.getByTestId('course-rustlings').getByText('lifetimes1').waitFor();
		await page.getByTestId('course-clings').getByText('dangling').waitFor();
		await page.getByRole('link', { name: 'How long does a borrow live?' }).waitFor();
		await page.getByTestId('teaser').waitFor();
	});

	it('are named on the exercise and lead to the concept', async () => {
		const page = await visitor('/rustlings/move_semantics4');
		const chips = page.getByTestId('concepts');
		await expect.poll(() => chips.getByRole('link').allTextContents()).toEqual(['Borrowing and references', 'Ownership and moves']);
		await chips.getByRole('link', { name: 'Borrowing and references' }).click();
		await page.waitForURL('**/concepts/borrowing');
	});

	it.each(modes)('can be read by %s, also on a phone', async (colorScheme) => {
		const who = await newPerson();
		const page = await device(who, '/concepts', { colorScheme });
		await page.getByTestId('empty').waitFor();
		expect(await faults(page)).toEqual([]);
		await page.goto('/concepts/pointers');
		await page.getByTestId('level').waitFor();
		expect(await faults(page)).toEqual([]);
		await page.setViewportSize({ width: 360, height: 740 });
		for (const path of ['/concepts', '/concepts/pointers']) {
			await page.goto(path);
			await heading(page).waitFor();
			expect(await page.evaluate(() => document.documentElement.scrollWidth), path).toBeLessThanOrEqual(360);
		}
	});
});

describe.runIf(inject('hasRunner'))('the concept map', () => {
	it('shows the level with its reasons, and starts a concept again', async () => {
		const who = await newPerson();
		for (const m of ['move_semantics1', 'move_semantics2']) await check(who.browser, `rustlings/${m}`, file(`rustlings/06_move_semantics/${m}.solution.rs`));
		await check(who.browser, 'rustlings/lifetimes1', file('rustlings/16_lifetimes/lifetimes1.rs'));

		const page = await device(who, '/concepts');
		await page.getByTestId('gains').getByRole('link', { name: 'Lifetimes' }).waitFor();
		const own = page.getByTestId('concept-ownership').getByRole('meter');
		await expect.poll(() => own.getAttribute('aria-valuenow')).toBe('100');
		await shot(page, 'concept-map');

		await page.getByTestId('concept-ownership').getByRole('link').click();
		await page.waitForURL('**/concepts/ownership');
		await page.getByTestId('reasons').getByText('Solved 2 of 2 at the first try.').waitFor();
		await page.getByRole('button', { name: 'Start this concept again' }).click();
		await page.getByRole('button', { name: 'Start again' }).click();
		await page.getByText('You have not practised it yet.').waitFor();
		// Solved stays solved.
		await page.getByTestId('course-rustlings').getByRole('link', { name: /move_semantics1/ }).getByLabel('solved').waitFor();
	});
});
