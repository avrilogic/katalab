import axe from 'axe-core';
import type { Page } from 'playwright-core';
import { describe, expect, inject, it } from 'vitest';
import { newPerson } from '../api/client.js';
import { code, device, file, ready, result, shot, type, visitor } from './app.js';

/** What the automatic check for contrast, names and keyboard use finds. */
async function faults(page: Page) {
	await page.evaluate(axe.source);
	return page.evaluate(async () => {
		const { axe } = window as unknown as { axe: typeof import('axe-core') };
		// What is inside of Monaco is Monaco's.
		const { violations } = await axe.run(
			{ exclude: [['.monaco-editor']] },
			{ runOnly: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'] }
		);
		return violations.flatMap((v) => v.nodes.map((n) => `${v.id}: ${n.target.join(' ')}: ${n.failureSummary}`));
	});
}
const isDark = (page: Page) => page.evaluate(() => document.documentElement.classList.contains('dark'));
const modes = ['light', 'dark'] as const;

describe.each(modes)('by %s', (colorScheme) => {
	it('every page for guests can be read', async () => {
		const page = await visitor('/', { colorScheme });
		await page.getByRole('link', { name: 'Start' }).first().waitFor();
		expect(await isDark(page)).toBe(colorScheme === 'dark');
		expect(await faults(page)).toEqual([]);
		await shot(page, `design-start-${colorScheme}`);
		for (const path of ['/rustlings', '/login', '/register', '/password', '/imprint', '/privacy']) {
			await page.goto(path);
			await page.getByRole('heading', { level: 1 }).waitFor();
			expect(await faults(page), path).toEqual([]);
		}
	});

	it('the pages for members can be read', async () => {
		const page = await device(await newPerson(), '/account', { colorScheme });
		expect(await faults(page)).toEqual([]);
		await page.getByRole('button', { name: /Delete my account/ }).click();
		await page.getByRole('dialog').waitFor();
		await page.waitForTimeout(300);
		expect(await faults(page)).toEqual([]);
	});

	it.runIf(inject('hasRunner'))('the exercise page can be read, with a message of the compiler', async () => {
		const page = await visitor('/rustlings/variables1', { colorScheme });
		await ready(page, 'variables1');
		await page.keyboard.press('Control+Enter');
		await result(page).getByText('Does not compile').waitFor();
		expect(await faults(page)).toEqual([]);
		await shot(page, `design-exercise-${colorScheme}`);
	});
});

describe('the mode', () => {
	it('changes at once, stays, and leaves the code alone', async () => {
		const page = await visitor('/rustlings/if1', { colorScheme: 'light' });
		await ready(page, 'if1');
		await type(page, '// mine');
		const ground = () => page.getByTestId('editor').locator('.monaco-editor').first().evaluate((e) => getComputedStyle(e).backgroundColor);
		const before = await ground();
		await page.getByRole('button', { name: 'Appearance' }).click();
		await page.getByRole('menuitemradio', { name: 'Dark' }).click();
		await expect.poll(ground).not.toBe(before);
		expect(await code(page)).toBe('// mine');
		// Before any script of the app has run.
		await page.route('**/_app/**', (r) => r.abort());
		await page.goto('/', { waitUntil: 'commit' }).catch(() => {});
		await expect.poll(() => isDark(page)).toBe(true);
	});
	it('ignores a theme of former times', async () => {
		const page = await visitor('/', { colorScheme: 'light' });
		await page.evaluate(() => localStorage.setItem('mode-watcher-theme', 'tabletop'));
		await page.reload();
		await page.getByRole('link', { name: 'Start' }).first().waitFor();
		expect(await faults(page)).toEqual([]);
	});
});

describe('the ribbon', () => {
	it('names its lessons and leads to them by keyboard', async () => {
		const page = await visitor('/');
		const ribbon = page.getByRole('navigation', { name: 'Lessons of Rustlings' });
		await expect.poll(() => ribbon.getByRole('link').count()).toBe(28);
		const structs = ribbon.getByRole('link', { name: 'Structs, 0 of 3 solved' });
		await structs.focus();
		await ribbon.getByText('0 of 3').waitFor();
		await page.keyboard.press('Enter');
		await ready(page, 'structs1');
	});
	it('begins at the current lesson on a phone, and nothing is wider than it', async () => {
		const who = await newPerson();
		await who.browser.courses.saveWork({ exerciseId: 'rustlings/threads1', source: '// here', version: 0n });
		const page = await device(who, '/', { viewport: { width: 360, height: 740 } });
		const current = page.locator('.stop.current');
		await expect.poll(async () => (await current.boundingBox())?.x ?? -1).toBeGreaterThan(0);
		expect((await current.boundingBox())!.x).toBeLessThan(330);
		for (const path of ['/', '/rustlings', '/rustlings/threads1', '/login']) {
			await page.goto(path);
			await page.waitForTimeout(500);
			expect(await page.evaluate(() => document.documentElement.scrollWidth), path).toBeLessThanOrEqual(360);
		}
	});
	it('stands still', async () => {
		const page = await visitor('/', { reducedMotion: 'reduce' });
		await page.getByRole('link', { name: 'Start' }).first().waitFor();
		const running = await page.evaluate(() => document.getAnimations().filter((a) => a.playState === 'running').length);
		expect(running).toBe(0);
	});
});

describe('the exercise page', () => {
	it('shows as many lines as before', async () => {
		const page = await visitor('/rustlings/errors5');
		await ready(page, 'errors5');
		// Before this design it was 798 px in a window of 900.
		const box = await page.getByTestId('editor').boundingBox();
		expect(box!.height).toBeGreaterThanOrEqual(798);
	});
	it.runIf(inject('hasRunner'))('says when a new belt is earned', async () => {
		const who = await newPerson();
		// Yellow begins with a tenth: 8 of 80.
		const first = ['00_intro/start', '00_intro/comments', '01_variables/declaration'];
		const { courses } = await who.browser.courses.listCourses({});
		const ids = courses.find((c) => c.id === 'clings')!.lessons.flatMap((l) => l.exercises.map((e) => e.id)).slice(0, 8);
		expect(ids.slice(0, 3)).toEqual(first.map((x) => `clings/${x}`));
		const page = await device(who, `/${ids[0]}`);
		for (const [i, id] of ids.entries()) {
			await ready(page, id.split('/').at(-1)!);
			await type(page, file(`${id}.solution.c`));
			await page.keyboard.press('Control+Enter');
			await result(page).getByText('Solved', { exact: true }).waitFor();
			expect(await page.getByTestId('belt').count()).toBe(i === 7 ? 1 : 0);
			if (i < 7) await page.keyboard.press('Alt+N');
		}
		expect(await page.getByTestId('belt').textContent()).toContain('Yellow belt');
	});
});
