#!/bin/sh
# Starts the daemon and puts the sandbox's root file system into it as the
# image katalab-sandbox:current, once per version of this image.
set -eu
export DOCKER_HOST=unix:///run/sandbox/docker.sock
# The daemon's init is not process 1 here; it shall still collect orphans.
export TINI_SUBREAPER=1
version=$(cat /sandbox.version)

dockerd-entrypoint.sh dockerd &
daemon=$!
trap 'kill -TERM $daemon' TERM INT

until docker info >/dev/null 2>&1; do
	kill -0 $daemon || exit 1
	sleep 0.2
done

# The parent of all sandboxes' cgroups. Otherwise the first sandbox makes it,
# and gVisor fails to remove it with that sandbox while others still run.
mkdir -p /sys/fs/cgroup/docker

if ! docker image inspect "katalab-sandbox:$version" >/dev/null 2>&1; then
	echo "importing the sandbox image"
	tar -C /sandbox --exclude=./proc --exclude=./sys --exclude=./dev -c . | docker import \
		--change 'ENV PATH=/opt/rust/bin:/usr/local/go/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin' \
		- "katalab-sandbox:$version" >/dev/null
fi
docker tag "katalab-sandbox:$version" katalab-sandbox:current
docker image prune -af --filter "until=1h" >/dev/null 2>&1 || true
echo "ready"
# A signal interrupts the first wait; the second one waits for the end.
wait $daemon || wait $daemon
