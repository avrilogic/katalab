import type { Locator } from 'playwright-core';
import { afterAll, beforeAll, describe, expect, inject, it } from 'vitest';
import { agree, newPerson, withTutor } from '../api/client.js';
import { code, device, faults, modes, ready, result, shot, type, visitor } from './app.js';

const broken = 'fn bigger(a: i32, b: i32) -> i32 {\n    a > b\n}\n\nfn main() {}\n';
const exerciseId = 'rustlings/if1';

let t: Awaited<ReturnType<typeof withTutor>>;
beforeAll(async () => {
	t = await withTutor();
});
// The other tests look at the pages as they are without a tutor.
afterAll(() => t.admin.tutorAdmin.saveTutorSettings({ settings: { ...t.settings, enabled: false } }));

describe('the tutor', () => {
	it.runIf(inject('hasRunner'))('explains an error after an agreement, and marks the lines', async () => {
		const page = await device(await newPerson(), '/rustlings/if1');
		await ready(page, 'if1');
		await type(page, broken);
		await page.keyboard.press('Control+Enter');
		await result(page).getByText('Does not compile').waitFor();
		await page.getByRole('button', { name: 'Explain this error' }).click();
		await page.getByTestId('tutor-agree').getByText('Test AI').waitFor();
		await shot(page, 'tutor-1-agree');
		await page.getByRole('button', { name: 'I agree, ask' }).click();

		const tutor = page.getByTestId('tutor');
		await tutor.getByText('You asked: Explain this error').waitFor();
		const line = tutor.getByRole('button', { name: 'line 2', exact: true });
		await line.waitFor();
		const marks = page.locator('.kata-line-tutor');
		await expect.poll(() => marks.count()).toBe(1);
		await shot(page, 'tutor-2-answer');
		// The place leads to the line; the first change takes the mark away.
		await line.click();
		await page.keyboard.type(' ');
		await expect.poll(() => marks.count()).toBe(0);

		// A question of one's own, and the conversation is there after a reload.
		await page.getByLabel('Your question').fill('And why?');
		await page.keyboard.press('Enter');
		await tutor.getByText('You asked: And why?').waitFor();
		await page.reload();
		await ready(page, 'if1');
		await page.keyboard.press('Alt+T');
		await tutor.getByText('You asked: And why?').waitFor();
		await page.getByRole('button', { name: 'Delete this conversation' }).click();
		await expect.poll(() => tutor.getByText('You asked').count()).toBe(0);
	});

	it('explains what is selected', async () => {
		const who = await newPerson();
		await agree(who.browser, exerciseId);
		const page = await device(who, '/rustlings/if1');
		await ready(page, 'if1');
		expect(await page.getByRole('button', { name: 'Explain', exact: true }).count()).toBe(0);
		await type(page, broken);
		await page.keyboard.press('Control+Home');
		await page.keyboard.press('Shift+ArrowDown');
		await page.keyboard.press('Shift+ArrowDown');
		await page.getByRole('button', { name: 'Explain', exact: true }).click();
		await page.getByTestId('tutor').getByText('You asked: Explain: lines 1 to 2').waitFor();
		expect(await code(page)).toContain('a > b');
	});

	it('cannot bring anything but text into the page', async () => {
		const who = await newPerson();
		await agree(who.browser, exerciseId);
		const page = await device(who, '/rustlings/if1');
		const elsewhere: string[] = [];
		page.on('request', (r) => void (r.url().includes('evil.example') && elsewhere.push(r.url())));
		await ready(page, 'if1');
		await page.keyboard.press('Alt+T');
		await page.getByLabel('Your question').fill('be hostile');
		await page.keyboard.press('Enter');
		const tutor = page.getByTestId('tutor');
		await tutor.getByText('click me').waitFor();
		await tutor.getByText('<iframe srcdoc=').waitFor();
		await page.getByRole('button', { name: 'Wrong or unhelpful' }).waitFor();
		expect(await tutor.locator('script, img, iframe, style, animate, table, a[href*="javascript"], a[href*="evil"]').count()).toBe(0);

		// The admin reads it as well.
		const { messages } = await who.browser.tutor.getTutor({ exerciseId });
		await who.browser.tutor.reportTutor({ messageId: messages[1]!.id });
		expect(await page.evaluate(() => (window as { hacked?: number }).hacked)).toBeUndefined();
		const admin = await device({ ...inject('admin'), browser: t.admin }, '/tutor');
		await admin.getByRole('tab', { name: /Reports/ }).click();
		await admin.getByText('click me').first().waitFor();
		expect(await admin.locator('article').locator('script, img, iframe, style').count()).toBe(0);
		expect(await admin.evaluate(() => (window as { hacked?: number }).hacked)).toBeUndefined();
		await t.admin.tutorAdmin.dismissTutorReport({ messageId: messages[1]!.id });
		expect(elsewhere).toEqual([]);
	});

	it.runIf(inject('hasRunner'))('shows a change, and the learner decides', async () => {
		const who = await newPerson();
		await agree(who.browser, exerciseId);
		const page = await device(who, '/rustlings/if1');
		await ready(page, 'if1');
		await type(page, broken);
		await page.keyboard.press('Alt+T');
		await page.getByRole('button', { name: 'Show me the change' }).click();
		const change = page.getByTestId('change');
		await change.getByText('with this the exercise passes').waitFor();
		await shot(page, 'tutor-6-change');
		// All of it is in sight, not behind the field.
		const bottom = async (what: Locator) => (await what.boundingBox())!;
		const [buttons, field] = [await bottom(change.getByRole('button', { name: 'Take over' })), await bottom(page.getByRole('button', { name: 'Show me the next step' }))];
		expect(buttons.y + buttons.height).toBeLessThan(field.y);
		expect(await code(page)).toContain('    a > b');
		await change.getByRole('button', { name: 'Take over' }).click();
		await expect.poll(() => code(page)).toContain('if a > b { a } else { b }');
		await change.getByText('Taken over').waitFor();
		// One keystroke takes it back.
		await page.getByTestId('editor').locator('.view-line').first().click();
		await page.keyboard.press('Control+Z');
		await expect.poll(() => code(page)).not.toContain('else');
		expect(await code(page)).toContain('    a > b');

		// Other code at this place: nothing is put into it.
		await page.reload();
		await ready(page, 'if1');
		await type(page, broken.replace('a > b', 'b > a'));
		await page.keyboard.press('Alt+T');
		await change.getByText('another one by now').waitFor();
		expect(await change.getByRole('button', { name: 'Take over' }).count()).toBe(0);
	});

	it('draws pictures step by step', async () => {
		const who = await newPerson();
		await agree(who.browser, exerciseId);
		const page = await device(who, '/rustlings/if1');
		await ready(page, 'if1');
		await page.keyboard.press('Alt+T');
		const ask = async (text: string) => {
			await page.getByLabel('Your question').fill(text);
			await page.keyboard.press('Enter');
			await page.getByTestId('tutor').getByText(`You asked: ${text}`).waitFor();
		};
		await ask('draw memory');
		const picture = page.getByTestId('picture').first();
		const says = picture.getByTestId('picture-says');
		await says.getByText('a owns the list').waitFor();
		expect(await picture.locator('path.stroke-primary, path.stroke-destructive').count()).toBe(1);
		await shot(page, 'tutor-7-memory');
		await picture.getByRole('button', { name: 'Next' }).click();
		await says.getByText('b is the owner now.').waitFor();
		expect(await picture.locator('path.stroke-primary, path.stroke-destructive').count()).toBe(3);
		await shot(page, 'tutor-7-memory-2');
		await picture.getByRole('button', { name: 'Play' }).click();
		await says.getByText('The list is given back.').waitFor();
		await picture.getByRole('button', { name: 'Show it large' }).click();
		await page.getByRole('dialog').getByText('a owns the list').first().waitFor();
		await page.keyboard.press('Escape');

		await ask('draw lives');
		await page.getByText('Line 5: x is gone here').waitFor();
		await shot(page, 'tutor-8-lives');
		expect(await faults(page)).toEqual([]);

		await ask('draw page');
		await page.getByTestId('picture-page').click();
		await page.waitForURL('**/explained/ownership?language=rust&program=moved');
	});

	it('draws bytes, sequences and flows', async () => {
		const who = await newPerson();
		await agree(who.browser, exerciseId);
		for (const colorScheme of modes) {
			for (const viewport of [
				{ width: 1440, height: 900 },
				{ width: 360, height: 740 }
			]) {
				const page = await device(who, '/rustlings/if1', { colorScheme, viewport });
				await ready(page, 'if1');
				await page.getByRole('tab', { name: 'Tutor' }).click();
				for (const [what, title] of [
					['bytes', 'Where is the room in this struct?'],
					['sequence', 'Who waits for whom?'],
					['flow', 'When does the loop end?']
				] as const) {
					await page.getByLabel('Your question').fill(`draw ${what}`);
					await page.keyboard.press('Enter');
					await expect.poll(() => page.getByRole('button', { name: 'Stop' }).count()).toBe(0);
					const picture = page.getByTestId('picture').filter({ hasText: title }).last();
					await picture.waitFor();
					await picture.scrollIntoViewIfNeeded();
					await shot(page, `tutor-9-${what}-${colorScheme}-${viewport.width}`);
				}
				expect(await faults(page)).toEqual([]);
				expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(viewport.width);
				await who.browser.tutor.clearTutor({});
			}
		}
	});

	it.runIf(inject('hasRunner'))('offers help after three failed runs, and looks back after the last one', async () => {
		const who = await newPerson();
		await agree(who.browser, exerciseId);
		const page = await device(who, '/rustlings/if1');
		await ready(page, 'if1');
		const offer = page.getByTestId('offer');
		for (const [i, text] of ['x', broken, broken + '// again'].entries()) {
			expect(await offer.count()).toBe(0);
			await type(page, text);
			await page.keyboard.press('Control+Enter');
			await expect.poll(() => result(page).textContent()).toContain('Does not compile');
			await page.waitForTimeout(i ? 1500 : 300);
		}
		await offer.getByText('Stuck?').waitFor();
		await shot(page, 'tutor-10-offer');
		await offer.getByRole('button', { name: 'Show me' }).click();
		await page.getByTestId('tutor').getByText('You asked: Show me the next step').waitFor();

		await page.getByRole('tab', { name: 'Task' }).click();
		await offer.getByRole('button', { name: /again/ }).click();
		expect(await offer.count()).toBe(0);
		await page.reload();
		await ready(page, 'if1');
		await type(page, broken.replace('a > b', 'if a > b { a } else { b }'));
		await page.keyboard.press('Control+Enter');
		await result(page).getByText('Solved', { exact: true }).waitFor();
		await page.getByRole('button', { name: 'What was good?' }).click();
		await page.getByTestId('tutor').getByText('You asked: What was good?').waitFor();
	});

	it('draws hostile data as text', async () => {
		const who = await newPerson();
		await agree(who.browser, exerciseId);
		const page = await device(who, '/rustlings/if1');
		await ready(page, 'if1');
		await page.keyboard.press('Alt+T');
		await page.getByLabel('Your question').fill('draw hostile');
		await page.keyboard.press('Enter');
		const tutor = page.getByTestId('tutor');
		await expect.poll(() => tutor.getByTestId('picture').count()).toBe(2);
		await tutor.getByText('<img src=x').first().waitFor();
		await page.getByLabel('Your question').fill('draw more hostile');
		await page.keyboard.press('Enter');
		await expect.poll(() => tutor.getByTestId('picture').count()).toBe(4);
		expect(await tutor.locator('script, img, iframe, a[href*="evil"]').count()).toBe(0);
		expect(await page.evaluate(() => (window as { hacked?: number }).hacked)).toBeUndefined();
	});

	it('can be stopped', async () => {
		const who = await newPerson();
		await agree(who.browser, exerciseId);
		const page = await device(who, '/rustlings/if1');
		await ready(page, 'if1');
		await page.keyboard.press('Alt+T');
		await page.getByLabel('Your question').fill('slow please');
		await page.keyboard.press('Enter');
		await page.getByTestId('tutor').getByText('Look at').waitFor();
		await page.getByRole('button', { name: 'Stop' }).click();
		await page.getByText('This answer is not complete.').waitFor();
	});

	it('invites guests', async () => {
		const page = await visitor('/rustlings/if1');
		await ready(page, 'if1');
		await page.keyboard.press('Alt+T');
		await page.getByTestId('tutor-guest').getByRole('link', { name: 'Create a free account' }).waitFor();
	});

	it('is accessible, also on a phone', async () => {
		const who = await newPerson();
		await agree(who.browser, exerciseId);
		for (const colorScheme of modes) {
			for (const viewport of [
				{ width: 1440, height: 900 },
				{ width: 360, height: 740 }
			]) {
				const page = await device(who, '/rustlings/if1', { colorScheme, viewport });
				await ready(page, 'if1');
				await page.getByRole('tab', { name: 'Tutor' }).click();
				await page.getByLabel('Your question').fill('draw memory');
				await page.keyboard.press('Enter');
				await page.getByRole('button', { name: 'Wrong or unhelpful' }).first().waitFor();
				await expect.poll(() => page.getByRole('button', { name: 'Stop' }).count()).toBe(0);
				await shot(page, `tutor-3-${colorScheme}-${viewport.width}`);
				expect(await faults(page)).toEqual([]);
				expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(viewport.width);
			}
		}
	});
});

