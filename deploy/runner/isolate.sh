#!/bin/bash
# After setup.sh and after the LAN card was removed: fixes the network, so
# that cloud-init does not make a new machine (with new host keys) out of it
# whenever a card comes or goes.
set -euo pipefail
touch /etc/cloud/cloud-init.disabled
rm -f /etc/netplan/*.yaml
cat > /etc/netplan/10-katalab.yaml <<'Y'
network:
  version: 2
  ethernets:
    eth1: # to public, always there
      match: { macaddress: "bc:24:11:94:89:05" }
      set-name: eth1
      addresses: [10.77.0.2/30]
      link-local: []
    eth0: # the LAN, only while maintain.sh runs
      match: { macaddress: "bc:24:11:c7:7a:63" }
      set-name: eth0
      dhcp4: true
      optional: true
Y
chmod 600 /etc/netplan/10-katalab.yaml
netplan generate
# Nothing here waits for a network; with this the start takes two minutes.
systemctl mask systemd-networkd-wait-online.service
