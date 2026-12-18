import { session } from '#lib/session.svelte.js';

/** What the dialog of a report has to know about the page behind it. */
class Reporting {
	/** The dialog is there. */
	open = $state(false);
	/** It was opened once; before, its code is not loaded. */
	wanted = $state(false);
	/** What the exercise page says about the last run; empty elsewhere. */
	lastResult = $state('');

	/** There is an inbox, and this person may write to it. */
	get possible() {
		return !!session.site?.reports && (!!session.me || session.site.guests);
	}

	start() {
		this.wanted = true;
		this.open = true;
	}
}

export const reporting = new Reporting();
