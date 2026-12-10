#!/bin/bash
# Sets up the CI box's base: its packages, its firewall and fail2ban. The game server's backups
# (infra/backup/backup-store.sh) and the watch (infra/ops/ops-box.sh) run on it. It keeps no GitHub Actions runner:
# every job runs on GitHub's own runners, and a runner here would take any job a pull request named it for. So each
# runner service and user the script finds is stopped and removed. Run it as root on Ubuntu 24.04, from a copy of this
# folder. Safe to run again.
#   scp -r infra/ci ubuntu@CI_BOX:
#   ssh ubuntu@CI_BOX "sudo bash ci/ci-box.sh"
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
[ "$(id -u)" = 0 ] || { echo "run it as root"; exit 1; }

echo "== packages"
apt-get update -qq
apt-get -y -qq upgrade
apt-get -y -qq install curl ca-certificates jq zstd sqlite3 openssl ufw fail2ban unattended-upgrades
cat > /etc/apt/apt.conf.d/20auto-upgrades <<'EOF'
APT::Periodic::Update-Package-Lists "1";
APT::Periodic::Unattended-Upgrade "1";
EOF

echo "== firewall"
ufw default deny incoming >/dev/null
ufw default allow outgoing >/dev/null
ufw allow 22/tcp >/dev/null
ufw --force enable >/dev/null
ufw status | head -12

echo "== fail2ban"
systemctl enable --now fail2ban >/dev/null 2>&1
systemctl is-active fail2ban

echo "== no runners"
# A runner's service is the unit its svc.sh installed; its user and files live under /srv/runners.
for service_file in /etc/systemd/system/actions.runner.*.service; do
  [ -e "$service_file" ] || continue
  service_name=$(basename "$service_file")
  systemctl disable --now "$service_name" >/dev/null 2>&1 || true
  rm -rf "$service_file" "/etc/systemd/system/$service_name.d"
  echo "removed the service $service_name"
done
systemctl daemon-reload
for runner_home in /srv/runners/*/; do
  [ -d "$runner_home" ] || continue
  runner_user=$(basename "$runner_home")
  if id "$runner_user" >/dev/null 2>&1; then
    pkill -KILL -u "$runner_user" || true
    userdel "$runner_user"
  fi
  rm -rf "$runner_home"
  echo "removed the runner user $runner_user"
done
rm -rf /srv/runners /opt/actions-runner
echo "== done"
