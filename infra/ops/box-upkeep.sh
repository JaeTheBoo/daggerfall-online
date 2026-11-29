#!/bin/bash
# Keeps a box easy to look after: the tools an incident needs, services moved onto the libraries an upgrade installed,
# a record of load over time, and SSH by key alone. Run it as root on either box, from a copy of this folder, with
# sudo from an account that signs in by key. Safe to run again.
#   scp -r infra/ops debian@GAME_SERVER: && ssh debian@GAME_SERVER sudo bash ops/box-upkeep.sh
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
export NEEDRESTART_SUSPEND=1

[ "$(id -u)" = 0 ] || { echo "run it as root"; exit 1; }

echo "== tools"
apt-get update -qq
apt-get -y -qq install --no-install-recommends lsof strace sysstat tmux mtr-tiny iotop ncdu needrestart \
  unattended-upgrades >/dev/null
for tool_name in lsof strace sar tmux mtr iotop ncdu needrestart; do
  command -v "$tool_name" >/dev/null || { echo "$tool_name is missing"; exit 1; }
done
echo "lsof strace sar tmux mtr iotop ncdu needrestart"

echo "== needrestart"
# Upgrades install on their own each day. needrestart then restarts each service still running an old library, so a
# security fix takes effect. The game's services and the CI runners wait for a deploy or a reboot instead: a restart
# would drop the players or end the job.
install -d /etc/needrestart/conf.d
cat > /etc/needrestart/conf.d/dfo.conf <<'EOF'
# Written by infra/ops/box-upkeep.sh: change the script, not this file.
$nrconf{restart} = 'a';
$nrconf{override_rc}->{qr(^dfo-)} = 0;
$nrconf{override_rc}->{qr(^actions\.runner\.)} = 0;
EOF
perl -c /etc/needrestart/conf.d/dfo.conf 2>&1 | grep -q 'syntax OK' || { echo "dfo.conf does not parse"; exit 1; }
needrestart -r l -b | grep -E '^NEEDRESTART-(KSTA|SVC)' | sed 's/^NEEDRESTART-//' | head -n 20 || true

echo "== sysstat"
# sar keeps a record of CPU, memory, disk and network every 10 minutes, for the hours before a problem was noticed.
sed -i 's/^ENABLED=.*/ENABLED="true"/' /etc/default/sysstat
systemctl enable --now sysstat >/dev/null 2>&1
systemctl is-active sysstat

echo "== ssh"
# Keys only. sshd keeps the first value it reads, and this file sorts before cloud-init's, which turns passwords on.
# The account that ran sudo must have a key, or this change could lock it out.
sudo_home=$(getent passwd "${SUDO_USER:-root}" | cut -d: -f6)
grep -qE '^(ssh|ecdsa|sk-)' "$sudo_home/.ssh/authorized_keys" 2>/dev/null ||
  { echo "${SUDO_USER:-root} has no SSH key: SSH is left as it is"; exit 1; }
cat > /etc/ssh/sshd_config.d/10-dfo-keys-only.conf <<'EOF'
# Written by infra/ops/box-upkeep.sh: sign in with a key, never a password.
PasswordAuthentication no
KbdInteractiveAuthentication no
EOF
sshd -t
systemctl try-reload-or-restart ssh
sshd -T | grep -E '^(passwordauthentication|kbdinteractiveauthentication|pubkeyauthentication) ' | paste -sd ' '
echo "== done"
