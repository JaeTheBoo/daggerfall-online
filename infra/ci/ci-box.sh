#!/bin/bash
# Sets up the CI box: GitHub Actions runners for this repository, and the append-only store the game server backs up
# into. Run it as root on Ubuntu 24.04, from a copy of this folder. Safe to run again: what is in place is kept, and a
# runner restarts only when its limits change, which ends the job it is running.
#   scp -r infra/ci ubuntu@CI_BOX:
#   ssh ubuntu@CI_BOX "sudo GAME_SERVER_IP=<ip> RUNNER_TOKEN=<token> bash ci/ci-box.sh"
# RUNNER_TOKEN is a registration token, needed only while a runner is unregistered:
#   gh api -X POST repos/OWNER/REPO/actions/runners/registration-token -q .token
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive

REPOSITORY=${REPOSITORY:-JaeTheBoo/dfo-online-source}
RUNNER_COUNT=${RUNNER_COUNT:-4}
RUNNER_LABEL=${RUNNER_LABEL:-dfo-ci}
DEPLOY_RUNNER_COUNT=${DEPLOY_RUNNER_COUNT:-6}
DEPLOY_RUNNER_LABEL=${DEPLOY_RUNNER_LABEL:-dfo-deploy}
RUNNER_VERSION=2.338.2
RUNNER_SHA256=baebf204307bac6193480852732f0aba2ae97b6c5597c244f4d5558390147c40
GH_VERSION=2.106.0
GH_SHA256=d76d387b8fe7619b9b7bfdf40883fa2b38f6e80cf773a3f4b1fcd5e8070ab346
NODE_VERSION=22.23.5
NODE_SHA256=cdeb8670a0c81f51b4dc4ac61919f9b1ad917b304bf8221eb939570663d240f8
REST_SERVER_VERSION=0.15.0
REST_SERVER_SHA256=822e3d7211077305ec358a8c6548ef46307ae53f71bc6a4a6da72ac53e35e007
BACKUP_USER=dfo-backup
BACKUP_ROOT=/srv/backup
BACKUP_PORT=8000
BACKUP_CLIENT=${BACKUP_CLIENT:-dfo-beta}
SYSTEM_MEMORY_MB=4096
SWAP_SIZE_GB=8
: "${GAME_SERVER_IP:?set GAME_SERVER_IP: only the game server may reach the backup store}"
[ "$(id -u)" = 0 ] || { echo "run it as root"; exit 1; }
script_dir=$(dirname "$(readlink -f "$0")")
public_ip=$(ip -4 route get 1.1.1.1 | awk '{ for (i = 1; i < NF; i++) if ($i == "src") print $(i + 1) }')

echo "== packages"
apt-get update -qq
apt-get -y -qq upgrade
apt-get -y -qq install git curl ca-certificates jq zstd unzip xz-utils build-essential ufw fail2ban \
  unattended-upgrades restic apache2-utils sqlite3 openssl
cat > /etc/apt/apt.conf.d/20auto-upgrades <<'EOF'
APT::Periodic::Update-Package-Lists "1";
APT::Periodic::Unattended-Upgrade "1";
EOF

echo "== gh and node"
# GitHub's own runners carry both, and some jobs call them without installing them first: the desktop release's
# version and publish jobs, and reuse-verify's wait. Without gh, that wait fails quietly and verifies again.
installed_gh=$(gh --version 2>/dev/null | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -n 1 || true)
if [ "$installed_gh" != "$GH_VERSION" ]; then
  download_directory=$(mktemp -d)
  curl -fsSL -o "$download_directory/gh.deb" \
    "https://github.com/cli/cli/releases/download/v$GH_VERSION/gh_${GH_VERSION}_linux_amd64.deb"
  echo "$GH_SHA256  $download_directory/gh.deb" | sha256sum -c -
  dpkg -i "$download_directory/gh.deb" >/dev/null
  rm -rf "$download_directory"
fi
node_directory=/opt/node-v$NODE_VERSION
if [ ! -x "$node_directory/bin/node" ]; then
  download_directory=$(mktemp -d)
  curl -fsSL -o "$download_directory/node.tar.xz" \
    "https://nodejs.org/dist/v$NODE_VERSION/node-v$NODE_VERSION-linux-x64.tar.xz"
  echo "$NODE_SHA256  $download_directory/node.tar.xz" | sha256sum -c -
  mkdir -p "$node_directory"
  tar -xJf "$download_directory/node.tar.xz" -C "$node_directory" --strip-components=1 --no-same-owner
  rm -rf "$download_directory"
