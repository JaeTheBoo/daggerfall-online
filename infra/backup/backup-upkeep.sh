#!/bin/bash
# The upkeep of the game server's backups on the CI box, run by its timers as the store's own user.
#   daily        forgets old snapshots, reads a tenth of the stored data back, and restores the newest snapshot's
#                databases: each must be whole, and each character's current save must be in that same snapshot
#   weekly       prunes the data that only forgotten snapshots held, and restores the whole newest snapshot
#                Each kind first removes the locks that dead restic runs left in the store.
#   stamp KIND   run as root after a run works: tells the box's watch when that kind last worked
# A backup nobody has restored is only a hope.
set -euo pipefail
TEXTFILE_DIRECTORY=/var/lib/prometheus/node-exporter
# Where the saves lie under a realm's state folder, which backup-client.sh backs up at /srv/dfo/<realm>/state.
SAVE_BLOBS_PATH=v3/r2/daggerfall-saves/blobs
# The client's held copy of the saves, which a snapshot takes in place of the state's own folder. Older snapshots have
# them in the state's folder, so the check reads both.
HELD_SAVES_DIRECTORY=/var/lib/dfo-backup/stage/state/$SAVE_BLOBS_PATH
# The 15-minute snapshots: all of the last day, then one an hour for two days, a day for a month, a week for three
# months and a month for a year. The last ten taken before a deploy. Any other tag stays until removed by hand.
TIMER_KEEP=(--keep-within 1d --keep-hourly 48 --keep-daily 30 --keep-weekly 12 --keep-monthly 12)
PREDEPLOY_KEEP=(--keep-last 10)
restore_directory=

fail() {
  echo "$*" >&2
  exit 1
}

require_repository() {
  : "${RESTIC_REPOSITORY:?set RESTIC_REPOSITORY}"
  : "${RESTIC_PASSWORD_FILE:?set RESTIC_PASSWORD_FILE}"
  restore_directory=$(mktemp -d)
  trap 'rm -rf "$restore_directory"' EXIT
}

# Prints the id of the newest snapshot the timer took. A snapshot taken by hand must not stand in for them.
newest_timer_snapshot() {
  restic snapshots --retry-lock 30m --tag timer --json | jq -r 'sort_by(.time) | last | .id // empty'
}

# Prints the realm's state folder a snapshot holds, read from its own paths, so the check follows a box that changes
# realm. Prints nothing for a snapshot that holds none.
snapshot_state_directory() { # snapshot
  restic snapshots --retry-lock 30m --json "$1" | jq -r '.[0].paths[] | select(test("^/srv/dfo/[a-z]+/state$"))' | head -n 1
}

# Prints the name of each file a snapshot holds directly in any of the folders, sorted, each once.
stored_file_names() { # snapshot, folder...
  local snapshot=$1 folder
  shift
  for folder in "$@"; do
    restic ls --retry-lock 30m "$snapshot" "$folder" | sed -n "s|^$folder/||p"
  done | sort -u
}

