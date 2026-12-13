#!/bin/bash
# Once on public: the network card to katalab-runner. Its MAC is the argument.
# public may call the runner; the runner may call nothing, also if somebody
# breaks out of a sandbox and becomes root there.
set -euo pipefail
mac=${1:?MAC of the card on vmbr77}
cat > /etc/nftables-katalab.conf <<'N'
table inet katalab
delete table inet katalab
table inet katalab {
	chain from_runner {
		# After connection tracking, before Docker's redirections.
		type filter hook prerouting priority mangle; policy accept;
		iifname "runner0" ct state established,related accept
		iifname "runner0" counter drop
	}
}
N
cat > /etc/systemd/system/katalab-firewall.service <<'S'
[Unit]
Description=KataLab: nothing new from the runner's machine
Before=network-pre.target
Wants=network-pre.target
DefaultDependencies=no
After=systemd-modules-load.service local-fs.target

[Service]
Type=oneshot
RemainAfterExit=yes
ExecStart=/usr/sbin/nft -f /etc/nftables-katalab.conf

[Install]
WantedBy=multi-user.target
S
systemctl daemon-reload
systemctl enable --now katalab-firewall.service
cat > /etc/netplan/60-katalab.yaml <<Y
network:
  version: 2
  ethernets:
    runner0:
      match:
        macaddress: "$mac"
      set-name: runner0
      addresses: [10.77.0.1/30]
      link-local: []
      optional: true
Y
chmod 600 /etc/netplan/60-katalab.yaml
netplan generate
