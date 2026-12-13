#!/bin/bash
# Updates Ubuntu and Docker on the runner's machine, once a month or when a
# hole in the kernel or Docker is known. Run it on Jean's PC. The machine gets
# the LAN for a few minutes; before that the runner stops, so no code of
# strangers runs meanwhile.
set -euo pipefail
pve=root@pve1.mgmt
vm=(ssh -o BatchMode=yes -J jean@public.mgmt jean@10.77.0.2)

"${vm[@]}" 'cd /opt/katalab-runner && sudo docker compose stop'
cleanup() { ssh -o BatchMode=yes "$pve" 'qm set 103 --delete net0 2>/dev/null || true'; }
trap cleanup EXIT
ssh -o BatchMode=yes "$pve" 'qm set 103 --net0 virtio=BC:24:11:C7:7A:63,bridge=vmbr0'
sleep 15
"${vm[@]}" 'sudo bash -s' <<'R'
set -e
export DEBIAN_FRONTEND=noninteractive
apt-get update -q && apt-get full-upgrade -yq && apt-get autoremove -yq
R
cleanup
trap - EXIT
"${vm[@]}" 'sudo systemctl reboot' || true
sleep 60
"${vm[@]}" 'uname -r; cd /opt/katalab-runner && sudo docker compose up -d --wait && sudo docker compose ps; ip -br addr'
