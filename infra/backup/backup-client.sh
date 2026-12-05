#!/bin/bash
# The game server's backups into the CI box's append-only store (backup-store.sh), every 15 minutes. Run as root.
#   install        reads the store's bundle on stdin and installs restic, SQLite's own tools and the timer
#   run            takes one backup (the timer does this)
#   deploy COMMIT  takes one before a deploy, named by the commit it deploys (realm-stack.sh does this)
#   keep NAME      takes one the upkeep never thins, tagged kept and NAME (live-swap.sh does this)
#   restore ID     puts a snapshot's state back, and keeps the state it replaces beside it
# ssh ubuntu@CI_BOX sudo cat /srv/backup/secrets/game-server.bundle |
#   ssh debian@GAME_SERVER sudo bash /srv/dfo/app/infra/backup/backup-client.sh install
set -euo pipefail
CONFIG_DIRECTORY=/etc/dfo-backup
# The realm the box serves (infra/realm/realm.sh records it; a box with no record serves the beta), read at each run so
# a box that changes realm backs up the new one's folder and stops its units.
REALM=$(cat /srv/dfo/realm 2>/dev/null || echo beta)
REALM_DIRECTORY=/srv/dfo/$REALM
STATE_DIRECTORY=$REALM_DIRECTORY/state
WORK_DIRECTORY=/var/lib/dfo-backup
STAGE_DIRECTORY=$WORK_DIRECTORY/stage
TEXTFILE_DIRECTORY=/var/lib/prometheus/node-exporter
SQLITE_TOOLS=sqlite-tools-linux-x64-3540100
SQLITE_TOOLS_URL=https://sqlite.org/2026/$SQLITE_TOOLS.zip
SQLITE_TOOLS_SHA3_256=555635de98534d87a67ee2e6e1b0d79f494b1b33b223477d3e7a8ea0c66e416f
TOOLS_DIRECTORY=/usr/local/lib/dfo-backup/$SQLITE_TOOLS
# The account database names each character's save, so it is copied first, then the saves' index, and then the saves
# are held (hold_saves) before the other databases are copied.
FIRST_DATABASES=(v3/d1 v3/r2)
# Where the saves lie under the state, and the held copy of them that each snapshot takes in place of that folder.
SAVE_BLOBS_PATH=v3/r2/daggerfall-saves/blobs
HELD_SAVES_DIRECTORY=$STAGE_DIRECTORY/state/$SAVE_BLOBS_PATH
# Taken as they are: small, and written only by a deploy. The checkout and ARENA2 come back from git and fetch-data.sh.
KEPT_PATHS=("$REALM_DIRECTORY/secrets" "$REALM_DIRECTORY/relay.conf" /etc/caddy /var/lib/caddy /etc/dfo-ops)
# The box's SSH host keys, which the Discord secret's workflow pins, and the keys whose other half GitHub holds: the
# secret door's and the checkout's deploy key. A new box that takes them back needs no change on GitHub.
IDENTITY_PATHS=(/var/lib/dfodoor/.ssh /srv/dfo/.ssh)
KEPT_PATTERNS=('/etc/systemd/system/dfo-*' '/etc/ssh/ssh_host_*')
# The watch's silences, which Alertmanager writes whole each time.
WATCH_PATHS=(/var/lib/prometheus/alertmanager)
# Written while the box runs, so each is copied by SQLite like the state's databases, never read as a plain file.
SIDE_DATABASES=(/var/lib/grafana/grafana.db)
SIDE_STAGE_DIRECTORY=$STAGE_DIRECTORY/side
GAME_SERVICES=("dfo-$REALM-relay.target" "dfo-$REALM-accounts" "dfo-$REALM-gs")

fail() {
  echo "$*" >&2
  exit 1
}

load_settings() {
  [ -f "$CONFIG_DIRECTORY/client.env" ] || fail "no $CONFIG_DIRECTORY/client.env: run install first"
  set -a
  # shellcheck source=/dev/null
  . "$CONFIG_DIRECTORY/client.env"
  set +a
}

