import { ConnectionState, ConnectionTrouble, LineFrom, type Connection } from '../gen/katalab/v1/account_pb.js';

/** What to do about a connection that does not work. */
const words: Record<ConnectionTrouble, string> = {
	[ConnectionTrouble.UNSPECIFIED]: 'The connection does not work.',
	[ConnectionTrouble.REFUSED]: 'idp does not take this line: it was used before, is too old or was withdrawn, or nobody may ask there. Make a new one at idp.',
	[ConnectionTrouble.DECLINED]: 'KataLab asked to be connected, and an administrator of idp said no.',
	[ConnectionTrouble.OTHER_HOST]: 'The line was made for another address than this one. Make a new one at idp, for the address of this page.',
	[ConnectionTrouble.NOT_IDP]: 'Somebody else answers in place of idp. Compare the line with the one that idp shows, then look at the network.',
	[ConnectionTrouble.NOT_TAKEN]: 'idp does not take what KataLab says about itself. That is a matter for its developers.',
	[ConnectionTrouble.ELSEWHERE]:
		'idp knows KataLab at another address. If this is a copy, give it a line of its own; if it has moved, change the address at idp.',
	[ConnectionTrouble.UNKNOWN]: 'KataLab was removed at idp. Make a new line there.'
};

/** Where the connection stands, in a sentence for an admin. */
export function connectionText(c: Pick<Connection, 'state' | 'name' | 'trouble'>, from: LineFrom): string {
	if (from === LineFrom.SETTINGS)
		return 'Set up by hand, with KATALAB_IDP_ISSUER and the settings beside it. People can connect their account; idp keeps none. A line from idp in KATALAB_IDP takes their place, and nobody loses their connection.';
	if (from === LineFrom.NOWHERE)
		return 'Not possible yet. idp needs an https address to send people back to (KATALAB_PUBLIC_URL), and KataLab a key to seal the connection with (KATALAB_SECRET_KEY).';
	switch (c.state) {
		case ConnectionState.CONNECTED:
			return `Connected as “${c.name}”. People can sign in with their account at idp, and let it keep the one they have here.`;
		case ConnectionState.ASKING:
			return 'KataLab has asked idp to be connected. An administrator there has to say yes.';
		case ConnectionState.TRYING:
			return 'idp does not answer yet. KataLab goes on trying by itself.';
		case ConnectionState.BROKEN:
			return words[c.trouble] ?? words[ConnectionTrouble.UNSPECIFIED];
		default:
			return 'Not connected. With a line from idp, people sign in here with the account they have for everything.';
	}
}
