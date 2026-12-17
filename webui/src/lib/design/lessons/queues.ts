/** The model of the lesson "Queues": producers, a queue and workers, one simulated second at a time. */

export const seconds = 60;
export const perWorker = 30; // messages a second one worker handles
export const burstFrom = 5; // the burst lasts from this second
export const burstSeconds = 5; // for this many seconds
export const burstFactor = 3; // at this many times the rate

export const rates = [
	{ id: '80', name: '80/s', rate: 80 },
	{ id: '100', name: '100/s', rate: 100 },
	{ id: '120', name: '120/s', rate: 120 }
] as const;
export const patterns = [
	{ id: 'steady', name: 'Steady' },
	{ id: 'burst', name: 'With a burst' }
] as const;
export const workerCounts = [
	{ id: '2', name: '2', count: 2 },
	{ id: '3', name: '3', count: 3 },
	{ id: '4', name: '4', count: 4 },
	{ id: '5', name: '5', count: 5 }
] as const;
export const limits = [
	{ id: 'none', name: 'No limit', limit: Infinity },
	{ id: '1000', name: '1,000', limit: 1000 },
	{ id: '300', name: '300', limit: 300 }
] as const;

/** Messages that arrive in second t. */
export function arriving(t: number, rate: number, burst: boolean): number {
	return burst && t >= burstFrom && t < burstFrom + burstSeconds ? rate * burstFactor : rate;
}

export interface Second {
	t: number;
	arrived: number;
	dropped: number;
	done: number;
	/** Messages waiting at the end of the second. */
	queue: number;
}

export interface Run {
	steps: Second[];
	capacity: number;
	arrived: number;
	dropped: number;
	done: number;
	longest: number;
	/** The second at whose end the queue was longest. */
	longestAt: number;
	/** How long the last message in the longest queue waits, in seconds. */
	longestWait: number;
	/** Average wait in seconds (Little's law: messages waiting ÷ messages done a second). */
	averageWait: number;
	/** The queue still grows at the end: the workers fall behind for good. */
	growing: boolean;
	final: number;
}

/**
 * Each second, the messages that arrive join the queue as far as its limit
 * allows; the rest are dropped. Then the workers take as many as they can.
 */
export function run(rate: number, burst: boolean, workers: number, limit: number): Run {
	const capacity = workers * perWorker;
	const steps: Second[] = [];
	let queue = 0;
	for (let t = 0; t < seconds; t++) {
		const arrived = arriving(t, rate, burst);
		const joined = Math.min(arrived, Math.max(0, limit - queue));
		queue += joined;
		const done = Math.min(queue, capacity);
		queue -= done;
		steps.push({ t, arrived, dropped: arrived - joined, done, queue });
	}
	const sum = (f: (s: Second) => number) => steps.reduce((a, s) => a + f(s), 0);
	const longest = Math.max(...steps.map((s) => s.queue));
	const done = sum((s) => s.done);
	return {
		steps,
		capacity,
		arrived: sum((s) => s.arrived),
		dropped: sum((s) => s.dropped),
		done,
		longest,
		longestAt: steps.findIndex((s) => s.queue === longest),
		longestWait: longest / capacity,
		averageWait: done ? sum((s) => s.queue) / done : 0,
		growing: rate > capacity,
		final: steps.at(-1)!.queue
	};
}
