# Deployment

KataLab runs on Jean's machine `public`, managed by edgegate, since
2026-12-13. Code of learners runs on a virtual machine of its own,
`katalab-runner`.

| Address | Who gets there |
|---|---|
| <https://katalab.jeanavril.com> | everybody, since 2026-12-13 |
| <https://katalab.public.mgmt> | LAN and VPN |

```mermaid
flowchart LR
    push[git push master] --> img[Gitea Actions<br/>image.yml] -- webhook, hook 14 --> eg[edgegate]
    subgraph pve1
        subgraph public[public, VM 107]
            eg --> app[katalab-v&lt;n&gt;<br/>port 8820]
            app --> db[(katalab-db-postgres-1)]
        end
        subgraph vm[katalab-runner, VM 103]
            R[runner :8821] --> S[sandbox-host<br/>gVisor]
        end
        app -- "vmbr77, 10.77.0.0/30" --> R
    end
    app -- no-reply@jeanavril.com --> mail[mx.jeanavril.com:587]
```

## edgegate

| Object | Name | Id |
|---|---|---|
| Service, configuration | `katalab` | `svc_4pwz2g3ussmeiisf`, `cfg_wes6pbapt3i4lgo7` |
| Deployment, container | `katalab` | `dep_p76wuemo5iha4lcx` |
| Deployment, compose stack | `katalab-db` | `dep_yz7sg2zgl2h2z723` |
| Host, public and LAN | `katalab.jeanavril.com` | `host_uv6ymcdpxp2e3brf` |
| Backup job | `katalab` | `bkj_yj7i677vrzjspu2m` |

