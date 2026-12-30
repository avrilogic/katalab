// What people are told, and on which ways (docu/notifications.md).
import { Code } from '@connectrpc/connect';
import { describe, expect, inject, it } from 'vitest';
import { MailWay, WaysPreset } from '../../src/lib/gen/katalab/v1/notification_pb.js';
import { Browser, comesTo, mailTo, newAddress, newestTo, newPerson, refused, signedIn, tokenIn } from './client.js';

const strong = 'a long enough password';

describe('notifications', () => {
	it('tell of a changed password at the bell and by mail, whatever somebody chose', async () => {
		const { browser, email, password } = await newPerson();
		const { notifications } = browser;
		await notifications.chooseWay({ kind: 'answers', listed: false, mail: MailWay.NEVER });
		expect(await notifications.lookAtBell({})).toMatchObject({ count: 0n });
		await browser.accounts.changePassword({ currentPassword: password, newPassword: strong });

		const { entries, count } = await notifications.listNotifications({});
		expect(entries).toMatchObject([{ kind: 'account', title: 'Your password was changed', target: '/account', read: false }]);
		expect(count).toBe(1n);
		await comesTo(email).toMatchObject({ Subject: 'Your password was changed' });
		const mail = await newestTo(email);
		for (const part of [mail.Text, mail.HTML]) {
			expect(part).toContain('Your account has a new password');
			expect(part).toContain(`${inject('url')}/account`);
			expect(part).toContain('Was it not you?');
		}

		// Nobody else can read or mark it.
		const other = (await newPerson()).browser.notifications;
		expect((await other.listNotifications({})).entries).toEqual([]);
		await other.markRead({ ids: [entries[0]!.id], until: entries[0]!.id });
		expect(await notifications.lookAtBell({})).toMatchObject({ count: 1n });
		expect(await notifications.markRead({ ids: [entries[0]!.id] })).toMatchObject({ count: 0n });
		expect((await notifications.listNotifications({ onlyNew: true })).entries).toEqual([]);
		expect((await notifications.listNotifications({})).entries).toMatchObject([{ read: true }]);
		// A guest has no bell.
		await refused(new Browser().notifications.lookAtBell({}), Code.Unauthenticated);
	});

	it('come on the ways that somebody chose', async () => {
		const { notifications } = (await newPerson()).browser;
		const quiet = await notifications.getWays({});
		expect(quiet).toMatchObject({ preset: WaysPreset.QUIET, withoutMail: false });
		// What guards the account is not on the list, for there is nothing to choose.
		expect(quiet.always).toHaveLength(2);
		expect(quiet.ways.every((w) => w.name && w.text)).toBe(true);
		expect(quiet.ways.map((w) => [w.kind, w.admins, w.mail])).toEqual([
			['answers', false, MailWay.AT_ONCE],
			['budget', true, MailWay.AT_ONCE],
			['people', true, MailWay.NEVER],
			['leaving', true, MailWay.AT_ONCE]
		]);
		await refused(notifications.chooseWay({ kind: 'account', listed: false, mail: MailWay.NEVER }), Code.FailedPrecondition);
		await refused(notifications.chooseWay({ kind: 'budget', listed: false, mail: MailWay.NEVER }), Code.FailedPrecondition);

		expect((await notifications.choosePreset({ preset: WaysPreset.ALL })).ways.map((w) => w.mail)).toEqual(Array(4).fill(MailWay.AT_ONCE));
		const own = await notifications.chooseWay({ kind: 'answers', listed: false, mail: MailWay.DAILY });
		expect(own).toMatchObject({ preset: WaysPreset.OWN });
		expect((await notifications.getWays({})).ways).toEqual(own.ways);
	});

	it('tell the admins of somebody who made an account', async () => {
		const [admin, b, email] = [(await signedIn()).notifications, new Browser(), newAddress()];
		const [before] = (await admin.listNotifications({})).entries;
		await b.accounts.register({ name: 'Ada <b>', email, password: strong });
		await b.accounts.confirmRegistration({ token: tokenIn(await mailTo(email)) });
		const [now] = (await admin.listNotifications({})).entries;
		expect(now).toMatchObject({ kind: 'people', target: '/admin/accounts' });
		expect(now!.id).not.toBe(before?.id);
		// Whoever deletes their account is gone from here, too.
		expect(now!.text + now!.title).not.toMatch(/Ada|@/);
		expect((await b.notifications.listNotifications({})).entries).toEqual([]);
	});
});
