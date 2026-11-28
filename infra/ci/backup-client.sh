#!/bin/bash
# The game server's hourly backup into the CI box's append-only store. Run it as root on the game server.
#   install  sets it up: reads the store's bundle on stdin (ci-box.sh writes it), keeps it in /etc/dfo-backup,
#            installs itself as /usr/local/sbin/dfo-backup with an hourly timer, and takes the first backup.
#   run      takes one backup (the timer does this).
#   scp infra/ci/backup-client.sh debian@GAME_SERVER:/tmp/
#   ssh ubuntu@CI_BOX sudo cat /srv/backup/secrets/dfo-beta.bundle | ssh debian@GAME_SERVER sudo bash /tmp/backup-client.sh install
# The bundle goes from one box to the other through one pipe, so its passwords are never in a file or on a screen between.
set -euo pipefail
CONFIG_DIRECTORY=/etc/dfo-backup
STATE_DIRECTORY=${STATE_DIRECTORY:-/srv/dfo/beta/state}
STAGE_DIRECTORY=/var/lib/dfo-backup/stage
# Taken as they are: small, and written only by a deploy. The state is copied through its databases first.
KEPT_PATHS=(/srv/dfo/beta/secrets /srv/dfo/beta/relay.conf /etc/caddy)
KEPT_PATTERNS=('/etc/systemd/system/dfo-beta-*')

# Copies every database through SQLite itself (VACUUM INTO), which gives a whole copy while the services write to
# it; a plain file copy could catch a database between the two halves of a write. Everything else is copied as files.
stage_state() {
  rm -rf "$STAGE_DIRECTORY"
  install -d -m 700 "$STAGE_DIRECTORY/state"
  local database relative target integrity database_count=0
  while IFS= read -r -d '' database; do
    relative=${database#"$STATE_DIRECTORY"/}
    target=$STAGE_DIRECTORY/state/$relative
    case "$target" in *"'"*) echo "a quote in a database path: $database"; exit 1 ;; esac
    mkdir -p "$(dirname "$target")"
    sqlite3 -readonly "$database" "VACUUM INTO '$target'"
    integrity=$(sqlite3 -readonly "$target" 'PRAGMA integrity_check')
    if [ "$integrity" != ok ]; then
      echo "the copy of $relative is damaged: $integrity"
      exit 1
    fi
    database_count=$((database_count + 1))
  done < <(find "$STATE_DIRECTORY" -type f -name '*.sqlite' -print0)
  # A wiped or new state folder must not turn into hours of empty snapshots that crowd out the good ones.
  if [ "$database_count" -eq 0 ]; then
    echo "no database under $STATE_DIRECTORY: nothing backed up"
    exit 1
  fi
  (cd "$STATE_DIRECTORY" && find . -type f ! -name '*.sqlite' ! -name '*.sqlite-wal' ! -name '*.sqlite-shm' \
    -exec cp --parents -p {} "$STAGE_DIRECTORY/state/" \;)
  echo "staged $database_count databases from $STATE_DIRECTORY"
}

run_backup() {
  set -a
  # shellcheck source=/dev/null
  . "$CONFIG_DIRECTORY/client.env"
  set +a
  stage_state
  local backup_paths=("$STAGE_DIRECTORY") path pattern
  for path in "${KEPT_PATHS[@]}"; do
    if [ -e "$path" ]; then backup_paths+=("$path"); fi
  done
  for pattern in "${KEPT_PATTERNS[@]}"; do
    # unquoted on purpose: the pattern expands to the files it names
    for path in $pattern; do
      if [ -e "$path" ]; then backup_paths+=("$path"); fi
    done
  done
  restic backup --retry-lock 10m --cacert "$CONFIG_DIRECTORY/store.pem" --host "$(hostname -s)" --tag hourly \
    --quiet "${backup_paths[@]}"
  restic snapshots --cacert "$CONFIG_DIRECTORY/store.pem" --latest 1 --compact | tail -n 3
}

install_client() {
  local bundle repository store_user store_password restic_password certificate
  bundle=$(cat)
  bundle_value() { printf '%s\n' "$bundle" | sed -n "s/^$1=//p" | head -n 1; }
  repository=$(bundle_value BACKUP_REPOSITORY)
  store_user=$(bundle_value BACKUP_STORE_USER)
  store_password=$(bundle_value BACKUP_STORE_PASSWORD)
  restic_password=$(bundle_value BACKUP_RESTIC_PASSWORD)
  certificate=$(bundle_value BACKUP_CERTIFICATE)
  if [ -z "$repository" ] || [ -z "$store_user" ] || [ -z "$store_password" ] || [ -z "$restic_password" ] ||
    [ -z "$certificate" ]; then
    echo "the bundle on stdin is incomplete: pipe in the one ci-box.sh wrote"
    exit 1
  fi

  echo "== packages"
  apt-get update -qq
  DEBIAN_FRONTEND=noninteractive apt-get -y -qq install restic sqlite3 >/dev/null
  restic version

  echo "== settings"
  install -d -m 700 "$CONFIG_DIRECTORY"
  printf '%s' "$certificate" | base64 -d > "$CONFIG_DIRECTORY/store.pem"
  (umask 077 && printf '%s' "$restic_password" > "$CONFIG_DIRECTORY/restic-password")
  (
    umask 077
    cat > "$CONFIG_DIRECTORY/client.env" <<EOF
RESTIC_REPOSITORY=$repository
RESTIC_REST_USERNAME=$store_user
RESTIC_REST_PASSWORD=$store_password
RESTIC_PASSWORD_FILE=$CONFIG_DIRECTORY/restic-password
RESTIC_CACHE_DIR=/var/cache/dfo-backup
EOF
  )
  install -m 755 "$(readlink -f "$0")" /usr/local/sbin/dfo-backup

  echo "== timer"
  cat > /etc/systemd/system/dfo-backup.service <<'EOF'
[Unit]
Description=Daggerfall Online backup: the game server's state to the CI box's store
Wants=network-online.target
After=network-online.target

[Service]
Type=oneshot
ExecStart=/usr/local/sbin/dfo-backup run
Nice=10
IOSchedulingClass=idle
EOF
  cat > /etc/systemd/system/dfo-backup.timer <<'EOF'
[Unit]
Description=Daggerfall Online backup, every hour

[Timer]
OnCalendar=hourly
RandomizedDelaySec=10min
Persistent=true

[Install]
WantedBy=timers.target
EOF
  systemctl daemon-reload
  systemctl enable --now dfo-backup.timer >/dev/null 2>&1

  echo "== first backup"
  # a new server waiting for a restore has no state yet, and its first backup waits until it does
  if find "$STATE_DIRECTORY" -type f -name '*.sqlite' 2>/dev/null | grep -q .; then
    run_backup
  else
    echo "no state under $STATE_DIRECTORY yet: restore one, and the timer backs it up from then on"
  fi
  echo "== done: $(systemctl list-timers dfo-backup.timer --no-pager | sed -n 2p)"
}

[ "$(id -u)" = 0 ] || { echo "run it as root"; exit 1; }
case "${1:-}" in
  install) install_client ;;
  run) run_backup ;;
  *) echo "usage: $0 install|run"; exit 2 ;;
esac
