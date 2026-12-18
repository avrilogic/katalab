// Spec 011 in a browser: an exercise in assembly, and "Show the assembly"
// beside a C exercise with its lines linked.
import { readFileSync } from 'node:fs';
import { describe, expect, inject, it } from 'vitest';
import { device, faults, file, heading, modes, result, shot, type, visitor } from './app.js';
import { newPerson } from '../api/client.js';

const asm = (path: string) => readFileSync(new URL(`../../../backend/asm/exercises/${path}`, import.meta.url), 'utf8');

describe.runIf(inject('hasRunner'))('the assembly course', () => {
	it.each(modes)('opens an exercise with its task and colours, and solves it, for %s', async (colorScheme) => {
		const page = await visitor('/assembly/add-two', { colorScheme });
		await expect.poll(() => heading(page).textContent()).toBe('Add two numbers');
		await page.getByTestId('editor').getByText('.globl add').waitFor();
		await page.getByText('By the calling convention').waitFor();
		await page.getByRole('button', { name: 'Run' }).click();
		await result(page).getByText('expected 5').waitFor({ timeout: 20_000 });
		await page.getByTestId('editor').click();
		await type(page, asm('add-two/solution.s'));
		await page.getByRole('button', { name: 'Run' }).click();
		await result(page).getByText('Solved').first().waitFor({ timeout: 20_000 });
		expect(await faults(page)).toEqual([]);
		await shot(page, `assembly-${colorScheme}`);
	});
});

describe.runIf(inject('hasRunner'))('show the assembly', () => {
	it.each(modes)('shows the listing beside C, links the lines and changes with the level, for %s', async (colorScheme) => {
		const me = await newPerson();
		const page = await device(me, '/clings/11_pointers/deref', { colorScheme });
		await page.getByTestId('editor').getByText('int').first().waitFor();
		await page.getByTestId('editor').click();
		await type(page, file('clings/11_pointers/deref.solution.c'));
		await page.getByRole('button', { name: 'Show the assembly' }).click();
		const view = page.getByTestId('assembly');
		await view.getByText('main:').waitFor({ timeout: 20_000 });
		const lines = view.locator('[data-source]');
		const first = lines.first();
		const line = Number(await first.getAttribute('data-source'));
		expect(line).toBeGreaterThan(0);
		await first.hover();
		await expect.poll(() => page.getByTestId('editor').locator('.kata-line-tutor').count()).toBeGreaterThan(0);
		const none = await view.textContent();
		await view.getByRole('radio', { name: /Full optimization/ }).click();
		await expect.poll(() => view.textContent(), { timeout: 20_000 }).not.toBe(none);
		expect(await faults(page)).toEqual([]);
		await shot(page, `show-assembly-${colorScheme}`);
	});

	it('is not offered to guests', async () => {
		const page = await visitor('/clings/11_pointers/deref');
		await page.getByTestId('editor').getByText('int').first().waitFor();
		expect(await page.getByRole('button', { name: 'Show the assembly' }).count()).toBe(0);
	});
});

describe.runIf(inject('hasRunner'))('the stepper', () => {
	it.each(modes)('steps back and shows the counter and the flags as they were, for %s', async (colorScheme) => {
		const page = await visitor('/assembly/sum-to', { colorScheme });
		await page.getByTestId('editor').getByText('.globl sum_to').waitFor();
		await page.getByTestId('editor').click();
		await type(page, asm('sum-to/solution.s'));
		await page.getByRole('button', { name: 'Run' }).click();
		await result(page).getByText('Solved').first().waitFor({ timeout: 20_000 });
		await page.getByRole('button', { name: 'Show the steps' }).click();
		const stepper = page.getByTestId('stepper');
		await stepper.getByTestId('step').getByText('Step 1 of 5000').waitFor();
		await expect.poll(() => page.getByTestId('editor').locator('.kata-line-step').count()).toBe(1);
		// The first call is sum_to(1): before step 6 dec has made rdi 0 and set ZF.
		for (let i = 0; i < 5; i++) await stepper.getByRole('button', { name: 'Forward' }).click();
		await stepper.getByTestId('step').getByText('Step 6 of').waitFor();
		const rdi = () => stepper.locator('[data-register="rdi"]').textContent();
		const zf = () => stepper.locator('[data-flag="ZF"]').getAttribute('data-on');
		expect([await rdi(), await zf()]).toEqual(['rdi 0x0', 'true']);
		// Three steps back: the counter and the zero flag as they were.
		await stepper.focus();
		for (let i = 0; i < 3; i++) await page.keyboard.press('ArrowLeft');
		await stepper.getByTestId('step').getByText('Step 3 of').waitFor();
		expect([await rdi(), await zf()]).toEqual(['rdi 0x1', 'false']);
		await page.keyboard.press('End');
		await stepper.getByTestId('step').getByText('Step 5000 of 5000').waitFor();
		await page.keyboard.press('Home');
		await stepper.getByTestId('step').getByText('Step 1 of').waitFor();
		await stepper.getByRole('radio', { name: 'Signed', exact: true }).click();
		await stepper.locator('[data-flag="ZF"]').waitFor();
		expect(await faults(page)).toEqual([]);
		await shot(page, `stepper-${colorScheme}`);
	});

	it('fits a phone', async () => {
		const page = await visitor('/assembly/sign', { viewport: { width: 360, height: 740 } });
		await page.getByTestId('editor').getByText('.globl sign').waitFor();
		await page.getByTestId('editor').click();
		await type(page, asm('sign/solution.s'));
		await page.getByRole('button', { name: 'Run' }).click();
		await result(page).getByText('Solved').first().waitFor({ timeout: 20_000 });
		await page.getByRole('button', { name: 'Show the steps' }).click();
		await page.getByTestId('stepper').waitFor();
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
	});
});
