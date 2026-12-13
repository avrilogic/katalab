#!/bin/bash
# Rolls the runner's images out to its machine. Run it on Jean's PC:
#
#   bash deploy/runner/update.sh sha-1234567
#
# The machine has no way to the registry, so public fetches the images and
# they go through this PC. Runs under way are interrupted.
set -euo pipefail
tag=${1:?tag, e.g. sha-1234567}
here=$(cd "$(dirname "$0")" && pwd)
public=jean@public.mgmt
vm=(ssh -o BatchMode=yes -J "$public" jean@10.77.0.2)
images="gitea.public.mgmt/jean/katalab-runner:$tag gitea.public.mgmt/jean/katalab-sandbox-host:$tag"

echo "fetching $tag"
ssh -o BatchMode=yes "$public" "bash -c 'for i in $images; do docker pull -q \$i; done'"
echo "handing it over"
ssh -o BatchMode=yes "$public" "docker save $images" | "${vm[@]}" 'sudo docker load'
ssh -o BatchMode=yes "$public" "docker rmi $images" > /dev/null

"${vm[@]}" 'sudo tee /opt/katalab-runner/compose.yml > /dev/null' < "$here/compose.yml"
"${vm[@]}" "sudo bash -s" <<R
set -e
cd /opt/katalab-runner
test -s runner.env
echo "TAG=$tag" > .env
docker compose up -d --remove-orphans --wait
docker image prune -af > /dev/null
docker compose ps --format '{{.Service}} {{.Image}} {{.Status}}'
R
