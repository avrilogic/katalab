import { describe, expect, it } from 'vitest';
import { code, faults, modes, ready, shot, type, visitor } from './app.js';

const pages = ['/explained', '/explained/data-types', '/explained/optimizer', '/explained/lifetimes'];

describe('the explainers', () => {
	it.each(modes)('can be read by %s', async (colorScheme) => {
		const page = await visitor(undefined, { colorScheme });
		for (const path of pages) {
			await page.goto(path);
			await page.getByRole('heading', { level: 1 }).waitFor();
			await page.waitForTimeout(400);
			expect(await faults(page), path).toEqual([]);
			await shot(page, `explain-${path.split('/').at(-1)}-${colorScheme}`);
		}
	});

	it('fit a phone', async () => {
		const page = await visitor(undefined, { viewport: { width: 360, height: 740 } });
		for (const path of pages) {
			await page.goto(path);
			await page.getByRole('heading', { level: 1 }).waitFor();
			await page.waitForTimeout(300);
			expect(await page.evaluate(() => document.documentElement.scrollWidth), path).toBeLessThanOrEqual(360);
		}
	});

	it('show what happens on a laptop without scrolling', async () => {
		const page = await visitor('/explained/data-types', { viewport: { width: 1366, height: 768 } });
		const box = await page.getByRole('heading', { name: 'A plain char' }).boundingBox();
		expect(box!.y).toBeLessThan(768);
		await page.goto('/explained/lifetimes');
		const verdict = await page.getByTestId('verdict').boundingBox();
		expect(verdict!.y + verdict!.height).toBeLessThan(768);
	});

	it('answer by keyboard, at once and without the server', async () => {
		const page = await visitor('/explained/data-types');
		await page.getByText('-1294967296').waitFor();
		await page.context().setOffline(true);
		await page.getByRole('radio', { name: /Windows/ }).focus();
		const start = Date.now();
		await page.keyboard.press('ArrowRight');
		await page.getByText('3000000000', { exact: true }).last().waitFor();
		await expect.poll(() => page.getByText('-1294967296').count(), { interval: 5 }).toBe(0);
		expect(Date.now() - start).toBeLessThan(400);
		await page.keyboard.press('ArrowRight');
		await page.getByText('228').waitFor();
		expect(page.url()).toContain('machine=linux-arm');
		await page.context().setOffline(false);
		// The address is enough to see the same.
		const other = await visitor(new URL(page.url()).pathname + new URL(page.url()).search);
		await other.getByText('228').waitFor();
	});

	it('open in their first state if the address names an unknown one', async () => {
		const page = await visitor('/explained/lifetimes?program=gone');
		await page.getByRole('heading', { name: 'b does not live long enough' }).waitFor();
	});

	it('show how the loop goes and comes back', async () => {
		const page = await visitor('/explained/optimizer');
		await expect.poll(() => page.getByTestId('count').textContent()).toBe('1 instruction');
		await page.getByText('With _Atomic').click();
		await expect.poll(() => page.getByTestId('count').textContent()).toBe('4 instructions');
		await page.getByText('Adding up').click();
		await expect.poll(() => page.getByRole('radio', { name: 'With _Atomic' }).count()).toBe(0);
		await page.getByTestId('says').getByText('The same as before').waitFor();
	});

	it('are reached from an exercise, and the exercise is as it was', async () => {
		const page = await visitor('/rustlings/lifetimes1');
		await ready(page, 'lifetimes1');
		await type(page, '// mine');
		await page.getByRole('link', { name: 'Explained: How long does a borrow live?' }).click();
		await page.getByTestId('verdict').waitFor();
		await page.getByRole('link', { name: /Lifetimes.*Rustlings/ }).click();
		await ready(page, 'lifetimes1');
		expect(await code(page)).toBe('// mine');
		// And by the search.
		await page.keyboard.press('Alt+P');
		await page.getByPlaceholder('Name of an exercise').fill('how big');
		await page.keyboard.press('Enter');
		await page.getByRole('heading', { name: 'How big is a long?' }).waitFor();
	});
});