# One run at a time, held until the script exits. Two runs write the same copies in the stage, so restic could read
# a copy while the other run rewrites it. Enabling the timer starts a run at once, and a deploy can land on one.
take_backup_lock() {
  install -d -m 700 "$WORK_DIRECTORY"
  exec {backup_lock}> "$WORK_DIRECTORY/lock"
  flock -w 1800 "$backup_lock" || fail "another backup or restore has held $WORK_DIRECTORY/lock for 30 minutes"
}

# Succeeds when the state holds a database. find stops at the first one: piped into grep -q under pipefail, a find
# with thousands of paths left to write dies of SIGPIPE and reads as no state at all.
state_has_databases() {
  [ -n "$(find "$STATE_DIRECTORY" -type f -name '*.sqlite' -print -quit 2> /dev/null)" ]
}

# Succeeds when a database, relative to the state, lies in one of FIRST_DATABASES' folders.
is_first_database() {
  local prefix
  for prefix in "${FIRST_DATABASES[@]}"; do
    if [[ $1 == "$prefix"/* ]]; then return 0; fi
  done
  return 1
}

# Prints every database under the state, relative to it and NUL-separated, FIRST_DATABASES' folders first.
ordered_databases() {
  local all_databases=() relative prefix
  mapfile -d '' -t all_databases < <(find "$STATE_DIRECTORY" -type f -name '*.sqlite' -printf '%P\0' | sort -z)
  for prefix in "${FIRST_DATABASES[@]}"; do
    for relative in "${all_databases[@]}"; do
      if [[ $relative == "$prefix"/* ]]; then printf '%s\0' "$relative"; fi
    done
  done
  for relative in "${all_databases[@]}"; do
    if ! is_first_database "$relative"; then printf '%s\0' "$relative"; fi
  done
}

# Prints the names of the files directly in a folder, NUL-separated and in byte order, or nothing for no folder.
file_names() {
  find "$1" -maxdepth 1 -type f -printf '%f\0' 2> /dev/null | LC_ALL=C sort -z
}

# Prints the name of each save in the state that the held copy lacks.
saves_not_held() {
  LC_ALL=C comm -z -23 <(file_names "$STATE_DIRECTORY/$SAVE_BLOBS_PATH") <(file_names "$HELD_SAVES_DIRECTORY")
}

# Hard-links each save in the state into the held copy, which the snapshot reads in place of the state's folder. The
# game drops a character's save two back, and a player can save twice while the other databases copy, so the state's
# folder may lose a save the copied index names before restic reads it. The held link keeps it. Saves never change
# once written, so a link is enough, and it takes no room. A link needs the stage on the state's filesystem.
hold_saves() {
  local saves_directory=$STATE_DIRECTORY/$SAVE_BLOBS_PATH listed_saves unheld_count
  install -d -m 700 "$HELD_SAVES_DIRECTORY"
  listed_saves=$(mktemp)
  saves_not_held > "$listed_saves"
  # a save dropped between the listing and its link fails that link, and the count below leaves it out
  (cd "$saves_directory" 2> /dev/null && xargs -0 -r ln -t "$HELD_SAVES_DIRECTORY" -- < "$listed_saves" 2> /dev/null) ||
    true
  # Only the listed saves count. The index was copied before the listing, so a save written since is not one it
  # names, and the next run holds it.
  unheld_count=$(LC_ALL=C comm -z -23 "$listed_saves" <(file_names "$HELD_SAVES_DIRECTORY") |
    LC_ALL=C comm -z -12 - <(file_names "$saves_directory") | tr -cd '\0' | wc -c)
  rm -f "$listed_saves"
  [ "$unheld_count" -eq 0 ] || fail "could not link $unheld_count saves into $HELD_SAVES_DIRECTORY: is it on the state's filesystem?"
}

# Unlinks each held save the state no longer has. The snapshot just taken holds it, and the game dropped it before
# now, so no later copy of the index names it.
release_saves() {
  [ -d "$HELD_SAVES_DIRECTORY" ] || return 0
  LC_ALL=C comm -z -13 <(file_names "$STATE_DIRECTORY/$SAVE_BLOBS_PATH") <(file_names "$HELD_SAVES_DIRECTORY") |
    (cd "$HELD_SAVES_DIRECTORY" && xargs -0 -r rm -f --)
}

# Brings each database's copy in the stage up to date with sqlite3_rsync, which writes only the pages that changed
# and leaves a whole copy of one moment while the services write. A plain file copy could catch half a write.
stage_databases() {
  install -d -m 700 "$WORK_DIRECTORY" "$STAGE_DIRECTORY" "$STAGE_DIRECTORY/state"
  local relative source replica error_file quick_check database_count=0 saves_held=no
  error_file=$(mktemp)
  while IFS= read -r -d '' relative; do
    if [ "$saves_held" = no ] && ! is_first_database "$relative"; then
      hold_saves
      saves_held=yes
    fi
    source=$STATE_DIRECTORY/$relative
    replica=$STAGE_DIRECTORY/state/$relative
    mkdir -p "$(dirname "$replica")"
    if ! "$TOOLS_DIRECTORY/sqlite3_rsync" "$source" "$replica" 2> "$error_file"; then
      # a relay room closed and took its database with it while the copy ran
      if [ ! -e "$source" ]; then
        rm -f "$replica" "$replica-wal" "$replica-shm"
        continue
      fi
      fail "could not copy $relative: $(cat "$error_file")"
    fi
    # The copy keeps the original's write-ahead log mode. Folding the log into the file leaves one file to keep.
    "$TOOLS_DIRECTORY/sqlite3" "$replica" 'PRAGMA wal_checkpoint(TRUNCATE)' > /dev/null
    quick_check=$("$TOOLS_DIRECTORY/sqlite3" -readonly "$replica" 'PRAGMA quick_check')
    [ "$quick_check" = ok ] || fail "the copy of $relative is damaged: $quick_check"
    database_count=$((database_count + 1))
  done < <(ordered_databases)
  if [ "$saves_held" = no ]; then hold_saves; fi
  rm -f "$error_file"
  # A wiped or new state must not turn into hours of empty snapshots that crowd out the good ones.
  [ "$database_count" -gt 0 ] || fail "no database under $STATE_DIRECTORY: nothing backed up"
  while IFS= read -r -d '' relative; do
    if [ ! -e "$STATE_DIRECTORY/$relative" ]; then
      rm -f "$STAGE_DIRECTORY/state/$relative" "$STAGE_DIRECTORY/state/$relative-wal" \
        "$STAGE_DIRECTORY/state/$relative-shm"
    fi
  done < <(find "$STAGE_DIRECTORY/state" -type f -name '*.sqlite' -printf '%P\0')
  find "$STAGE_DIRECTORY/state" -mindepth 1 -type d -empty -delete
  echo "copied $database_count databases from $STATE_DIRECTORY"
}

# Copies each of SIDE_DATABASES whole with SQLite's own backup, which a write during the copy cannot tear. Each copy
# sits under the stage at its own path, so a restore folder shows where it goes back.
stage_side_databases() {
  local database replica quick_check
  for database in "${SIDE_DATABASES[@]}"; do
    replica=$SIDE_STAGE_DIRECTORY$database
    rm -f "$replica"
    if [ ! -e "$database" ]; then continue; fi
    mkdir -p "$(dirname "$replica")"
    "$TOOLS_DIRECTORY/sqlite3" -readonly "$database" ".backup '$replica'"
    quick_check=$("$TOOLS_DIRECTORY/sqlite3" -readonly "$replica" 'PRAGMA quick_check')
    [ "$quick_check" = ok ] || fail "the copy of $database is damaged: $quick_check"
  done
}

# Tells the box's watch when a backup last reached the store, for the BackupLate alert.
write_success_metric() {
  [ -d "$TEXTFILE_DIRECTORY" ] || return 0
  local metric_file=$TEXTFILE_DIRECTORY/dfo_backup.prom
  {
    echo '# HELP dfo_backup_success_seconds When the game server last finished a backup into the store.'
    echo '# TYPE dfo_backup_success_seconds gauge'
    echo "dfo_backup_success_seconds $(date +%s)"
  } > "$metric_file.tmp"
  mv "$metric_file.tmp" "$metric_file"
}

# Takes one snapshot: the stage's database copies and held saves, the rest of the state as files, and the kept paths.
# The held saves keep their links from run to run, so each snapshot reads and sends only the new ones.
run_backup() {
  load_settings
  take_backup_lock
  stage_databases
  stage_side_databases
  local backup_paths=("$STAGE_DIRECTORY/state" "$STATE_DIRECTORY") tag_arguments=() path pattern tag
  for path in "${KEPT_PATHS[@]}" "${IDENTITY_PATHS[@]}" "${WATCH_PATHS[@]}" "$SIDE_STAGE_DIRECTORY"; do
    if [ -e "$path" ]; then backup_paths+=("$path"); fi
  done
  for pattern in "${KEPT_PATTERNS[@]}"; do
    # unquoted on purpose: the pattern expands to the files it names
    for path in $pattern; do
      if [ -e "$path" ]; then backup_paths+=("$path"); fi
    done
  done
  for tag in "$@"; do tag_arguments+=(--tag "$tag"); done
  restic backup --retry-lock 30m --cacert "$CONFIG_DIRECTORY/store.pem" --host "$BACKUP_HOST" \
    "${tag_arguments[@]}" --exclude "$STATE_DIRECTORY/**/*.sqlite" --exclude "$STATE_DIRECTORY/$SAVE_BLOBS_PATH" \
    --exclude '*.sqlite-wal' --exclude '*.sqlite-shm' --exclude '*.sqlite-journal' "${backup_paths[@]}"
  write_success_metric
  release_saves
}

install_sqlite_tools() {
  if [ -x "$TOOLS_DIRECTORY/sqlite3_rsync" ] && [ -x "$TOOLS_DIRECTORY/sqlite3" ]; then return 0; fi
  local download_directory downloaded_hash
  download_directory=$(mktemp -d)
  curl -fsSL -o "$download_directory/tools.zip" "$SQLITE_TOOLS_URL"
  downloaded_hash=$(openssl dgst -sha3-256 -r "$download_directory/tools.zip" | cut -d' ' -f1)
  [ "$downloaded_hash" = "$SQLITE_TOOLS_SHA3_256" ] || fail "$SQLITE_TOOLS_URL is not the file pinned here"
  unzip -q "$download_directory/tools.zip" -d "$download_directory/tools"
  install -d -m 755 "$TOOLS_DIRECTORY"
  install -m 755 "$download_directory/tools/sqlite3" "$download_directory/tools/sqlite3_rsync" "$TOOLS_DIRECTORY/"
  rm -rf "$download_directory"
  "$TOOLS_DIRECTORY/sqlite3_rsync" --version
}

# Installs this script as dfo-backup and its timer. A deploy runs it again, so a change here ships with the deploy.
install_units() {
  install_sqlite_tools
  install -m 755 "$(readlink -f "$0")" /usr/local/sbin/dfo-backup
  cat > /etc/systemd/system/dfo-backup.service <<'EOF'
[Unit]
Description=Daggerfall Online backup: the game server's state to the CI box's store
Wants=network-online.target
After=network-online.target

[Service]
Type=oneshot
ExecStart=/usr/local/sbin/dfo-backup run
Nice=19
IOSchedulingClass=best-effort
IOSchedulingPriority=7
EOF
  cat > /etc/systemd/system/dfo-backup.timer <<'EOF'
[Unit]
Description=Daggerfall Online backup, every 15 minutes

[Timer]
OnCalendar=*:0/15
RandomizedDelaySec=60
Persistent=true

[Install]
WantedBy=timers.target
EOF
  systemctl daemon-reload
  systemctl enable --now dfo-backup.timer > /dev/null 2>&1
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
    fail "the bundle on stdin is incomplete: pipe in the one backup-store.sh wrote"
  fi

  echo "== packages"
  apt-get update -qq
  DEBIAN_FRONTEND=noninteractive apt-get -y -qq install restic curl unzip openssl > /dev/null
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
BACKUP_HOST=$store_user
EOF
  )

  echo "== timer"
  install_units

  echo "== first backup"
  # a new box waiting for a restore has no state yet, and its first backup waits until it does
  if state_has_databases; then
    run_backup timer
  else
    echo "no state under $STATE_DIRECTORY yet: restore one, and the timer backs it up from then on"
  fi
  echo "== done: $(systemctl list-timers dfo-backup.timer --no-pager | sed -n 2p)"
}

deploy_backup() {
  local commit=${1:-}
  [[ $commit =~ ^[0-9a-f]{7,40}$ ]] || fail "deploy needs the commit being deployed"
  install_units
  run_backup predeploy "commit-$commit"
}

# The upkeep thins only the timer's snapshots and the deploys', so one under any other tag stays until removed by hand.
keep_backup() {
  local name=${1:-}
  [[ $name =~ ^[a-z0-9][a-z0-9-]{0,62}$ ]] || fail "keep needs a name of lowercase letters, digits and dashes"
  case "$name" in timer | predeploy) fail "$name is a tag the upkeep thins: choose another name" ;; esac
  run_backup kept "$name"
}

