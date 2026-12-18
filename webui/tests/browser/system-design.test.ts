// Spec 010 in a browser: lessons with their models and checks, a design task
// drawn by mouse and keyboard, and the tutor's review.
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import type { Page } from 'playwright-core';
import { agree, Browser, newPerson, withTutor } from '../api/client.js';
import { device, faults, heading, modes, saving, shot, visitor } from './app.js';

const lessons = ['scale-out', 'estimates', 'latency', 'approach', 'load-balancing', 'caching', 'cdn', 'replication', 'consistent-hashing', 'queues', 'rate-limiting'];
const taskId = 'system-design/link-shortener';

/** Answers every check of a lesson right, with the answers the server sends to the page. */
async function answerAll(page: Page, id: string) {
	const checks = (await new Browser().courses.getExercise({ id })).exercise!.lesson!.checks;
	const cards = page.getByTestId('check');
	for (const [i, c] of checks.entries()) {
		const card = cards.nth(i);
		if (c.kind === 'choice') await card.getByRole('radio', { name: c.options[c.correct]!.text }).check();
		else if (c.kind === 'estimate') await card.getByRole('textbox').fill(String(c.value));
		else {
			// Move each item up to its place.
			for (const [at, item] of c.items.entries()) {
				const now = (await card.getByTestId('item').allTextContents()).findIndex((t) => t.includes(item));
				for (let k = now; k > at; k--) await card.getByRole('button', { name: `Move up: ${item}` }).click();
			}
		}
		await card.getByRole('button', { name: 'Check' }).click();
		await expect.poll(() => card.getAttribute('data-right')).toBe('true');
	}
}

describe('the course page', () => {
	it.each(modes)('lists the parts with lessons and tasks, for %s', async (colorScheme) => {
		const page = await visitor('/system-design', { colorScheme });
		await page.getByTestId('parts').getByRole('heading', { name: /Building blocks/ }).waitFor();
		await page.getByRole('link', { name: /A link shortener/ }).waitFor();
		await page.getByText('System Design Interview').waitFor();
		expect(await faults(page)).toEqual([]);
		await shot(page, `system-design-${colorScheme}`);
	});
});

describe('a lesson', () => {
	it.each(modes)('opens with its model, changes with the controls, and is done when every check is right, for %s', async (colorScheme) => {
		const page = await visitor('/system-design/caching', { colorScheme });
		await expect.poll(() => heading(page).textContent()).toBe('How much does a cache take off the database?');
		const verdict = page.getByTestId('caching').getByTestId('verdict');
		await verdict.getByText('The database is overloaded.').waitFor();
		// The independent test of story 1: more reads and a larger cache.
		await page.getByRole('radio', { name: '95 %' }).check({ force: true });
		await page.getByRole('radio', { name: '20 %' }).check({ force: true });
		await verdict.getByText('The database copes').waitFor();
		await page.getByTestId('rule').waitFor();
		expect(await faults(page)).toEqual([]);
		await shot(page, `lesson-${colorScheme}`);

		// A wrong choice explains itself (story 2.2).
		const first = page.getByTestId('check').first();
		await first.getByRole('radio', { name: /profile pages/ }).check();
		await first.getByRole('button', { name: 'Check' }).click();
		await first.getByTestId('feedback').getByText('Profiles are read far more often').waitFor();
		// An estimate shows the worked calculation, right or wrong (story 2.1).
		const estimate = page.locator('[data-testid=check][data-kind=estimate]').first();
		await estimate.getByRole('textbox').fill('5,000');
		await estimate.getByRole('button', { name: 'Check' }).click();
		await estimate.getByTestId('feedback').getByText('1,000 reads a second').waitFor();
		expect(await estimate.getByTestId('feedback').locator('.katex').count()).toBeGreaterThan(0);

		await answerAll(page, 'system-design/caching');
		await page.getByTestId('completion').getByText('The lesson is done.').waitFor();
		await page.getByRole('link', { name: /^Next:/ }).waitFor();
	});

	it.each(modes)('shows formulas as formulas, and where an order starts, for %s', async (colorScheme) => {
		const page = await visitor('/system-design/scale-out', { colorScheme, viewport: { width: 360, height: 740 } });
		const busy = page.getByTestId('check').filter({ hasText: 'when the server is 90 % busy' });
		// A fraction with a line, and nothing of LaTeX or a sign for division beside it.
		await busy.locator('.katex-display .mfrac .frac-line').waitFor();
		expect(await busy.innerText()).not.toMatch(/\$|÷/);
		await busy.getByRole('textbox').fill('200');
		await busy.getByRole('button', { name: 'Check' }).click();
		await busy.getByTestId('feedback').getByText('200 ms', { exact: true }).waitFor();
		await busy.scrollIntoViewIfNeeded();
		await shot(page, `formula-${colorScheme}`);
		const order = page.locator('[data-testid=check][data-kind=order]');
		await order.getByText('You start with: one server runs the app and the database.').waitFor();
		expect(await order.getByTestId('item').count()).toBe(3);
		await order.scrollIntoViewIfNeeded();
		await shot(page, `order-${colorScheme}`);
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
		expect(await faults(page)).toEqual([]);
		await page.goto('/algorithms/kth-loudest/python');
		await page.getByText('Limits.').locator('..').locator('.katex').first().waitFor();
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
		await page.goto('/explained/two-pointers');
		await page.locator('.mfrac').waitFor();
		expect(await faults(page)).toEqual([]);
	});

	it('works without the server once loaded, and is noted when the connection is back (SC-004)', async () => {
		const page = await visitor('/system-design/consistent-hashing');
		await page.getByTestId('consistent-hashing').waitFor();
		await page.context().setOffline(true);
		await page.getByRole('button', { name: 'Add a server' }).click();
		await page.getByTestId('moved').waitFor();
		await answerAll(page, 'system-design/consistent-hashing');
		await page.getByTestId('completion').getByText('no connection').waitFor();
		await page.context().setOffline(false);
		await page.getByTestId('completion').getByText('The lesson is done.').waitFor();
	});

	it('shows the scenarios of story 1: a ring, three rate limiters, a network cut', async () => {
		const page = await visitor('/system-design/rate-limiting');
		const limits = page.getByTestId('rate-limiting');
		for (const name of ['Token bucket', 'Fixed window', 'Sliding window']) await limits.getByText(name).first().waitFor();
		await page.goto('/system-design/replication');
		await page.getByTestId('replication').waitFor();
		expect(await page.getByTestId('side').count()).toBeGreaterThan(1);
	});

	it.each(lessons)('%s has a working model and no faults', async (id) => {
		const page = await visitor(`/system-design/${id}`);
		await page.getByTestId(id).waitFor();
		await page.getByTestId('verdict').first().waitFor();
		expect(await faults(page)).toEqual([]);
	});

	it('fits a phone', async () => {
		for (const id of ['caching', 'consistent-hashing', 'rate-limiting', 'queues']) {
			const page = await visitor(`/system-design/${id}`, { viewport: { width: 360, height: 740 } });
			await page.getByTestId(id).waitFor();
			expect(await page.evaluate(() => document.documentElement.scrollWidth), id).toBeLessThanOrEqual(360);
		}
	});
});

