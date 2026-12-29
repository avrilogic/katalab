import { describe, expect, inject, it } from 'vitest';
import { newPerson } from '../api/client.js';
import { outOfOrder, reported } from '../api/postgate.js';
import { device, faults, modes, ready, result, shot, visitor } from './app.js';

const postgate = inject('postgate');
const titled = async (title: string) => (await reported(postgate)).filter((r) => r.title === title);

describe('reporting a problem', () => {
	it('a guest reports from a lesson, and a lost connection costs nothing', async () => {
		const title = `Lost ${crypto.randomUUID()}`;
		const page = await visitor('/explained');
		await page.getByRole('button', { name: 'Report a problem' }).first().click();
		const dialog = page.getByTestId('report');
		await dialog.getByLabel('In one line').fill(title);
		await dialog.getByLabel('Description').fill('It is gone.');
		await dialog.getByLabel(/How to reach you/).fill('me@example.test');
		expect(await dialog.getByTestId('details').innerText()).toContain('/explained');
		// A large picture is made small before it goes.
		const png = await page.evaluate(async () => {
			const c = Object.assign(document.createElement('canvas'), { width: 3000, height: 2000 });
			const x = c.getContext('2d')!;
			const noise = x.createImageData(3000, 2000);
			for (let i = 0; i < noise.data.length; i++) noise.data[i] = i % 4 === 3 ? 255 : (i * 7919) % 251;
			x.putImageData(noise, 0, 0);
			return c.toDataURL('image/png').split(',')[1]!;
		});
		await dialog.locator('input[type=file]').setInputFiles({ name: 'a.png', mimeType: 'image/png', buffer: Buffer.from(png, 'base64') });
		await dialog.getByAltText('What you send along').waitFor();

		await outOfOrder(postgate, true);
		await dialog.getByRole('button', { name: 'Send' }).click();
		expect(await dialog.getByRole('alert').innerText()).toContain('try again');
		await outOfOrder(postgate, false);
		await dialog.getByRole('button', { name: 'Send' }).click();
		await dialog.getByText('Thank you').waitFor();

		const [got, ...more] = await titled(title);
		expect(more).toEqual([]);
		expect(got).toMatchObject({ kind: 'KIND_BUG', page: '/explained', reporter: { name: 'me@example.test' } });
		expect(got!.screenshot).toMatch(/^\/9j\//); // a JPEG now
		expect(Buffer.from(got!.screenshot!, 'base64').length).toBeLessThanOrEqual(600 * 1024);
	});

	it('a member reports from an exercise, and decides what goes along', async () => {
		const page = await device(await newPerson(), '/rustlings/intro1');
		await ready(page, 'intro1');
		if (inject('hasRunner')) {
			await page.keyboard.press('Control+Enter');
			await expect.poll(() => result(page).innerText(), { timeout: 30_000 }).toContain('Solved');
		}
		for (const agreed of [true, false]) {
			const title = `Agreed ${agreed} ${crypto.randomUUID()}`;
			await page.getByRole('button', { name: /^Account/ }).click();
			await page.getByRole('menuitem', { name: 'Report a problem' }).click();
			const dialog = page.getByTestId('report');
			expect(await dialog.getByLabel(/How to reach you/).count()).toBe(0);
			await dialog.getByRole('button', { name: 'Idea' }).click();
			await dialog.getByLabel('In one line').fill(title);
			await dialog.getByLabel('Description').fill('More of it.');
			if (!agreed) await dialog.getByLabel('Send this along').click();
			await dialog.getByRole('button', { name: 'Send' }).click();
			await dialog.getByText('it stands at the bell').waitFor();
			await dialog.getByRole('button', { name: 'Close' }).first().click();
			await dialog.waitFor({ state: 'hidden' });
			const [got] = await titled(title);
			expect(got!.kind).toBe('KIND_IDEA');
			if (agreed) {
				expect(got!.context).toContainEqual({ name: 'exercise', value: 'rustlings/intro1' });
				if (inject('hasRunner')) expect(got!.context).toContainEqual({ name: 'last result', value: 'Solved' });
			} else for (const k of ['page', 'browser', 'context']) expect(got).not.toHaveProperty(k);
		}
	});

	it.each(modes)('is accessible and fits a phone, %s', async (colorScheme) => {
		for (const width of [1440, 360]) {
			const page = await visitor('/', { viewport: { width, height: 800 }, colorScheme });
			await page.getByRole('button', { name: 'Report a problem' }).last().click();
			await page.getByTestId('report').waitFor();
			await page.waitForTimeout(400); // it fades in
			await shot(page, `report-${colorScheme}-${width}`);
			expect(await faults(page)).toEqual([]);
			expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
		}
	});
});
