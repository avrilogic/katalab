import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vitest/config';

// The backend listens on 8820; the dev server forwards the API to it.
const backend = process.env.KATALAB_BACKEND ?? 'http://localhost:8820';

export default defineConfig({
	plugins: [
		tailwindcss(),
		sveltekit({
			preprocess: vitePreprocess(),
			// A pure SPA: the backend serves build/ and falls back to index.html.
			adapter: adapter({ pages: 'build', assets: 'build', fallback: 'index.html', strict: true, precompress: true })
		})
	],
	server: {
		proxy: {
			'/katalab.v1.': { target: backend, changeOrigin: false }
		}
	},
	test: {
		projects: [
			{ extends: true, test: { name: 'unit', include: ['src/**/*.test.ts'] } },
			{
				// The contract against a running backend (tests/api/setup.ts starts it).
				extends: true,
				test: {
					name: 'api',
					include: ['tests/api/**/*.test.ts'],
					globalSetup: ['tests/api/setup.ts'],
					// They share the places of one runner.
					fileParallelism: false,
					testTimeout: 20_000
				}
			},
			{
				// The app in a real browser; KATALAB_BIN must have it built in.
				extends: true,
				test: {
					name: 'browser',
					include: ['tests/browser/**/*.test.ts'],
					globalSetup: ['tests/api/setup.ts'],
					// Some change the tutor's settings, which all share; side by side
					// one overwrote the other's ("saves the limits").
					fileParallelism: false,
					testTimeout: 60_000
				}
			}
		]
	}
});
