---
name: deps-update
description: Update dependencies or fix a known vulnerability (CVE) in this repo. Use when the issue "Known vulnerabilities in dependencies" is open, when a Renovate pull request needs work or fails its checks, or when asked to bring packages, the toolchain or base images up to date.
---

# Update dependencies

Security first, then everything else. One major version per change.

## 1. See what there is

```sh
node scripts/deps.mjs audit       # known vulnerabilities, indirect packages included
node scripts/deps.mjs outdated    # direct dependencies, major versions included
```

Then look at the repo's open pull requests with the label `security` or
`major` and at the issue "Known vulnerabilities in dependencies". If a pull
request already does what is needed, work on its branch instead of starting
over.

For each vulnerability find out: does our code reach it, which version fixes
it, and is that within the major version we use.
For npm look whether the package is in the built app or only a build tool.

## 2. Change

- **Indirect package:** update the direct one that brings it. Only if that has
  no fixed release yet, pin it and note it in `docu/versions.md` with the
  reason and when it can go. npm: `overrides`.
  Rust: `cargo update -p pkg --precise version`.
- **Rust itself:** raise the version in the workflows and the `rust:` image of
  both Dockerfiles (`Dockerfile`, `docker/runner/Dockerfile`).
- **An unmaintained crate** is reported like a vulnerability. Replace it while
  it is still easy.
- **A new major version:** read its migration guide first. `connectrpc` and
  `buffa` go together (`docu/versions.md`).
- **shadcn-svelte components:** `npx shadcn-svelte add` writes the versions it
  knows into `package.json`. Compare `git diff webui/package.json` afterwards;
  it has put `tailwind-variants` back to 3 before.
- **Code generators** (buf, protoc-gen-es, the Connect plugins and what
  `scripts/gen.mjs` names): run `npm run gen` and check in what changes.
- **Pinned tools in the workflows** (docker CLI, buildx and others with a
  sha256 next to them): change version and sum together, the sum from the
  release's own checksum file.

Never `npm audit fix --force`, never `--legacy-peer-deps`, and never an older
version because the newest one did not install: find out why and write it down
in `docu/versions.md`.

## 3. Prove it

Run every check in `CLAUDE.md`, then `node scripts/deps.mjs audit` again. For
a package of the web app also look at `/themes` and one real page in the
browser.

## 4. Hand over

Say in a few lines: what was vulnerable or old, what it is now, whether our
code reached it, what had to change in the code, and what is left. Commit,
push and merge only when Jean says so: a merge to `master` is rolled out.
