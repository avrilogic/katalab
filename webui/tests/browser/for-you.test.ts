// Spec 008, stories 3 and 4 in a browser: three questions, today's list, sliders.
import { describe, expect, it } from 'vitest';
import { newPerson } from '../api/client.js';
import { device, faults, heading, modes, shot, visitor } from './app.js';

describe('For You', () => {
	it('invites guests', async () => {
		const page = await visitor('/for-you');
		await page.getByTestId('teaser').waitFor();
		// Guests have no entry in the navigation.
		expect(await page.getByRole('navigation', { name: 'Pages' }).getByRole('link', { name: 'For you' }).count()).toBe(0);
	});

	it.each(modes)('asks three questions, then shows the list, for %s', async (colorScheme) => {
		const who = await newPerson();
		const page = await device(who, '/for-you', { colorScheme });
		await page.getByTestId('questions').waitFor();
		expect(await faults(page)).toEqual([]);
		await page.getByRole('button', { name: 'Understand memory, pointers and ownership' }).click();
		await page.getByRole('button', { name: 'C', exact: true }).click();
		await page.getByRole('button', { name: '10 minutes' }).click();
		await page.getByRole('button', { name: 'Show my list' }).click();
		const entries = page.getByTestId('entry');
		await entries.first().waitFor();
		expect(await entries.count()).toBeGreaterThanOrEqual(3);
		await expect.poll(() => entries.first().getByTestId('reason').textContent()).toBe('A good place to start in Clings.');
		expect(await faults(page)).toEqual([]);
		await shot(page, `for-you-${colorScheme}`);

		// "Not now" takes it off; the list stays the same after a reload.
		const before = await entries.count();
		await entries.first().getByRole('button', { name: 'Not now' }).click();
		await expect.poll(() => entries.count()).toBe(before - 1);
		await page.reload();
		await expect.poll(() => entries.count()).toBe(before - 1);
	});

	it('is the first page after signing in, and its sliders change the list', async () => {
		const who = await newPerson();
		const page = await visitor('/login');
		await page.getByLabel('E-mail').fill(who.email);
		await page.getByLabel('Password').fill(who.password);
		await page.getByRole('button', { name: 'Sign in' }).click();
		await page.waitForURL('**/for-you');
		await page.getByRole('button', { name: 'Skip' }).click();
		await page.getByTestId('entry').first().waitFor();

		await page.goto('/account');
		const slider = page.getByLabel('Language basics');
		await slider.waitFor();
		await slider.fill('0');
		await page.getByRole('button', { name: 'Rust', exact: true }).click();
		expect(await faults(page)).toEqual([]);
		await page.getByRole('button', { name: 'Save' }).click();
		await page.getByText('Saved; your list for today follows').waitFor();

		await page.getByRole('navigation', { name: 'Pages' }).getByRole('link', { name: 'For you' }).click();
		await page.getByTestId('note').waitFor();
		expect(await heading(page).textContent()).toBe('For you');
	});

	it('fits a phone', async () => {
		const who = await newPerson();
		const page = await device(who, '/for-you', { viewport: { width: 360, height: 740 } });
		await page.getByRole('button', { name: 'Skip' }).click();
		await page.getByTestId('entry').first().waitFor();
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
		await page.goto('/account');
		await page.getByTestId('priorities').waitFor();
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
	});
});

describe('a review', () => {
	it('opens a copy of the original that saves nothing', async () => {
		const who = await newPerson();
		await who.browser.courses.saveWork({ exerciseId: 'rustlings/variables1', source: 'mine', version: 0n });
		const page = await device(who, '/concepts');
		await page.goto('/rustlings/variables1?review=rustlings%2Fvariables1');
		await page.getByTestId('review').waitFor();
		await expect.poll(() => page.getByTestId('editor').locator('.view-lines').innerText()).not.toContain('mine');
		// The saved code is still there.
		const { work } = await who.browser.courses.getExercise({ id: 'rustlings/variables1' });
		expect(work?.source).toBe('mine');
		expect(await faults(page)).toEqual([]);
	});
});
