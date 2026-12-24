// The operator's own identity provider in a real browser: the links leave the
// app, and what went wrong is said in words.
import { expect, inject, it } from 'vitest';
import { codeIn, mailTo, newPerson } from '../api/client.js';
import { device, faults, heading, shot, visitor } from './app.js';

/** Who comes to the provider next. */
const comes = (claims: object) => fetch(inject('idp') + '/next', { method: 'POST', body: JSON.stringify(claims) });

it('connects an account, signs in with it and disconnects it', async () => {
	const [who, sub] = [await newPerson(), crypto.randomUUID()];
	const page = await device(who, '/account');
	await comes({ sub });
	await page.getByRole('link', { name: 'Connect', exact: true }).click();
	await expect.poll(() => heading(page).textContent()).toBe('Look into your mailbox');
	await page.getByText(who.email).waitFor();
	expect(await faults(page)).toEqual([]);
	await shot(page, '14-idp-code');
	await page.getByLabel('Code').fill('AAAAA-AAAAA');
	await page.getByRole('button', { name: 'Connect' }).click();
	await expect.poll(() => page.getByRole('alert').textContent()).toBe('this code is wrong or too old');
	await page.getByLabel('Code').fill(codeIn(await mailTo(who.email)));
	await page.getByRole('button', { name: 'Connect' }).click();
	await page.getByRole('button', { name: 'Disconnect' }).waitFor();
	await shot(page, '14-idp-account');

	const other = await visitor('/login?next=%2Frustlings');
	await comes({ sub });
	await other.getByRole('link', { name: 'Continue with Test ID' }).waitFor();
	expect(await faults(other)).toEqual([]);
	await shot(other, '14-idp-login');
	await other.getByRole('link', { name: 'Continue with Test ID' }).click();
	await other.waitForURL('**/rustlings');
	await other.getByRole('button', { name: 'Account' }).waitFor();

	await page.getByRole('button', { name: 'Disconnect' }).click();
	await page.getByRole('link', { name: 'Connect', exact: true }).waitFor();
	await comes({ sub });
	const last = await visitor('/login');
	await last.getByRole('link', { name: 'Continue with Test ID' }).click();
	await expect.poll(() => last.getByRole('alert').textContent()).toContain('then connect it under Account');
	await shot(last, '14-idp-unknown');
});

it('says under Account when the provider did not sign in', async () => {
	const page = await device(await newPerson(), '/account');
	await comes({ error: 'access_denied' });
	await page.getByRole('link', { name: 'Connect', exact: true }).click();
	await expect.poll(() => page.getByRole('alert').textContent()).toContain('Test ID did not sign you in');
});

it('is no way to register, and its page for the code is for members', async () => {
	const page = await visitor('/register');
	await page.getByRole('link', { name: 'Continue with Google' }).waitFor();
	expect(await page.getByRole('link', { name: 'Continue with Test ID' }).count()).toBe(0);
	await page.goto('/idp');
	await page.waitForURL('**/login?next=%2Fidp');
});
