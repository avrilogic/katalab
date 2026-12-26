# Versions

Rule: every dependency is on its newest major version. This page lists the
exceptions and choices that look odd, with the reason. Last checked on
2026-12-12 with `node scripts/deps.mjs outdated` and `audit`.

## Not the newest

| What | Here | Newest | Why | Until |
|---|---|---|---|---|
| TypeScript | 6 | 7.0 | SvelteKit 3.5.2 declares `typescript: ^6.0.0 \|\| ^7.1.0`; 7.0 is left out (`npm view @sveltejs/kit peerDependencies`) | TypeScript 7.1 |

## Before the next release

| What | Why |
|---|---|
| `replace code.jeanavril.com/jean/idp-kit/go` in `backend/go.mod` | KataLab needs what comes with idp-kit 0.6.0 (moving accounts, passwords typed here). Once it is released, require it and take the `replace` out; it names a folder of one machine, so CI cannot build before that |

## Looks odd

| What | Why |
|---|---|
| `overrides.runed` in `webui/package.json` | `bits-ui` 2.24 brings `runed` 0.35, whose optional peer is SvelteKit 2. npm would install SvelteKit 2 next to 3, with its known vulnerabilities. The override gives it ours |
| `overrides.dompurify` in `webui/package.json` | `monaco-editor` 0.58 pins 3.4.17, which has GHSA-qm7q-q8h9-jg8q. Remove it once Monaco brings 3.4.19 or newer itself |
| `connectrpc.com/connect/v2` | Version 2 (October 2026) has its own module path. `go list -m -u` never mentions it for someone on version 1; `scripts/deps.mjs outdated` asks for it |
| `uuid` without a package | Part of Go's standard library since 1.27 |
