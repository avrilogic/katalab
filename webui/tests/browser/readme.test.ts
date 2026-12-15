// The screenshots of the README. They are taken only when asked for:
//
//   KATALAB_README_SHOTS=../docu/assets/screenshots npm run test:browser -- readme
//
// with the variables of the other browser tests. The tutor's answer is one of
// `told` in tests/api/model.ts.
import { mkdirSync } from 'node:fs';
import type { Page } from 'playwright-core';
import { afterAll, beforeAll, describe, expect, inject, it } from 'vitest';
import { agree, newPerson, withTutor } from '../api/client.js';
import { told } from '../api/model.js';
import { device, ready, result, type, visitor } from './app.js';

const dir = process.env.KATALAB_README_SHOTS;
const broken = 'fn bigger(a: i32, b: i32) -> i32 {\n    a > b\n}\n\nfn main() {\n    println!("{}", bigger(3, 7));\n}\n';
const question = Object.keys(told)[0]!;

async function take(page: Page, name: string) {
	// No blinking cursor and no hover in the picture.
	await page.mouse.move(0, 899);
	await page.addStyleTag({ content: '*{caret-color:transparent!important} .cursor{visibility:hidden!important}' });
	await page.waitForTimeout(400);
	mkdirSync(dir!, { recursive: true });
	await page.screenshot({ path: `${dir}/${name}.png` });
}

async function compiled(page: Page) {
	await ready(page, 'if1');
	await type(page, broken);
	await page.keyboard.press('Control+Enter');
	await result(page).getByText('Does not compile').waitFor({ timeout: 30_000 });
}

describe.runIf(dir && inject('hasRunner'))('the README', () => {
	let t: Awaited<ReturnType<typeof withTutor>>;
	beforeAll(async () => {
		t = await withTutor();
	});
	afterAll(() => t.admin.tutorAdmin.saveTutorSettings({ settings: { ...t.settings, enabled: false } }));

	it('shows the courses', async () => {
		const page = await visitor('/', { colorScheme: 'light' });
		await page.getByRole('link', { name: /Rustlings/ }).first().waitFor();
		await take(page, 'courses');
	});

	for (const colorScheme of ['light', 'dark'] as const) {
		it(`shows an exercise by ${colorScheme}`, async () => {
			const page = await visitor('/rustlings/if1', { colorScheme });
			await compiled(page);
			await take(page, `exercise-${colorScheme}`);
		});
	}

	it('shows the tutor', async () => {
		const who = await newPerson();
		await agree(who.browser, 'rustlings/if1');
		const page = await device(who, '/rustlings/if1', { colorScheme: 'light' });
		await compiled(page);
		await page.keyboard.press('Alt+T');
		await page.getByLabel('Your question').fill(question);
		await page.keyboard.press('Enter');
		const tutor = page.getByTestId('tutor');
		await tutor.getByText('The name of the exercise is a hint.').waitFor();
		await expect.poll(() => page.locator('.kata-line-tutor').count()).toBe(1);
		await take(page, 'tutor');
	});

	it('shows an explainer', async () => {
		const page = await visitor('/explained/ownership', { colorScheme: 'dark' });
		await page.getByRole('heading', { level: 1 }).waitFor();
		// The list on the heap, with main holding it.
		for (let i = 0; i < 4; i++) await page.getByRole('button', { name: 'Next' }).click();
		await take(page, 'explainer-ownership');
	});
});
