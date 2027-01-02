# Versions

Rule: every dependency is on its newest major version. This page lists the
exceptions and choices that look odd, with the reason. The web app was last
checked on 2026-12-12 with `node scripts/deps.mjs outdated` and `audit`; the
crates are of 2027-01-01, when the backend moved to Rust.

## Not the newest

| What | Here | Newest | Why | Until |
|---|---|---|---|---|
| TypeScript | 6 | 7.0 | SvelteKit 3.5.2 declares `typescript: ^6.0.0 \|\| ^7.1.0`; 7.0 is left out (`npm view @sveltejs/kit peerDependencies`) | TypeScript 7.1 |

## Looks odd

| What | Why |
|---|---|
| `overrides.runed` in `webui/package.json` | `bits-ui` 2.24 brings `runed` 0.35, whose optional peer is SvelteKit 2. npm would install SvelteKit 2 next to 3, with its known vulnerabilities. The override gives it ours |
| `overrides.dompurify` in `webui/package.json` | `monaco-editor` 0.58 pins 3.4.17, which has GHSA-qm7q-q8h9-jg8q. Remove it once Monaco brings 3.4.19 or newer itself |
| `idp-kit` and `blockify-mail` from `code.jeanavril.com` | Our own packages: signing in with idp ([architecture](architecture.md#connected-by-one-line)), and [how a mail looks](mail.md#how-a-mail-looks). `backend/.cargo/config.toml` names their registry, `Cargo.lock` holds their checksums. Below 1.0 a second digit may change what they need from the project; their changelogs say what |
| `connectrpc` 0.10 and `buffa` 0.9 | They have to fit each other, so they are raised together |
| `time`, not `chrono` | `chrono` is unmaintained (RUSTSEC-2026-0543) |
| TLS on `aws-lc-rs`, not `ring` | rustls deprecated its `ring` provider in 0.23.48, because it has no post-quantum key exchange. Building `aws-lc` needs a C compiler, but no cmake or nasm any more |
| No SDK for the models of the [tutor](tutor.md) | Each of them is one call that answers with a stream of events, over the HTTP client that is there anyway |
| `katalab.binpb` is checked in | The Rust build then needs neither buf nor protoc, in the image as little as on a PC |
