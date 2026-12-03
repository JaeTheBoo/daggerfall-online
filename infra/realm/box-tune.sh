#!/bin/bash
# Kernel limits for a box that holds thousands of sockets. Safe to run again.
# A relay deploy drops every player at once, so the listen backlog must take the whole reconnect wave.
# Caddy, the relay's processes and the account service talk over loopback: the port range must outlast them.
# BBR with fq paces each socket, which keeps small game frames from queueing behind a save's upload.
set -euo pipefail

cat > /etc/sysctl.d/90-dfo.conf <<'EOF'
net.core.somaxconn = 65535
net.ipv4.tcp_max_syn_backlog = 65535
net.core.netdev_max_backlog = 16384
net.ipv4.ip_local_port_range = 10240 65000
net.ipv4.tcp_fin_timeout = 15
net.core.default_qdisc = fq
net.ipv4.tcp_congestion_control = bbr
net.ipv4.tcp_slow_start_after_idle = 0
net.core.rmem_max = 16777216
net.core.wmem_max = 16777216
net.ipv4.tcp_wmem = 4096 65536 16777216
vm.swappiness = 10
EOF
modprobe tcp_bbr 2>/dev/null || true
sysctl --system >/dev/null
sysctl -n net.core.somaxconn net.ipv4.tcp_congestion_control net.core.default_qdisc