# Fails unless every current save the account database names is in the snapshot: the database's row names a key, the
# saves' index names the key's file, and the file must be stored. A name missing from the index is the game's own
# loss, not the backup's, so it is counted and not failed.
check_saves() { # snapshot, account database, saves index
  local snapshot=$1 account_database=$2 saves_index=$3 named_count missing_count unindexed_count state_directory
  state_directory=$(snapshot_state_directory "$snapshot")
  [ -n "$state_directory" ] || fail "snapshot $snapshot holds no realm's state folder"
  sqlite3 -readonly "$account_database" "ATTACH '$saves_index' AS saves;
    SELECT DISTINCT objects.blob_id FROM realm_characters AS characters
    JOIN saves._mf_objects AS objects ON objects.key = characters.obj;" | sort > "$restore_directory/named-saves"
  stored_file_names "$snapshot" "$HELD_SAVES_DIRECTORY" "$state_directory/$SAVE_BLOBS_PATH" \
    > "$restore_directory/stored-saves"
  named_count=$(wc -l < "$restore_directory/named-saves")
  missing_count=$(comm -23 "$restore_directory/named-saves" "$restore_directory/stored-saves" | wc -l)
  unindexed_count=$(sqlite3 -readonly "$account_database" "ATTACH '$saves_index' AS saves;
    SELECT count(*) FROM realm_characters
    WHERE obj IS NOT NULL AND obj <> '' AND obj NOT IN (SELECT key FROM saves._mf_objects);")
  echo "$named_count current saves named, $missing_count of them not stored, $unindexed_count never in the index"
  [ "$named_count" -gt 0 ] || fail "the account database in snapshot $snapshot names no save"
  [ "$missing_count" -eq 0 ] || fail "snapshot $snapshot lacks $missing_count saves its own database names"
}

# A restic that is killed leaves its lock in the store, and forget, check and prune each wait for every lock to go.
# unlock removes only a lock nobody has renewed for 30 minutes. A running restic renews its own every 5, so a backup
# in progress keeps its lock.
remove_dead_locks() {
  echo "== remove dead locks"
  restic unlock
}

daily_upkeep() {
  require_repository
  remove_dead_locks
  echo "== forget"
  restic forget --retry-lock 30m --group-by host --tag timer "${TIMER_KEEP[@]}"
  restic forget --retry-lock 30m --group-by host --tag predeploy "${PREDEPLOY_KEEP[@]}"

  echo "== read back"
  restic check --retry-lock 30m --read-data-subset 10%

  echo "== restore the newest snapshot's databases"
  local snapshot database integrity tables account_database='' saves_index='' database_count=0
  snapshot=$(newest_timer_snapshot)
  [ -n "$snapshot" ] || fail "the store holds no snapshot the timer took"
  restic restore --retry-lock 30m "$snapshot" --target "$restore_directory" --include '*.sqlite' > /dev/null
  while IFS= read -r -d '' database; do
    integrity=$(sqlite3 -readonly "$database" 'PRAGMA integrity_check')
    [ "$integrity" = ok ] || fail "damaged in snapshot $snapshot: ${database#"$restore_directory"} ($integrity)"
    tables=$(sqlite3 -readonly "$database" "SELECT name FROM sqlite_master
      WHERE type = 'table' AND name IN ('realm_characters', '_mf_objects')")
    case "$tables" in *realm_characters*) account_database=$database ;; esac
    case "$tables" in *_mf_objects*) saves_index=$database ;; esac
    database_count=$((database_count + 1))
  done < <(find "$restore_directory" -type f -name '*.sqlite' -print0)
  [ -n "$account_database" ] || fail "snapshot $snapshot holds no account database"
  [ -n "$saves_index" ] || fail "snapshot $snapshot holds no index of the saves"
  echo "snapshot $snapshot: $database_count databases, each whole"
  check_saves "$snapshot" "$account_database" "$saves_index"
}

weekly_upkeep() {
  require_repository
  remove_dead_locks
  echo "== prune"
  restic prune --retry-lock 30m

  echo "== restore the whole newest snapshot"
  local snapshot restored_files
  snapshot=$(newest_timer_snapshot)
  [ -n "$snapshot" ] || fail "the store holds no snapshot the timer took"
  restic restore --retry-lock 30m "$snapshot" --target "$restore_directory" --verify
  restored_files=$(find "$restore_directory" -type f | wc -l)
  echo "snapshot $snapshot restores whole: $restored_files files, each read back"
}

stamp_success() {
  local kind=${1:-} metric_file
  case "$kind" in daily | weekly) ;; *) fail "stamp daily or stamp weekly" ;; esac
  [ -d "$TEXTFILE_DIRECTORY" ] || return 0
  metric_file=$TEXTFILE_DIRECTORY/dfo_backup_upkeep_$kind.prom
  {
    echo '# HELP dfo_backup_upkeep_success_seconds When the backup store last finished an upkeep of this kind.'
    echo '# TYPE dfo_backup_upkeep_success_seconds gauge'
    echo "dfo_backup_upkeep_success_seconds{kind=\"$kind\"} $(date +%s)"
  } > "$metric_file.tmp"
  mv "$metric_file.tmp" "$metric_file"
}

# Sourced by a test, the script only defines its functions.
if [[ ${BASH_SOURCE[0]} != "$0" ]]; then return 0; fi
case "${1:-}" in
  daily) daily_upkeep ;;
  weekly) weekly_upkeep ;;
  stamp) stamp_success "${2:-}" ;;
  *)
    echo "usage: $0 daily|weekly|stamp KIND" >&2
    exit 2
    ;;
esac
