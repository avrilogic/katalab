# Configuration

Everything comes from the environment. A wrong value stops the start instead
of being ignored.

| Variable | Default | Meaning |
|---|---|---|
| `KATALAB_DATABASE_URL` | required | `postgres://user:password@host:5432/katalab` |
| `KATALAB_ADDR` | `:8820` | address and port to listen on |
| `KATALAB_COOKIE_SECURE` | `true` | send the session cookie over HTTPS only; `false` for plain HTTP in development |
| `KATALAB_TRUST_PROXY` | `false` | take the client's address from the last `X-Forwarded-For` entry; only behind a proxy that sets it (edgegate) |
| `RUST_LOG` | `info` | how much the log says, e.g. `debug`; the runner reads it too |
| `KATALAB_PUBLIC_URL` | empty | address people use, e.g. `https://katalab.example.org`; needed for mails, Google and the identity provider |
| `KATALAB_GUESTS` | `false` | people may practise without an account. Then **anybody** can run code on the runner, so it should stand on a machine of its own ([runner.md](runner.md)) |
| `KATALAB_REGISTRATION` | `false` | people may make accounts by themselves, by mail, with Google or with idp |
| `KATALAB_SMTP_HOST` | empty | mail server with port, e.g. `mx.example.org:587`; it must offer STARTTLS ([mail.md](mail.md)) |
| `KATALAB_SMTP_USER`, `KATALAB_SMTP_PASSWORD` | empty | sign-in at the mail server |
| `KATALAB_SMTP_PLAIN` | `false` | allow a mail server without encryption; for tests |
| `KATALAB_MAIL_FROM` | required with a mail server | sender, e.g. `KataLab <no-reply@example.org>` |
| `KATALAB_GOOGLE_CLIENT_ID`, `KATALAB_GOOGLE_CLIENT_SECRET` | empty | OAuth client of type "web application"; redirect address: `<public url>/auth/google/callback` |
| `KATALAB_GOOGLE_ISSUER` | Google | another OpenID provider; for tests |
| `KATALAB_IDP` | empty | the line that idp made for KataLab. It is needed once and may stay; a new one connects anew. Needs `KATALAB_PUBLIC_URL` (https) and `KATALAB_SECRET_KEY`. Empty: an admin can paste one ([below](#idp-by-one-line)) |
| `KATALAB_IDP_ISSUER` | empty | the operator's own OpenID Connect provider, letter by letter as it names itself, e.g. `https://id.example.org`; `http` only on this machine. Empty means that there is no button ([below](#another-identity-provider)) |
| `KATALAB_IDP_CLIENT_ID`, `KATALAB_IDP_CLIENT_SECRET` | required with an issuer | KataLab's client there; redirect address: `<public url>/auth/idp/callback` |
| `KATALAB_IDP_LABEL` | its host | what people call it, up to 40 characters: "Continue with …" |
| `KATALAB_LEGAL_DIR` | empty | folder with `imprint.md` and `privacy.md`; the drafts are in `legal/` |
| `KATALAB_SECRET_KEY` | empty | at least 32 random characters that seal the keys of the tutor's providers and the connection with idp in the database; empty means that there is no tutor ([tutor.md](tutor.md)) and no line. With another key the tutor's keys have to be entered again, and KataLab does not start while there is a connection that the key does not open: `DELETE FROM idp_state`, then a new line |
| `KATALAB_TUTOR_URLS` | Anthropic and OpenAI | addresses the providers of the tutor may have, separated by commas, e.g. `https://api.anthropic.com,http://ollama:11434/v1` |
| `KATALAB_POSTGATE_URL`, `KATALAB_POSTGATE_KEY` | empty | address of postgate and the key of the tool there; both empty means that nobody can report problems ([reports.md](reports.md)) |
| `KATALAB_RUNNERS` | empty | addresses of the runners, separated by commas, e.g. `http://runner:8821`; empty means that no code runs |
| `KATALAB_RUNNER_TOKEN` | required with runners | secret shared with the runners, at least 32 characters |

### idp by one line

Under *Administration → Identity service*, or in `KATALAB_IDP`. What it brings:
[who keeps an account](architecture.md#who-keeps-an-account); how to switch it on:
[deployment.md](deployment.md#idp).

The service has to reach idp all the time. If it cannot for more than 15 minutes, people
who are known there cannot manage anything, after a day their sessions rest.

### Another identity provider

Any OpenID Connect provider works, but only as one more way to sign in.

1. Create a client there: authorisation code flow with a secret and PKCE, scope
   `openid`, the redirect address `<public url>/auth/idp/callback`.
2. Set the three variables and start KataLab again.
3. Everybody who wants to use it signs in as before and connects it under
   *Account*. This needs a mail server: the proof is a code by mail.

After a change of the issuer the old connections open nothing any more. Who had
one disconnects it under *Account* and connects again.

Certificates of an internal CA: set `SSL_CERT_FILE` to a PEM file that holds
them.

## The runner (`katalab-runner`)

What the runner is: [runner.md](runner.md).

| Variable | Default | Meaning |
|---|---|---|
| `KATALAB_RUNNER_TOKEN` | required | the same secret as in the backend |
| `KATALAB_RUNNER_ADDR` | `:8821` | address and port to listen on |
| `KATALAB_RUNNER_CAPACITY` | `8` | runs at the same time; the sandbox host needs capacity × memory + 1 GB |
| `KATALAB_RUNNER_MEMORY_MB` | `512` | memory of one sandbox, no swap |
| `KATALAB_RUNNER_CPUS` | `1` | processors of one sandbox |
| `KATALAB_RUNNER_PROCESSES` | `128` | processes of one sandbox |
| `KATALAB_RUNNER_DISK_MB` | `64` | size of `/tmp`, the only place to write; counts as memory too |
| `KATALAB_RUNNER_BUILD_SECONDS` | `20` | for compiling, tests and lints together |
| `KATALAB_RUNNER_RUN_SECONDS` | `10` | for running the program |
| `KATALAB_RUNNER_OUTPUT_KB` | `64` | output of all steps together |
| `KATALAB_RUNNER_NAME` | `runner` | must differ if two runners share a sandbox host |
| `KATALAB_RUNNER_DOCKER_HOST` | `unix:///run/sandbox/docker.sock` | the sandbox host's daemon |

A source text may have 64 KiB. Members have 30 runs a minute and 100 places in
the line; guests 10 runs, 60 per network address, and 50 places. These are
constants in `backend/crates/core/src/run`, the limits for mails and new guests
in `backend/crates/core/src/account`.

## Commands

| Command | Does |
|---|---|
| `katalab serve` | brings the database up to date and serves |
| `katalab migrate` | only brings the database up to date |
| `katalab create-admin --email E --name N` | adds an admin and prints the first password, once |
| `… --for 24h` | the same for a while: the account ends by itself (`30m`, `24h`, `7d`; 30 days at most) |
| `katalab take-accounts-back` | every account that idp keeps gets a password of its own, is kept here again and is signed out. It prints each address with its new password, once, and asks nobody |
| `katalab healthcheck` | asks `/readyz`; for the container |

`/healthz` answers as long as the process runs, `/readyz` only with a working
database.

## First start of a deployment

1. Create the database and its user, set `KATALAB_DATABASE_URL`.
2. Start the image; it migrates by itself.
3. `docker exec <container> /katalab create-admin --email … --name …`, sign in
   and change the password.
