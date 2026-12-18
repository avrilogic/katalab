import { describe, expect, inject, it } from 'vitest';
import { groups } from '../../src/lib/admin/pages.js';
import { Browser, newPerson } from '../api/client.js';
import { device, faults, heading, modes, shot, visitor } from './app.js';

const admin = () => device({ ...inject('admin'), browser: new Browser() }, '/admin');

describe('the administration', () => {
	it('leads to each of its pages', async () => {
		const page = await admin();
		const nav = page.getByRole('navigation', { name: 'Administration' });
		await page.getByRole('heading', { name: 'This installation' }).waitFor();
		for (const p of groups.flatMap((g) => g.pages)) {
			await nav.locator(`a[href="${p.href}"]`).click();
			await expect.poll(() => heading(page).textContent()).toBe(p.label);
			expect(await nav.locator('[aria-current]').getAttribute('href')).toBe(p.href);
		}
	});

	it('is found at the old addresses', async () => {
		const page = await admin();
		for (const path of ['/accounts', '/tutor']) {
			await page.goto(path);
			await page.waitForURL(`**/admin${path}`);
		}
	});

	it('is not there for other members', async () => {
		const page = await device(await newPerson(), '/');
		await page.getByRole('link', { name: 'Explained' }).first().waitFor();
		expect(await page.getByRole('link', { name: 'Admin' }).count()).toBe(0);
		const calls: string[] = [];
		page.on('request', (r) => void (/TutorAdmin|ListAccounts/.test(r.url()) && calls.push(r.url())));
		for (const path of ['/admin', '/admin/accounts', '/admin/tutor/models']) {
			await page.goto(path);
			await expect.poll(() => heading(page).textContent()).toBe('Only for admins');
		}
		expect(await faults(page)).toEqual([]);
		expect(calls).toEqual([]);
	});

	it('asks guests to sign in', async () => {
		const page = await visitor('/admin/tutor/models');
		await page.waitForURL('**/login?next=%2Fadmin%2Ftutor%2Fmodels');
	});

	it('saves the limits', async () => {
		const page = await admin();
		await page.getByRole('link', { name: 'Usage and limits' }).click();
		const perDay = page.getByLabel('Per person and day');
		// The page fills the fields once the settings are there.
		await expect.poll(() => perDay.inputValue()).not.toBe('0');
		const before = await perDay.inputValue();
		await perDay.fill('77');
		// The answer of the server, not only the toast, before the page goes.
		const saved = page.waitForResponse((r) => r.url().endsWith('/SaveTutorSettings') && r.ok());
		await page.getByRole('button', { name: 'Save limits' }).click();
		await saved;
		await page.getByText('Saved').waitFor();
		await page.reload();
		await expect.poll(() => perDay.inputValue()).toBe('77');
		await perDay.fill(before);
		await page.getByRole('button', { name: 'Save limits' }).click();
		await page.getByText('Saved').waitFor();
	});

	it('can be read in both modes, on a desk and on a phone', async () => {
		for (const colorScheme of modes) {
			for (const viewport of [
				{ width: 1440, height: 900 },
				{ width: 360, height: 740 }
			]) {
				const page = await device({ ...inject('admin'), browser: new Browser() }, '/admin', { colorScheme, viewport });
				for (const p of groups.flatMap((g) => g.pages)) {
					await page.getByRole('navigation', { name: 'Administration' }).locator(`a[href="${p.href}"]`).click();
					await expect.poll(() => heading(page).textContent()).toBe(p.label);
					await page.waitForTimeout(250);
					await shot(page, `admin-${p.label}-${colorScheme}-${viewport.width}`);
					expect(await faults(page), p.href).toEqual([]);
					expect(await page.evaluate(() => document.documentElement.scrollWidth), p.href).toBeLessThanOrEqual(viewport.width);
				}
			}
		}
		// Every page of the administration four times takes about a minute.
	}, 120_000);
});
