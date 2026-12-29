import { create } from '@bufbuild/protobuf';
import { timestampFromDate } from '@bufbuild/protobuf/wkt';
import { expect, it } from 'vitest';
import { NotificationSchema } from '../gen/katalab/v1/notification_pb.js';
import { byDay } from './days.js';

const now = new Date(2026, 5, 12, 15);
const news = (title: string, hours: number, kind = 'people', read = false) =>
	create(NotificationSchema, { title, kind, read, at: timestampFromDate(new Date(now.getTime() - hours * 3_600_000)) });

it('puts together what came again and again on one day', () => {
	const all = [
		news('Somebody made an account', 1),
		news('Google was disconnected', 2, 'account'),
		news('Somebody made an account', 3),
		news('Google was disconnected', 4, 'account'),
		news('Somebody made an account', 5, 'people', true),
		news('Somebody made an account', 20)
	];
	const days = byDay(all, now).map((d) => [d.day, d.all.map((same) => [same[0].title, same.length])]);
	expect(days).toEqual([
		[
			'Today',
			[
				['Somebody made an account', 2],
				// Each is another one, and one may be a stranger's work.
				['Google was disconnected', 1],
				['Google was disconnected', 1],
				['Somebody made an account', 1]
			]
		],
		['Yesterday', [['Somebody made an account', 1]]]
	]);
});

it('has every day once, even if two came in the wrong order at midnight', () => {
	expect(byDay([news('a', 1), news('b', 20), news('c', 2)], now).map((d) => d.day)).toEqual(['Today', 'Yesterday']);
});
