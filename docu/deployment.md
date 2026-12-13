# Deployment

KataLab runs on Jean's machine `public`, managed by edgegate, since
2026-12-13. Code of learners runs on a virtual machine of its own,
`katalab-runner`.

| Address | Who gets there |
|---|---|
| <https://katalab.jeanavril.com> | at the moment the LAN only; everybody once the host is public (below) |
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
| Host | `katalab.jeanavril.com` | `host_uv6ymcdpxp2e3brf` |

Plain settings are in the deployment (`container.env`). Secrets come from the
configuration as `/etc/edgegate-config/katalab.env`: database, runner token,
mailbox, Google client. Copies for Claude sessions are in `claude-secrets`
(`katalab-*`). After changing one: `SetConfigValues`, `ReleaseConfig`, then
`Deploy` with the running image.

Every push to `master` that changes the app rolls out by itself. The first
admin:

```sh
ssh -t jean@public.mgmt 'docker exec (docker ps -q -f name=^katalab-v) /katalab create-admin --email <address> --name Jean'
```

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
go test -count=1 ./internal/check/rpc/
```

Run them after every new image. They take places, so learners wait meanwhile.

**From scratch:** create the VM with two cards (`vmbr0`, `vmbr77`), run
`deploy/runner/setup.sh` in it, take the first card away, run
`deploy/runner/isolate.sh`, write `/opt/katalab-runner/runner.env` with
`KATALAB_RUNNER_TOKEN`, then `update.sh`. On `public`:
`deploy/public/setup.sh <MAC of its card on vmbr77>`. The MACs are in the scripts.

## Going public

After Jean has released the privacy text (`legal/privacy.md`): set `exposure`
of the host to `EXPOSURE_PUBLIC_AND_LOCAL` (`HostService/UpdateHost`). Then
check from outside (`curl --resolve katalab.jeanavril.com:443:207.180.222.207`)
that limits see the visitor's address and not horus's.

## Open

- No backup of the volume `katalab-db_postgres-data` yet.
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