fi
for tool in node npm npx; do ln -sfn "$node_directory/bin/$tool" "/usr/local/bin/$tool"; done
echo "$(gh --version | head -n 1), node $(node --version)"

echo "== firewall"
ufw default deny incoming >/dev/null
ufw default allow outgoing >/dev/null
ufw allow 22/tcp >/dev/null
ufw allow from "$GAME_SERVER_IP" to any port "$BACKUP_PORT" proto tcp >/dev/null
ufw --force enable >/dev/null
ufw status | head -12

echo "== fail2ban"
systemctl enable --now fail2ban >/dev/null 2>&1
systemctl is-active fail2ban

echo "== swap"
# GitHub's runners have swap, and the build's bundler leans on it at its peak; without it the build is killed.
if [ ! -f /swapfile ]; then
  fallocate -l "${SWAP_SIZE_GB}G" /swapfile
  chmod 600 /swapfile
  mkswap /swapfile >/dev/null
  echo '/swapfile none swap sw 0 0' >> /etc/fstab
fi
swapon --show=NAME --noheadings | grep -qx /swapfile || swapon /swapfile
swapon --show

echo "== runners"
runner_archive=/opt/actions-runner/actions-runner-linux-x64-$RUNNER_VERSION.tar.gz
if [ ! -f "$runner_archive" ]; then
  mkdir -p /opt/actions-runner
  curl -fsSL -o "$runner_archive.part" \
    "https://github.com/actions/runner/releases/download/v$RUNNER_VERSION/actions-runner-linux-x64-$RUNNER_VERSION.tar.gz"
  echo "$RUNNER_SHA256  $runner_archive.part" | sha256sum -c -
  mv "$runner_archive.part" "$runner_archive"
fi
# The runner's own installer for the libraries it needs; it tries each libicu version in turn, so its misses are noise.
dependency_directory=$(mktemp -d)
tar -xzf "$runner_archive" -C "$dependency_directory" ./bin/installdependencies.sh
"$dependency_directory/bin/installdependencies.sh" >/dev/null 2>&1 || { echo "the runner's libraries did not install"; exit 1; }
rm -rf "$dependency_directory"
cpu_count=$(nproc)
cpus_per_runner=$((cpu_count / RUNNER_COUNT))
memory_total_mb=$(($(awk '/^MemTotal:/ { print $2 }' /proc/meminfo) / 1024))
memory_for_runners_mb=$((memory_total_mb - SYSTEM_MEMORY_MB))
memory_per_runner_mb=$((memory_for_runners_mb / RUNNER_COUNT))
[ "$cpus_per_runner" -ge 1 ] && [ "$memory_per_runner_mb" -ge 2048 ] || { echo "too small for $RUNNER_COUNT runners"; exit 1; }
# A runner may take twice its share: one heavy job (the build) at a time fits, as the others use far less.
memory_limit_mb=$((memory_per_runner_mb * 2))
[ "$memory_limit_mb" -le "$memory_for_runners_mb" ] || memory_limit_mb=$memory_for_runners_mb
# Registers one runner as its own user and systemd service, then writes the service's limits. The arguments are the
# user, the runner's label, the CPUs it may use (empty: all of them) and its memory limit in MB.
set_up_runner() {
  local runner_user=$1 runner_label=$2 cpu_list=$3 runner_memory_limit_mb=$4
  local runner_home=/srv/runners/$runner_user
  local runner_directory=$runner_home/actions-runner
  id "$runner_user" >/dev/null 2>&1 || useradd --create-home --home-dir "$runner_home" --shell /bin/bash "$runner_user"
  chmod 700 "$runner_home"
  if [ ! -f "$runner_directory/.runner" ]; then
    : "${RUNNER_TOKEN:?set RUNNER_TOKEN: $runner_user is not registered yet}"
    sudo -u "$runner_user" -H mkdir -p "$runner_directory"
    sudo -u "$runner_user" -H tar -xzf "$runner_archive" -C "$runner_directory"
    sudo -u "$runner_user" -H env RUNNER_TOKEN="$RUNNER_TOKEN" bash -c 'cd "$1" && ./config.sh --unattended \
      --url "https://github.com/$2" --token "$RUNNER_TOKEN" --name "$3" --labels "$4" --work _work --replace' \
      register "$runner_directory" "$REPOSITORY" "$(hostname -s)-$runner_user" "$runner_label"
  fi
  [ -f "$runner_directory/.service" ] || (cd "$runner_directory" && ./svc.sh install "$runner_user" >/dev/null)
  local service_name limits_directory limits_next
  service_name=$(cat "$runner_directory/.service")
  limits_directory=/etc/systemd/system/$service_name.d
  limits_next=$(mktemp)
  # A job that runs out of memory fails on its own: the runner stays up, and comes back if it ever exits.
  # Each runner has its own /tmp, as each GitHub job has its own machine: workflow steps and the tests that run them
  # write fixed names such as /tmp/insights.err, and the box refuses a write to another user's file there.
  # Each runner sees only its own processes. Every user may read a process's command line in /proc, and a deploy
  # hands curl the Cloudflare token on one, where a pull request's code on a check runner could read it.
  {
    echo "[Service]"
    [ -z "$cpu_list" ] || echo "CPUAffinity=$cpu_list"
    echo "MemoryMax=${runner_memory_limit_mb}M"
    echo "OOMPolicy=continue"
    echo "Restart=always"
    echo "RestartSec=10"
    echo "PrivateTmp=yes"
    echo "ProtectProc=invisible"
  } > "$limits_next"
  mkdir -p "$limits_directory"
  if cmp -s "$limits_next" "$limits_directory/limits.conf"; then
    rm -f "$limits_next"
    systemctl enable --now "$service_name" >/dev/null 2>&1
  else
    mv "$limits_next" "$limits_directory/limits.conf"
    chmod 644 "$limits_directory/limits.conf"
    systemctl daemon-reload
    systemctl enable "$service_name" >/dev/null 2>&1
    systemctl restart "$service_name"
  fi
  echo "$runner_user ($runner_label): CPUs ${cpu_list:-all}, up to ${runner_memory_limit_mb} MB, $(systemctl is-active "$service_name")"
}

