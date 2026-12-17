import type { Component } from 'svelte';

/**
 * The model of each lesson of the system design course, by its id in the
 * course. A lesson's texts and checks are in backend/design/lessons; its model
 * is a component here, with a pure model and its tests beside it.
 */
export const models: Record<string, () => Promise<{ default: Component }>> = {
	'scale-out': () => import('./ScaleOut.svelte'),
	estimates: () => import('./Estimates.svelte'),
	latency: () => import('./Latency.svelte'),
	approach: () => import('./Approach.svelte'),
	'load-balancing': () => import('./LoadBalancing.svelte'),
	caching: () => import('./Caching.svelte'),
	cdn: () => import('./Cdn.svelte'),
	replication: () => import('./Replication.svelte'),
	'consistent-hashing': () => import('./ConsistentHashing.svelte'),
	queues: () => import('./Queues.svelte'),
	'rate-limiting': () => import('./RateLimiting.svelte')
};
