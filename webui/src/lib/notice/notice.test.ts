import { describe, expect, it } from 'vitest';
import { NoticeState } from '../gen/katalab/v1/notice_pb.js';
import { actions, look, states } from './notice.js';

describe('actions', () => {
	const offered = (state: NoticeState, stalled = false) =>
		Object.entries(actions({ state, stalled }))
			.filter(([, on]) => on)
			.map(([name]) => name);

	it('follow the state', () => {
		expect(offered(NoticeState.DRAFT)).toEqual(['edit', 'approve', 'remove']);
		expect(offered(NoticeState.APPROVED)).toEqual(['send', 'remove']);
		expect(offered(NoticeState.SENDING)).toEqual([]);
		expect(offered(NoticeState.DELIVERED)).toEqual(['remove']);
		expect(offered(NoticeState.FAILED)).toEqual(['send', 'remove']);
	});
	it('let a person free a stalled delivery', () => {
		expect(offered(NoticeState.SENDING, true)).toEqual(['send', 'remove']);
	});
});

it('every state has a label of its own', () => {
	expect(new Set(states.map((s) => look(s).label)).size).toBe(states.length);
	expect(look(99 as NoticeState).label).toBe('Unknown');
});