describe('the administration', () => {
	it('publishes a picture that has helped', async () => {
		const who = await newPerson();
		await agree(who.browser, exerciseId);
		const page = await device(who, '/rustlings/if1');
		await ready(page, 'if1');
		await page.keyboard.press('Alt+T');
		await page.getByLabel('Your question').fill('draw flow');
		await page.keyboard.press('Enter');
		await page.getByRole('button', { name: 'This helped' }).click();
		await page.getByText('Thank you. If it is good for others').waitFor();

		const admin = await device({ ...inject('admin'), browser: t.admin }, '/tutor');
		await admin.getByRole('tab', { name: /Pictures/ }).click();
		const waiting = admin.getByRole('article', { name: 'When does the loop end?' }).first();
		await waiting.getByRole('button', { name: 'Edit' }).click();
		const about = `a loop and its end ${Date.now()}`;
		await admin.getByLabel('When it fits, in a line').fill(about);
		await admin.getByRole('button', { name: 'Save' }).click();
		const mine = admin.getByRole('article', { name: about });
		await mine.getByRole('button', { name: 'Publish' }).click();
		await mine.getByText('shown 0×').waitFor();
		await shot(admin, 'tutor-11-catalogue');

		await page.getByLabel('Your question').fill(`draw finished: ${about}`);
		await page.keyboard.press('Enter');
		await expect.poll(() => page.getByTestId('picture').count()).toBe(2);
		// There is nothing to keep about a picture of the catalogue.
		expect(await page.getByRole('button', { name: 'This helped' }).count()).toBe(0);
		await mine.getByRole('button', { name: 'Discard' }).click();
		await expect.poll(() => mine.count()).toBe(0);
	});

	it('adds a provider, a model and gives it a function', async () => {
		const admin = { ...inject('admin'), browser: t.admin };
		const page = await device(admin, '/tutor');
		await page.getByRole('tab', { name: 'Models' }).click();
		await page.getByRole('button', { name: 'New provider' }).click();
		const name = `Browser AI ${Date.now()}`;
		await page.getByLabel('Name').fill(name);
		await page.getByLabel('Kind').selectOption({ label: 'OpenAI, or a server that speaks like it' });
		await page.getByLabel('Address').selectOption(inject('model') + '/v1');
		await page.getByLabel('Key').fill('sk-browser');
		await page.getByRole('button', { name: 'Save' }).click();
		const provider = page.getByRole('region', { name });
		await provider.getByRole('button', { name: 'Model' }).click();
		await page.getByLabel('Its name at the provider').fill('browser-model');
		await page.getByLabel('Input').fill('2');
		await page.getByLabel('Cached').fill('0.1');
		await page.getByLabel('Output').fill('ten');
		await page.getByRole('button', { name: 'Save' }).click();
		await page.getByText('A price is a number').waitFor();
		await page.getByLabel('Output').fill('10');
		await page.getByRole('button', { name: 'Save' }).click();
		await provider.getByText('$2.00 in, $0.10 cached, $10.00 out').waitFor();
		await provider.getByRole('button', { name: 'Test' }).click();
		await page.getByText(/browser-model answers \(\$0\.0021\)/).waitFor();

		await page.getByRole('tab', { name: 'Functions' }).click();
		await page.getByRole('button', { name: 'Edit Show me the next step' }).click();
		await page.getByLabel('Model', { exact: true }).selectOption({ label: `browser-model (${name})` });
		await page.getByLabel('Instructions', { exact: true }).fill('Only one sentence.');
		await page.getByRole('button', { name: 'Try' }).click();
		await page.getByTestId('trial').getByText('has cost $0.0021').waitFor();
		await shot(page, 'tutor-4-function');
		await page.getByRole('button', { name: 'Save' }).click();
		await page.getByText(`browser-model (${name})`).first().waitFor();
		const saved = (await t.admin.tutorAdmin.getTutorAdmin({})).functions.find((f) => f.id === 'next-step')!;
		expect(saved.instructions).toBe('Only one sentence.');
	});

	it('is accessible', async () => {
		for (const colorScheme of modes) {
			for (const viewport of [
				{ width: 1440, height: 900 },
				{ width: 360, height: 740 }
			]) {
				const page = await device({ ...inject('admin'), browser: t.admin }, '/tutor', { colorScheme, viewport });
				for (const tab of ['Usage', 'Functions', 'Models', 'Pictures', 'Reports']) {
					await page.getByRole('tab', { name: tab }).click();
					await shot(page, `tutor-5-${tab}-${colorScheme}-${viewport.width}`);
					expect(await faults(page), tab).toEqual([]);
					expect(await page.evaluate(() => document.documentElement.scrollWidth), tab).toBeLessThanOrEqual(viewport.width);
				}
			}
		}
	});
});