# The check runners run pull requests' code. Node sizes its test pool from the CPUs a process may run on, so each
# runner is pinned to its own share and a test shard keeps to it.
for runner_number in $(seq 1 "$RUNNER_COUNT"); do
  first_cpu=$(((runner_number - 1) * cpus_per_runner))
  set_up_runner "runner$runner_number" "$RUNNER_LABEL" "$first_cpu-$((first_cpu + cpus_per_runner - 1))" "$memory_limit_mb"
done
# The deploy runners take the jobs that hold secrets or build what ships, and never a pull request's code, so nothing
# a pull request leaves on a runner meets a secret. Many of their jobs wait on another job, as the site's deploy waits
# on the account service's, which needs a runner of its own. So there are many. The site's build is the check
# runners' build, so a deploy runner may take as much memory as a check runner.
for runner_number in $(seq 1 "$DEPLOY_RUNNER_COUNT"); do
  set_up_runner "deploy$runner_number" "$DEPLOY_RUNNER_LABEL" "" "$memory_limit_mb"
done

echo "== backup store"
id "$BACKUP_USER" >/dev/null 2>&1 || useradd --system --home-dir "$BACKUP_ROOT" --shell /usr/sbin/nologin "$BACKUP_USER"
install -d -m 700 -o "$BACKUP_USER" -g "$BACKUP_USER" "$BACKUP_ROOT" "$BACKUP_ROOT/repos" "$BACKUP_ROOT/tls" \
  "$BACKUP_ROOT/secrets"
installed_rest_server=$(/usr/local/bin/rest-server --version 2>/dev/null | grep -oE '[0-9]+\.[0-9]+\.[0-9]+' | head -n 1 || true)
if [ "$installed_rest_server" != "$REST_SERVER_VERSION" ]; then
  download_directory=$(mktemp -d)
  archive_name=rest-server_${REST_SERVER_VERSION}_linux_amd64
  curl -fsSL -o "$download_directory/$archive_name.tar.gz" \
    "https://github.com/restic/rest-server/releases/download/v$REST_SERVER_VERSION/$archive_name.tar.gz"
  echo "$REST_SERVER_SHA256  $download_directory/$archive_name.tar.gz" | sha256sum -c -
  tar -xzf "$download_directory/$archive_name.tar.gz" -C "$download_directory"
  install -m 755 "$download_directory/$archive_name/rest-server" /usr/local/bin/rest-server
  rm -rf "$download_directory"
fi
/usr/local/bin/rest-server --version
if [ ! -s "$BACKUP_ROOT/tls/cert.pem" ]; then
  openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:prime256v1 -nodes -days 3650 -subj "/CN=$(hostname -f)" \
    -addext "subjectAltName=IP:$public_ip" -keyout "$BACKUP_ROOT/tls/key.pem" -out "$BACKUP_ROOT/tls/cert.pem" 2>/dev/null
  chown "$BACKUP_USER:$BACKUP_USER" "$BACKUP_ROOT/tls/key.pem" "$BACKUP_ROOT/tls/cert.pem"
  chmod 600 "$BACKUP_ROOT/tls/key.pem"
