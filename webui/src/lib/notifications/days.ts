// The list, day by day.
import { timestampDate } from '@bufbuild/protobuf/wkt';
import { dayOf } from '../format.js';
import type { Notification } from '../gen/katalab/v1/notification_pb.js';

/** The same thing again and again on one day, the newest first. */
export type Same = [Notification, ...Notification[]];

/** Of these it matters what exactly has changed. */
const alone = ['account'];

export function byDay(entries: Notification[], now = new Date()): { day: string; all: Same[] }[] {
	const days: { day: string; all: Same[] }[] = [];
	for (const e of entries) {
		const name = dayOf(timestampDate(e.at!), now);
		// Two servers' clocks may differ around midnight; a day is there once all the same.
		let day = days.find((d) => d.day === name);
		if (!day) days.push((day = { day: name, all: [] }));
		const like = alone.includes(e.kind) ? undefined : day.all.find(([one]) => one.kind === e.kind && one.title === e.title && one.read === e.read);
		if (like) like.push(e);
		else day.all.push([e]);
	}
	return days;
}
