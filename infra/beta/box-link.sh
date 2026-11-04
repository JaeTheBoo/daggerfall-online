#!/bin/bash
# The beta's private line between its two boxes: WireGuard on wg0, so the account service on the VPS and the relay and
# game server on the dedicated box talk only through an encrypted line. Run it as root on each box. The first run makes
# this box's key and prints its public half. Run it again with the other box's key to bring the line up.
# Safe to run again: the key stays.
set -euo pipefail
LINK_SELF=${LINK_SELF:?this box on the line: 10.66.0.1 the dedicated box, 10.66.0.2 the VPS}
LINK_PEER=${LINK_PEER:?the other box on the line}
LINK_PEER_HOST=${LINK_PEER_HOST:?the other box public address}
LINK_PORTS=${LINK_PORTS:?the TCP ports on this box the other box may reach over the line}
LINK_PEER_KEY=${LINK_PEER_KEY:-}
PORT=51820

command -v wg >/dev/null || { apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq wireguard-tools >/dev/null; }
install -d -m 700 /etc/wireguard
[ -f /etc/wireguard/wg0.key ] || (umask 077 && wg genkey > /etc/wireguard/wg0.key)
echo "-- this box's line key: $(wg pubkey < /etc/wireguard/wg0.key)"
if [ -z "$LINK_PEER_KEY" ]; then
  echo "-- run again with LINK_PEER_KEY set to the other box's line key"
  exit 0
fi

# The private key stays in its own file. The config only names it.
(umask 077 && cat > /etc/wireguard/wg0.conf <<EOF
[Interface]
Address = $LINK_SELF/24
ListenPort = $PORT
PostUp = wg set %i private-key /etc/wireguard/wg0.key

[Peer]
PublicKey = $LINK_PEER_KEY
AllowedIPs = $LINK_PEER/32
Endpoint = $LINK_PEER_HOST:$PORT
PersistentKeepalive = 25
EOF
)

# Only the other box may knock on the line's port, and over the line only these ports answer it.
if command -v ufw >/dev/null; then
  ufw allow from "$LINK_PEER_HOST" to any port "$PORT" proto udp comment 'dfo line' >/dev/null
  for p in $LINK_PORTS; do
    ufw allow in on wg0 from "$LINK_PEER" to "$LINK_SELF" port "$p" proto tcp comment 'dfo line' >/dev/null
  done
  ufw status | grep -q '^Status: active' || echo "-- ufw is not active here: its rules wait until it is"
fi

# Caddy binds sites to this box's line address, so it starts after the line is up.
mkdir -p /etc/systemd/system/caddy.service.d
printf '[Unit]\nAfter=wg-quick@wg0.service\nWants=wg-quick@wg0.service\n' > /etc/systemd/system/caddy.service.d/dfo-link.conf
systemctl daemon-reload
systemctl enable wg-quick@wg0 >/dev/null 2>&1
systemctl restart wg-quick@wg0
wg show wg0 | grep -E 'peer|endpoint|allowed|handshake' || true
ping -c 2 -W 2 "$LINK_PEER" >/dev/null 2>&1 && echo "-- the other box answers on the line" || echo "-- no answer yet on the line: run this on the other box too"