fi
restic_password_file=$BACKUP_ROOT/secrets/restic-password
client_password_file=$BACKUP_ROOT/secrets/$BACKUP_CLIENT.store-password
for secret_file in "$restic_password_file" "$client_password_file"; do
  if [ ! -s "$secret_file" ]; then
    (umask 077 && openssl rand -hex 32 | tr -d '\n' > "$secret_file")
    chown "$BACKUP_USER:$BACKUP_USER" "$secret_file"
  fi
done
password_list=$BACKUP_ROOT/repos/.htpasswd
[ -f "$password_list" ] || install -m 600 -o "$BACKUP_USER" -g "$BACKUP_USER" /dev/null "$password_list"
htpasswd -iB "$password_list" "$BACKUP_CLIENT" < "$client_password_file" 2>/dev/null
client_repository=$BACKUP_ROOT/repos/$BACKUP_CLIENT
if [ ! -f "$client_repository/config" ]; then
  sudo -u "$BACKUP_USER" restic init --repo "$client_repository" --password-file "$restic_password_file"
fi
# The game server's own credentials may add snapshots but never remove one, so a taken-over game server cannot
# erase its own history. Thinning old snapshots happens here, as the store's user.
cat > /etc/systemd/system/dfo-backup-store.service <<EOF
[Unit]
Description=Daggerfall Online backup store: the game server's restic repository, append-only
Wants=network-online.target
After=network-online.target

[Service]
User=$BACKUP_USER
Group=$BACKUP_USER
ExecStart=/usr/local/bin/rest-server --path $BACKUP_ROOT/repos --listen :$BACKUP_PORT --append-only --private-repos \
  --tls --tls-cert $BACKUP_ROOT/tls/cert.pem --tls-key $BACKUP_ROOT/tls/key.pem
Restart=on-failure
NoNewPrivileges=yes
PrivateTmp=yes
ProtectHome=yes
ProtectSystem=strict
ReadWritePaths=$BACKUP_ROOT/repos

[Install]
WantedBy=multi-user.target
EOF

echo "== backup upkeep"
install -m 755 "$script_dir/backup-upkeep.sh" /usr/local/sbin/dfo-backup-upkeep
cat > /etc/systemd/system/dfo-backup-upkeep.service <<EOF
[Unit]
Description=Daggerfall Online backup upkeep: thin old snapshots, read some back, restore the newest

[Service]
Type=oneshot
User=$BACKUP_USER
Group=$BACKUP_USER
Environment=RESTIC_REPOSITORY=$client_repository
Environment=RESTIC_PASSWORD_FILE=$restic_password_file
Environment=RESTIC_CACHE_DIR=$BACKUP_ROOT/cache
ExecStart=/usr/local/sbin/dfo-backup-upkeep
Nice=10
IOSchedulingClass=idle
PrivateTmp=yes
EOF
# the game's quietest hours, night across the Americas
cat > /etc/systemd/system/dfo-backup-upkeep.timer <<'EOF'
[Unit]
Description=Daggerfall Online backup upkeep, once a day

[Timer]
OnCalendar=*-*-* 10:00:00 UTC
RandomizedDelaySec=15min
Persistent=true

[Install]
WantedBy=timers.target
EOF
systemctl daemon-reload
systemctl enable dfo-backup-store.service dfo-backup-upkeep.timer >/dev/null 2>&1
systemctl restart dfo-backup-store.service
systemctl start dfo-backup-upkeep.timer
systemctl is-active dfo-backup-store.service

echo "== the game server's bundle"
bundle_file=$BACKUP_ROOT/secrets/$BACKUP_CLIENT.bundle
(
  umask 077
  {
    echo "BACKUP_REPOSITORY=rest:https://$public_ip:$BACKUP_PORT/$BACKUP_CLIENT/"
    echo "BACKUP_STORE_USER=$BACKUP_CLIENT"
    echo "BACKUP_STORE_PASSWORD=$(cat "$client_password_file")"
    echo "BACKUP_RESTIC_PASSWORD=$(cat "$restic_password_file")"
    echo "BACKUP_CERTIFICATE=$(base64 -w0 "$BACKUP_ROOT/tls/cert.pem")"
  } > "$bundle_file"
)
echo "$bundle_file: pipe it into backup-client.sh install on the game server, never onto a screen"
echo "== done"