describe('a design task', () => {
	it.each(modes)('is drawn by keyboard, kept, compared with the example and ticked by a guest, for %s', async (colorScheme) => {
		const page = await visitor(`/${taskId}`, { colorScheme });
		await page.getByRole('heading', { name: 'A link shortener' }).waitFor();
		await page.getByTestId('add-client').click();
		await page.getByTestId('add-database').click();
		// The new database is selected: label it, then connect it to the client.
		const panel = page.getByTestId('box-panel');
		await panel.getByLabel('Label', { exact: true }).fill('Links');
		await panel.getByLabel('Kind of database').selectOption('key_value');
		await panel.getByLabel('Arrow to').selectOption({ label: 'Client' });
		await panel.getByLabel('Arrow label').fill('answers');
		await panel.getByRole('button', { name: 'Add arrow' }).click();
		// The keyboard moves a box.
		const client = page.getByRole('button', { name: /^Client, Client/ });
		const before = await client.getAttribute('transform');
		await client.focus();
		await page.keyboard.press('Shift+ArrowDown');
		await expect.poll(() => client.getAttribute('transform')).not.toBe(before);
		await page.getByText('The diagram as text').click();
		await page.getByTestId('diagram-text').getByText('Arrow from "Links" to "Client": answers.').waitFor();
		await page.getByRole('tab', { name: 'Steps' }).click();
		await page.getByLabel('1. Requirements').fill('Short links that redirect');
		await expect.poll(() => saving(page).textContent()).toBe('Kept in this browser');
		expect(await faults(page)).toEqual([]);
		await shot(page, `task-${colorScheme}`);

		await page.reload();
		await page.getByTestId('diagram-text').getByText('Box "Links" (Database, key-value).', { exact: false }).waitFor({ state: 'attached' });
		await page.getByTestId('submit').click();
		const tab = page.getByTestId('review-tab');
		await tab.getByTestId('example').getByText('One possible design').waitFor();
		await tab.getByTestId('example').getByText('Puts a cache in front of the database').waitFor();
		await page.getByTestId('tick').click();
		await tab.getByText('This task is done.').waitFor();
	});

	it('fits a phone', async () => {
		const page = await visitor(`/${taskId}`, { viewport: { width: 360, height: 740 } });
		await page.getByTestId('add-service').click();
		expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(360);
	});
});

describe('the review', () => {
	let t: Awaited<ReturnType<typeof withTutor>>;
	beforeAll(async () => {
		t = await withTutor();
	});
	afterAll(() => t.admin.tutorAdmin.saveTutorSettings({ settings: { ...t.settings, enabled: false } }));

	it('lists every rubric point, and a suggested diagram is taken over (stories 4.1, 4.4)', async () => {
		const who = await newPerson();
		await agree(who.browser, taskId);
		const source = JSON.stringify({ v: 1, steps: { requirements: 'no cache, draw it' }, diagram: { boxes: [{ id: 'b1', kind: 'client', label: 'Browser', x: 20, y: 20 }], arrows: [] } });
		await who.browser.courses.saveWork({ exerciseId: taskId, source, version: 0n });
		const page = await device(who, `/${taskId}`);
		await page.getByTestId('submit').click();
		const review = page.getByTestId('review-tab').getByTestId('review');
		await review.getByText('Not every must-have is covered yet.').waitFor();
		await review.locator('[data-testid=review-point][data-state=missing]').getByText('Puts a cache in front').waitFor();
		await review.getByRole('link', { name: 'The lesson about it' }).waitFor();
		expect(await faults(page)).toEqual([]);
		await shot(page, 'task-review');

		await page.getByRole('tab', { name: 'Tutor' }).click();
		const change = page.getByTestId('diagram-change').first();
		await change.getByText('+ box "Redirect cache" (Cache)').waitFor();
		await change.getByRole('button', { name: 'Take it over' }).click();
		await page.getByRole("button", { name: /^Redirect cache, Cache/ }).waitFor();
		await change.getByRole('button', { name: 'Undo' }).click();
		await expect.poll(() => page.getByRole("button", { name: /^Redirect cache, Cache/ }).count()).toBe(0);
	});
});