Plain settings are in the deployment (`container.env`). Secrets come from the
configuration as `/etc/edgegate-config/katalab.env`: database, runner token,
mailbox, Google client, the [line for idp](#idp) (`KATALAB_IDP`, no secret),
the key that seals those of the tutor's providers, and
postgate's address and key ([reports.md](reports.md)).
Copies for Claude sessions are in `claude-secrets`
(`katalab-*`). After changing one: `SetConfigValues`, `ReleaseConfig`, then
`Deploy` with the running image.

Every push to `master` that changes the app rolls out by itself. The first
admin:

```sh
ssh -t jean@public.mgmt 'docker exec (docker ps -q -f name=^katalab-v) /katalab create-admin --email <address> --name Jean'
```

## idp

**Connected since 2026-12-27, 11:05** (spec 015), with `sha-cb90815`, by *Connect anew* for
the program `katalab`; the first sign-in through it was 40 seconds later. The line is the
field `katalab.idp` of the configuration. The three fields of spec 014 beside it
(`katalab.idp_issuer`, `katalab.idp_client_id`, `katalab.idp_client_secret`) are empty and
have to stay so: with both, KataLab does not start. At idp, typing the password here and
moving accounts are still off.

How it went, and how to do it again:

```mermaid
flowchart LR
    A["1. edgegate: take the three<br/>KATALAB_IDP_* settings out,<br/>put the line for all programs<br/>into KATALAB_IDP"] --> B["2. deploy: KataLab asks, code and<br/>link are in its log and under<br/>Administration → Identity service"]
    B --> C["3. idp: compare the code,<br/>Connect anew for katalab"]
    C --> D["4. idp: who may use it, may they<br/>type their password here,<br/>may accounts move"]
    D --> E["5. sign in with idp,<br/>move the own account"]
    E --> F["6. look at the log"]
```

- `KATALAB_IDP_LABEL` can stay. `KATALAB_SECRET_KEY` is there already, for the tutor.
- Whoever had connected their account comes in as before: same idp, same person. Nobody is
  signed out.
- The line for all programs is no secret (context repo, `playbooks/idp-anbinden.md`). A line
  made for KataLab alone is one until it was used. Instead of step 1 either can be pasted on
  the page; then the three settings go first.
- *Connect anew* keeps the program `katalab` at idp with its people and ends its old secret at
  once, so the version before cannot sign anybody in with idp any more.
- **KataLab in the container has to reach idp all the time**, by the address in the line.
- **Back:** [`take-accounts-back`](#without-idp), take the line out, set the three settings
  again, with a new secret from idp. Taking out the line alone ends nothing.

### Without idp

| | |
|---|---|
| for a day | `create-admin --email … --name … --for 24h`: a way into the administration while idp is away. The account is kept here, has nothing to do with idp and ends by itself. Take an address that no account here has |
| for good | `take-accounts-back`: every account that idp keeps gets a password of its own, printed once with its address, and is signed out. Of two accounts with the same address the older one gets it; the other is named and left alone. It also forgets the connection, so accounts that were only connected do not wait for idp. Then take the line out and start again |

```sh
ssh -t jean@public.mgmt 'docker exec (docker ps -q -f name=^katalab-v) /katalab create-admin --email <address> --name Rescue --for 24h'
```

Without a line nobody waits for idp: whoever has a password here signs in as ever. After
`take-accounts-back` people can also ask for a new password by mail, so nobody has to
hand out the printed ones.

## The runner's machine

VM 103 on pve1: Ubuntu 26.04, 4 processors, 6 GB, 40 GB. Its only network is
`vmbr77`, a bridge without a port, on which there is only `public`. A firewall
on `public` (`katalab-firewall.service`) drops everything the machine begins
itself. So whoever breaks out of gVisor and becomes root there reaches neither
the LAN nor the internet nor `public`. Checked on 2026-12-13 with a route set by
hand: 11 addresses and ports, all closed.

| Task | How |
|---|---|
| Shell | `ssh -J jean@public.mgmt jean@10.77.0.2` |
| New images | pushed to the registry by `image-runner.yml`; then `bash deploy/runner/update.sh sha-<commit>` on Jean's PC |
| Updates of Ubuntu and Docker, monthly | `bash deploy/runner/maintain.sh` on Jean's PC: the runner stops, the machine gets the LAN for a few minutes |
| Is it all right? | hostile programs against it, see below |

```sh
ssh -N -L 18821:10.77.0.2:8821 jean@public.mgmt &
cd backend
export KATALAB_TEST_RUNNER_URL=http://localhost:18821 KATALAB_TEST_REQUIRE_RUNNER=1
export KATALAB_TEST_RUNNER_TOKEN=$(cat /c/Users/Jean/.config/claude-secrets/katalab-runner-token)
cargo test -p katalab-runner --test hostile --test protocol     # quick
cargo test -p katalab-runner --test exercises --test problems   # every one of them, takes long
```

Run them after every new image. They take places, so learners wait meanwhile.

**From scratch:** create the VM with two cards (`vmbr0`, `vmbr77`), run
`deploy/runner/setup.sh` in it, take the first card away, run
`deploy/runner/isolate.sh`, write `/opt/katalab-runner/runner.env` with
`KATALAB_RUNNER_TOKEN`, then `update.sh`. On `public`:
`deploy/public/setup.sh <MAC of its card on vmbr77>`. The MACs are in the scripts.

## Visitors from outside

They come over `horus`. Checked on 2026-12-13: the app sees the visitor's own
address as the last entry of `X-Forwarded-For`, also if the visitor sends such
a header, so the limits per address hold.

To close it again: `exposure` of the host to `EXPOSURE_LOCAL`. To let nobody run
code without an account: `KATALAB_GUESTS=false` in the deployment.

## Backup

Every night at 03:25 edgegate dumps the database (`pg_dumpall`), encrypts it
and keeps the last seven on pve1. The privacy notice names these days; change
both together. Restoring: edgegate → Backups → `katalab`; it needs the private
key, which only Jean has. On 2026-12-13 such a dump was restored into an empty
PostgreSQL 19 with the same number of rows; the way over edgegate itself has
not been tried.

## Open

- `public` has not been restarted since it got its second card; the settings
  for the start are there (`/etc/netplan/60-katalab.yaml`,
  `katalab-firewall.service`), but not proven.
- `maintain.sh` has not run yet.

## Measured on the machine, 2026-12-13

| | alone | eight at once |
|---|---|---|
| Rust with tests | 0.6 s | 1.8 s |
| Rust without tests | 0.5 s | 1.2 s |
| C | 0.3 s | 1.0 s |

In the browser, over the LAN: first exercise 0.9 s after opening the start
page, a run of `intro1` 0.8 s. All exercises and hostile programs pass.
