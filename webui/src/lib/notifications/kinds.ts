// What news is about, and how it can come. The backend has the rules (docu/notifications.md),
// this has the words.
import type { Component } from 'svelte';
import Bell from '@lucide/svelte/icons/bell';
import MessageSquareReply from '@lucide/svelte/icons/message-square-reply';
import ShieldAlert from '@lucide/svelte/icons/shield-alert';
import UserRoundPlus from '@lucide/svelte/icons/user-round-plus';
import Wallet from '@lucide/svelte/icons/wallet';
import { MailWay, WaysPreset } from '../gen/katalab/v1/notification_pb.js';

interface Look {
	icon: Component;
	/** For the choice; what always comes has none. */
	name?: string;
	text?: string;
}

const looks: Record<string, Look> = {
	account: { icon: ShieldAlert },
	answers: { icon: MessageSquareReply, name: 'Answers', text: 'To problems, ideas and questions that you reported' },
	budget: { icon: Wallet, name: 'Budget of the tutor', text: 'Of what a month has, 80 % are used' },
	people: { icon: UserRoundPlus, name: 'New accounts', text: 'Somebody made one here themselves' }
};
/** One that a newer backend knows is one like any other. */
export const lookOf = (kind: string): Look => looks[kind] ?? { icon: Bell, name: kind };

export const mailWays: Record<MailWay, string> = {
	[MailWay.UNSPECIFIED]: '',
	[MailWay.AT_ONCE]: 'At once',
	[MailWay.DAILY]: 'Once a day',
	[MailWay.NEVER]: 'Never'
};

export const presets = [
	{ id: WaysPreset.QUIET, name: 'Only what is urgent', text: 'The rest waits here, or comes in one mail a day' },
	{ id: WaysPreset.ALL, name: 'Everything by mail', text: 'At once, whenever something happens' },
	{ id: WaysPreset.OWN, name: 'My own choice', text: 'As it is set below' }
];

/** What nobody can switch off, in words. */
export const always = [
	'Your password is changed, or your account gets one',
	'Google or another service opens your account from now on, or does not any more'
];