# Puts a snapshot's state in place of the box's, with the services stopped. The state it replaces is moved aside,
# not deleted. A new box has no keys yet, so it takes the snapshot's too; a box that has keys keeps its own.
restore_snapshot() {
  local snapshot=${1:-} restore_directory restored_state replaced_state database quick_check service
  [ -n "$snapshot" ] || fail "restore needs a snapshot: restic snapshots lists them"
  load_settings
  # a timer run during the swap would back up half of the old state or half of the new
  take_backup_lock
  restore_directory=$(mktemp -d "$WORK_DIRECTORY/restore.XXXXXX")
  restic restore "$snapshot" --host "$BACKUP_HOST" --cacert "$CONFIG_DIRECTORY/store.pem" \
    --target "$restore_directory"
  restored_state=$restore_directory$STATE_DIRECTORY
  [ -d "$restored_state" ] || fail "snapshot $snapshot holds no $STATE_DIRECTORY"
  # The stage's database copies and held saves go back where they came from, linked since the saves are gigabytes.
  # The stage's tree then goes, so no file left in the restore folder is one the game writes.
  cp -al --remove-destination "$restore_directory$STAGE_DIRECTORY/state/." "$restored_state/"
  rm -rf "${restore_directory:?}$STAGE_DIRECTORY/state"
  while IFS= read -r -d '' database; do
    quick_check=$("$TOOLS_DIRECTORY/sqlite3" -readonly "$database" 'PRAGMA quick_check')
    [ "$quick_check" = ok ] || fail "${database#"$restored_state"/} in snapshot $snapshot is damaged: $quick_check"
  done < <(find "$restored_state" -type f -name '*.sqlite' -print0)

  echo "== stopping the game"
  systemctl stop "${GAME_SERVICES[@]}" 2> /dev/null || true
  replaced_state=none
  if [ -e "$STATE_DIRECTORY" ]; then
    replaced_state=$STATE_DIRECTORY.before-restore-$(date -u +%Y%m%dT%H%M%SZ)
    mv "$STATE_DIRECTORY" "$replaced_state"
  fi
  mv "$restored_state" "$STATE_DIRECTORY"
  chown -R dfo:dfo "$STATE_DIRECTORY"
  if [ ! -e "$REALM_DIRECTORY/secrets" ]; then
    mv "$restore_directory$REALM_DIRECTORY/secrets" "$REALM_DIRECTORY/secrets"
    mv "$restore_directory$REALM_DIRECTORY/relay.conf" "$REALM_DIRECTORY/relay.conf"
    chown -R dfo:dfo "$REALM_DIRECTORY/secrets" "$REALM_DIRECTORY/relay.conf"
  fi

  echo "== starting the game"
  for service in "${GAME_SERVICES[@]}"; do
    if systemctl cat "$service" > /dev/null 2>&1; then systemctl start "$service"; fi
  done
  echo "restored $snapshot. The state it replaced: $replaced_state."
  echo "Caddy's and the watch's files from the snapshot are under $restore_directory."
}

# Sourced by a test, the script only defines its functions.
if [[ ${BASH_SOURCE[0]} != "$0" ]]; then return 0; fi
[ "$(id -u)" = 0 ] || fail "run it as root"
case "${1:-}" in
  install) install_client ;;
  run) run_backup timer ;;
  deploy) deploy_backup "${2:-}" ;;
  keep) keep_backup "${2:-}" ;;
  restore) restore_snapshot "${2:-}" ;;
  *)
    echo "usage: $0 install|run|deploy COMMIT|keep NAME|restore SNAPSHOT" >&2
    exit 2
    ;;
esac
