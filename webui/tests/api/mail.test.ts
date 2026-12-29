import { Code } from '@connectrpc/connect';
import { describe, expect, it } from 'vitest';
import { newestTo, newPerson, refused, signedIn } from './client.js';

describe('mail', () => {
	it('shows its settings and sends a test mail, for admins only', async () => {
		const { browser } = await newPerson();
		await refused(browser.mail.getMailSettings({}), Code.PermissionDenied);
		await refused(browser.mail.sendTestMail({ to: 'x@example.test' }), Code.PermissionDenied);

		const admin = await signedIn();
		expect(await admin.mail.getMailSettings({})).toMatchObject({ configured: true, from: 'KataLab <katalab@example.test>' });
		await refused(admin.mail.sendTestMail({ to: ' ' }), Code.InvalidArgument);
		const to = `mail-${crypto.randomUUID()}@example.test`;
		expect((await admin.mail.sendTestMail({ to })).to).toBe(to);
		const got = await newestTo(to);
		expect(got.Subject).toBe('Test mail from KataLab');
		for (const part of [got.Text, got.HTML]) expect(part).toContain('The mail server has taken this mail');
	});
});
