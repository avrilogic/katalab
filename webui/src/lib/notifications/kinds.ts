// How the kinds of news look, and the words for how they can come. The backend has the
// rules and what each kind is called (docu/notifications.md).
import type { Component } from 'svelte';
import Bell from '@lucide/svelte/icons/bell';
import MessageSquareReply from '@lucide/svelte/icons/message-square-reply';
import ShieldAlert from '@lucide/svelte/icons/shield-alert';
import UserRoundMinus from '@lucide/svelte/icons/user-round-minus';
import UserRoundPlus from '@lucide/svelte/icons/user-round-plus';
import Wallet from '@lucide/svelte/icons/wallet';
import { MailWay, WaysPreset } from '../gen/katalab/v1/notification_pb.js';

const icons: Record<string, Component> = {
	account: ShieldAlert,
	answers: MessageSquareReply,
	budget: Wallet,
	people: UserRoundPlus,
	leaving: UserRoundMinus
};
/** One that a newer backend knows is one like any other. */
export const iconOf = (kind: string): Component => icons[kind] ?? Bell;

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
