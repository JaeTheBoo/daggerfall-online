#!/bin/bash
# Sets up the game server's backup store on the CI box: restic's rest-server, append-only, open to the game server
# alone, and the upkeep that thins, checks and restores its snapshots. Run it as root on Ubuntu 24.04, from a copy of
# this folder. Safe to run again: the passwords, the certificate and the snapshots stay.
#   scp -r infra/backup ubuntu@CI_BOX:
#   ssh ubuntu@CI_BOX "sudo GAME_SERVER_IP=<ip> bash backup/backup-store.sh"
# It ends by writing the game server's bundle, which backup-client.sh install reads on its stdin.
set -euo pipefail
: "${GAME_SERVER_IP:?set GAME_SERVER_IP: only the game server may reach the store}"
REST_SERVER_VERSION=0.15.0
REST_SERVER_SHA256=822e3d7211077305ec358a8c6548ef46307ae53f71bc6a4a6da72ac53e35e007
BACKUP_USER=dfo-backup
BACKUP_ROOT=/srv/backup
BACKUP_PORT=8000
BACKUP_CLIENT=${BACKUP_CLIENT:-game-server}
script_dir=$(dirname "$(readlink -f "$0")")
public_ip=$(ip -4 route get 1.1.1.1 | awk '{ for (i = 1; i < NF; i++) if ($i == "src") print $(i + 1) }')

[ "$(id -u)" = 0 ] || { echo "run it as root"; exit 1; }

echo "== packages"
apt-get update -qq
DEBIAN_FRONTEND=noninteractive apt-get -y -qq install restic apache2-utils sqlite3 jq openssl curl ufw >/dev/null
restic version
ufw allow from "$GAME_SERVER_IP" to any port "$BACKUP_PORT" proto tcp >/dev/null

echo "== the store"
id "$BACKUP_USER" >/dev/null 2>&1 || useradd --system --home-dir "$BACKUP_ROOT" --shell /usr/sbin/nologin "$BACKUP_USER"
install -d -m 700 -o "$BACKUP_USER" -g "$BACKUP_USER" "$BACKUP_ROOT" "$BACKUP_ROOT/repos" "$BACKUP_ROOT/tls" \
  "$BACKUP_ROOT/secrets" "$BACKUP_ROOT/cache"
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

echo "== upkeep"
install -m 755 "$script_dir/backup-upkeep.sh" /usr/local/sbin/dfo-backup-upkeep
# One unit for both kinds. The stamp after a run that worked runs as root (the +), since only root writes the
# watch's metric files.
cat > /etc/systemd/system/dfo-backup-upkeep@.service <<EOF
[Unit]
Description=Daggerfall Online backup upkeep of the game server's store: %i

[Service]
Type=oneshot
User=$BACKUP_USER
Group=$BACKUP_USER
Environment=RESTIC_REPOSITORY=$client_repository
Environment=RESTIC_PASSWORD_FILE=$restic_password_file
Environment=RESTIC_CACHE_DIR=$BACKUP_ROOT/cache
ExecStart=/usr/local/sbin/dfo-backup-upkeep %i
ExecStartPost=+/usr/local/sbin/dfo-backup-upkeep stamp %i
Nice=19
IOSchedulingClass=best-effort
IOSchedulingPriority=7
PrivateTmp=yes
EOF
# the game's quietest hours, night across the Americas; the weekly one starts after the daily one is done
write_upkeep_timer() { # kind, calendar
  cat > "/etc/systemd/system/dfo-backup-upkeep-$1.timer" <<EOF
[Unit]
Description=Daggerfall Online backup upkeep, $1

[Timer]
OnCalendar=$2
Unit=dfo-backup-upkeep@$1.service
Persistent=true

[Install]
WantedBy=timers.target
EOF
}
write_upkeep_timer daily '*-*-* 10:00:00 UTC'
write_upkeep_timer weekly 'Sun *-*-* 12:00:00 UTC'
systemctl daemon-reload
systemctl enable dfo-backup-store.service dfo-backup-upkeep-daily.timer dfo-backup-upkeep-weekly.timer >/dev/null 2>&1
systemctl restart dfo-backup-store.service
systemctl start dfo-backup-upkeep-daily.timer dfo-backup-upkeep-weekly.timer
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
echo "Keep $restic_password_file in the password manager too: without it no backup can be read."
