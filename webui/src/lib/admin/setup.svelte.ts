import { toast } from 'svelte-sonner';
import { errorText, tutorAdmin } from '#lib/api.js';
import type { GetTutorAdminResponse } from '#lib/gen/katalab/v1/tutor_pb.js';

/** What is set up for the tutor. All pages of the administration share it. */
class TutorSetup {
	data = $state.raw<GetTutorAdminResponse>();
	error = $state('');
	busy = $state(false);

	/** Things that wait for an admin. */
	readonly waiting = $derived({
		pictures: this.data?.pictures.filter((p) => !p.published).length ?? 0,
		reports: this.data?.reports.length ?? 0
	});

	load = async () => {
		try {
			this.data = await tutorAdmin.getTutorAdmin({});
			this.error = '';
		} catch (err) {
			this.error = errorText(err);
		}
	};

	/** Changes something, says so, and shows what holds then. */
	async act(what: () => Promise<unknown>, done?: string) {
		this.busy = true;
		try {
			await what();
			if (done) toast.success(done);
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			await this.load();
			this.busy = false;
		}
	}
}

export const setup = new TutorSetup();
