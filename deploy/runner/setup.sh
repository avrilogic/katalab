#!/bin/bash
# Once on a fresh katalab-runner (Ubuntu), while it still has the internet:
# Docker and the guest agent. docu/deployment.md says how it goes on.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
cloud-init status --wait >/dev/null || true
echo 'DPkg::Lock::Timeout "600";' > /etc/apt/apt.conf.d/90wait
apt-get update -q
apt-get upgrade -yq
apt-get install -yq ca-certificates curl qemu-guest-agent
install -m 0755 -d /etc/apt/keyrings
curl -fsSL https://download.docker.com/linux/ubuntu/gpg -o /etc/apt/keyrings/docker.asc
. /etc/os-release
echo "deb [arch=amd64 signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/ubuntu $VERSION_CODENAME stable" \
	> /etc/apt/sources.list.d/docker.list
apt-get update -q
apt-get install -yq docker-ce docker-ce-cli containerd.io docker-compose-plugin
# Without the internet these only fail and fill the log.
systemctl disable --now apt-daily.timer apt-daily-upgrade.timer unattended-upgrades.service motd-news.timer 2>/dev/null || true
systemctl enable --now qemu-guest-agent 2>/dev/null || true
install -d -m 0750 /opt/katalab-runner
docker version --format '{{.Server.Version}}'
