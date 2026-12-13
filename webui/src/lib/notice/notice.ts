// What the pages show of a notice, as plain functions. The rules live in the
// backend; this only decides which buttons make sense.
import { NoticeState } from '../gen/katalab/v1/notice_pb.js';

type Look = { label: string; class: string };

const looks: Record<NoticeState, Look> = {
	[NoticeState.UNSPECIFIED]: { label: 'Unknown', class: 'text-muted-foreground' },
	[NoticeState.DRAFT]: { label: 'Draft', class: 'text-muted-foreground' },
	[NoticeState.APPROVED]: { label: 'Approved', class: 'text-info' },
	[NoticeState.SENDING]: { label: 'Sending', class: 'text-warning' },
	[NoticeState.DELIVERED]: { label: 'Delivered', class: 'text-success' },
	[NoticeState.FAILED]: { label: 'Failed', class: 'text-destructive' }
};

/** Label and colour of a state. */
export function look(state: NoticeState): Look {
	return looks[state] ?? looks[NoticeState.UNSPECIFIED];
}

/** The states to filter by. */
export const states = [
	NoticeState.DRAFT,
	NoticeState.APPROVED,
	NoticeState.SENDING,
	NoticeState.DELIVERED,
	NoticeState.FAILED
];

/** Which actions to offer. */
export function actions(n: { state: NoticeState; stalled: boolean }) {
	const sending = n.state === NoticeState.SENDING && !n.stalled;
	return {
		edit: n.state === NoticeState.DRAFT,
		approve: n.state === NoticeState.DRAFT,
		send: n.state === NoticeState.APPROVED || n.state === NoticeState.FAILED || n.stalled,
		remove: !sending
	};
}
