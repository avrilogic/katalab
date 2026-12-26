import { describe, expect, it } from 'vitest';
import { ConnectionState, ConnectionTrouble, LineFrom } from '../gen/katalab/v1/account_pb.js';
import { connectionText } from './connection.js';

const numbers = (e: object) => Object.values(e).filter((v): v is number => typeof v === 'number');

describe('connectionText', () => {
	it('says something else for every trouble', () => {
		const texts = numbers(ConnectionTrouble).map((trouble) => connectionText({ state: ConnectionState.BROKEN, name: '', trouble }, LineFrom.PAGE));
		expect(new Set(texts).size).toBe(texts.length);
	});

	it('says first who set it up', () => {
		const c = { state: ConnectionState.OFF, name: '', trouble: ConnectionTrouble.UNSPECIFIED };
		expect(connectionText(c, LineFrom.SETTINGS)).toContain('KATALAB_IDP_ISSUER');
		expect(connectionText(c, LineFrom.NOWHERE)).toContain('KATALAB_SECRET_KEY');
		expect(connectionText(c, LineFrom.PAGE)).toContain('Not connected');
		expect(connectionText({ ...c, state: ConnectionState.CONNECTED, name: 'katalab' }, LineFrom.ENVIRONMENT)).toContain('“katalab”');
	});
});
