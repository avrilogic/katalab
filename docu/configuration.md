# Configuration

Everything comes from the environment. A wrong value stops the start instead
of being ignored.

| Variable | Default | Meaning |
|---|---|---|
| `KATALAB_DATABASE_URL` | required | `postgres://user:password@host:5432/katalab` |
| `KATALAB_ADDR` | `:8820` | address and port to listen on |
| `KATALAB_COOKIE_SECURE` | `true` | send the session cookie over HTTPS only; `false` for plain HTTP in development |
| `KATALAB_TRUST_PROXY` | `false` | take the client's address from the last `X-Forwarded-For` entry; only behind a proxy that sets it (edgegate) |
| `KATALAB_WEBHOOK_HOSTS` | empty | host names notices may be sent to, separated by commas; empty allows none |

Certificates of an internal CA: set `SSL_CERT_FILE` to a PEM file that holds
them.

## Commands

| Command | Does |
|---|---|
| `katalab serve` | brings the database up to date and serves |
| `katalab migrate` | only brings the database up to date |
| `katalab create-admin --email E --name N` | adds an admin and prints the first password, once |
| `katalab healthcheck` | asks `/readyz`; for the container |

`/healthz` answers as long as the process runs, `/readyz` only with a working
database.

## First start of a deployment

1. Create the database and its user, set `KATALAB_DATABASE_URL`.
2. Start the image; it migrates by itself.
3. `docker exec <container> /katalab create-admin --email … --name …`, sign in
   and change the password.
