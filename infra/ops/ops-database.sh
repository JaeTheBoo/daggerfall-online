#!/bin/bash
# Writes the game server's databases for node_exporter's textfile collector, every INTERVAL_SECONDS. The sizes come
# from the files in the live state. The account store's free space and each table's rows and bytes come from the
# backup's copy, read once for each new copy: a reader on the live store would share its locks with the account
# service. ops-box.sh installs this as /usr/local/sbin/dfo-ops-database and runs it as dfo-ops-database.service.
#   dfo-ops-database          writes the files again and again
#   dfo-ops-database --once   writes them once and prints them
set -uo pipefail
TEXTFILE_DIRECTORY=/var/lib/prometheus/node-exporter
FILES_OUTPUT_FILE=$TEXTFILE_DIRECTORY/dfo_database.prom
CONTENTS_OUTPUT_FILE=$TEXTFILE_DIRECTORY/dfo_database_contents.prom
INTERVAL_SECONDS=60
# The folders of infra/backup/backup-client.sh: the state it backs up, its copy of that state, and its lock. The
# state is the realm's the box serves (infra/realm/realm.sh records it; a box with no record serves the beta).
REALM=$(cat /srv/dfo/realm 2>/dev/null || echo beta)
REALM_DIRECTORY=/srv/dfo/$REALM
STATE_DIRECTORY=$REALM_DIRECTORY/state
WORK_DIRECTORY=/var/lib/dfo-backup
STAGE_DIRECTORY=$WORK_DIRECTORY/stage
BACKUP_LOCK_FILE=$WORK_DIRECTORY/lock
# miniflare keeps the account service's D1 database here, named by a hash, beside its own metadata.sqlite.
ACCOUNT_STORE_DIRECTORY=$STATE_DIRECTORY/v3/d1/miniflare-D1DatabaseObject

# Prints the name the dashboards give a folder of databases. Each relay process keeps its own folders of rooms,
# characters and vault lines, and the same name adds them up.
store_name() {
  case $1 in
    miniflare-D1DatabaseObject) echo 'account store' ;;
    miniflare-R2BucketObject) echo 'saves index' ;;
    miniflare-CacheObject) echo 'cache' ;;
    daggerfall-accounts-AdmitGate) echo 'admit gate' ;;
    daggerfall-online-Room) echo 'relay rooms' ;;
    daggerfall-online-Character) echo 'relay characters' ;;
    daggerfall-online-VaultLine) echo 'relay vault lines' ;;
    *) echo "$1" ;;
  esac
}

# Prints a label value with its backslashes and double quotes escaped, as the text format asks.
escape_label() {
  local value=$1
  value=${value//\\/\\\\}
  printf '%s' "${value//\"/\\\"}"
}

# Prints the account store's database file, or nothing on a box without the game's state.
account_store() {
  find "$ACCOUNT_STORE_DIRECTORY" -maxdepth 1 -type f -name '*.sqlite' ! -name metadata.sqlite \
    -printf '%s\t%p\n' 2> /dev/null | sort -rn | head -n 1 | cut -f 2-
}

# Writes FILE whole from what FUNCTION prints. node_exporter reads only *.prom, and a rename is whole, so it never
# reads half a file. A function that fails leaves the file as it was.
publish() {
  local output_file=$1 next_file
  shift
  next_file=$(mktemp "$output_file.XXXXXX") || return 1
  if ! "$@" > "$next_file"; then
    rm -f "$next_file"
    return 1
  fi
  chmod 644 "$next_file"
  mv "$next_file" "$output_file"
}

write_stores() {
  local folder files bytes store
  local -A store_files=() store_bytes=()
  # A room's database can close between find's listing and its size: find then skips it.
  while IFS=$'\t' read -r folder files bytes; do
    store=$(store_name "$folder")
    store_files[$store]=$((${store_files[$store]:-0} + files))
    store_bytes[$store]=$((${store_bytes[$store]:-0} + bytes))
  done < <(find "$STATE_DIRECTORY" -type f \( -name '*.sqlite' -o -name '*.sqlite-wal' \) ! -name 'metadata.sqlite*' \
    -printf '%h\t%f\t%s\n' 2> /dev/null | awk -F '\t' '
      { folder = $1; sub(/.*\//, "", folder); bytes[folder] += $3; if ($2 ~ /\.sqlite$/) files[folder] += 1 }
      END { for (folder in bytes) printf "%s\t%d\t%.0f\n", folder, files[folder], bytes[folder] }')
  echo '# HELP dfo_database_store_files Databases in one store of the state, such as one for each open relay room.'
  echo '# TYPE dfo_database_store_files gauge'
  for store in "${!store_files[@]}"; do
    printf 'dfo_database_store_files{store="%s"} %s\n' "$(escape_label "$store")" "${store_files[$store]}"
  done
  echo '# HELP dfo_database_store_bytes Bytes on disk of one store of the state, its write-ahead logs included.'
  echo '# TYPE dfo_database_store_bytes gauge'
  for store in "${!store_bytes[@]}"; do
    printf 'dfo_database_store_bytes{store="%s"} %s\n' "$(escape_label "$store")" "${store_bytes[$store]}"
  done
}

write_account_store_file() {
  local store wal_bytes=0
  store=$(account_store)
  [ -n "$store" ] || return 0
  [ -f "$store-wal" ] && wal_bytes=$(stat -c %s "$store-wal")
  echo '# HELP dfo_database_size_bytes Bytes of the account store file, its free pages included.'
  echo '# TYPE dfo_database_size_bytes gauge'
  echo "dfo_database_size_bytes $(stat -c %s "$store")"
  echo '# HELP dfo_database_wal_bytes Bytes of the account store write-ahead log, not yet folded into the file.'
  echo '# TYPE dfo_database_wal_bytes gauge'
  echo "dfo_database_wal_bytes $wal_bytes"
  echo '# HELP dfo_database_modified_seconds When the account store or its log was last written.'
  echo '# TYPE dfo_database_modified_seconds gauge'
  echo "dfo_database_modified_seconds $(stat -c %Y "$store" "$store-wal" 2> /dev/null | sort -n | tail -n 1)"
}

write_files() {
  write_stores
  write_account_store_file
  echo '# HELP dfo_database_written_seconds When this file was last written, so a stalled writer shows.'
  echo '# TYPE dfo_database_written_seconds gauge'
  echo "dfo_database_written_seconds $(date +%s)"
}

# Prints the copy's free space, and each table's rows and bytes, its indexes apart. The backup's lock keeps the copy
# still, so SQLite may read it as a file that never changes: it takes no lock of its own and writes nothing beside it.
# The backup folds the copy's log into the file at the end of each copy.
read_copy() {
  local replica=$1 copy_modified started count_statements
  local copy="file:$replica?immutable=1"
  copy_modified=$(stat -c %Y "$replica") || return 1
  started=$(date +%s.%N)
  echo '# HELP dfo_database_free_bytes Bytes of free pages in the account store, which SQLite fills before it grows.'
  echo '# TYPE dfo_database_free_bytes gauge'
  sqlite3 -readonly -batch "$copy" "SELECT 'dfo_database_free_bytes ' ||
    ((SELECT freelist_count FROM pragma_freelist_count) * (SELECT page_size FROM pragma_page_size))" || return 1
  echo '# HELP dfo_database_table_bytes Bytes of one table of the account store, its rows or its indexes.'
  echo '# TYPE dfo_database_table_bytes gauge'
  sqlite3 -readonly -batch -separator $'\t' "$copy" "SELECT schema.tbl_name,
      CASE schema.type WHEN 'table' THEN 'rows' ELSE 'indexes' END, sum(stat.pgsize)
    FROM dbstat AS stat JOIN sqlite_schema AS schema ON schema.name = stat.name
    WHERE stat.aggregate = TRUE GROUP BY 1, 2 ORDER BY 1, 2" |
    awk -F '\t' '{ gsub(/\\/, "\\\\", $1); gsub(/"/, "\\\"", $1)
      printf "dfo_database_table_bytes{table=\"%s\",part=\"%s\"} %s\n", $1, $2, $3 }'
  [ "${PIPESTATUS[0]}" = 0 ] || return 1
  # One statement for each table, not one compound statement: SQLite allows 500 parts to a compound one.
  count_statements=$(sqlite3 -readonly -batch "$copy" "SELECT printf('SELECT %Q, count(*) FROM \"%w\";', name, name)
    FROM sqlite_schema WHERE type = 'table' AND substr(name, 1, 7) != 'sqlite_'
      AND sql NOT LIKE 'CREATE VIRTUAL TABLE%' ORDER BY name") || return 1
  echo '# HELP dfo_database_table_rows Rows in one table of the account store.'
  echo '# TYPE dfo_database_table_rows gauge'
  sqlite3 -readonly -batch -separator $'\t' "$copy" "$count_statements" |
    awk -F '\t' '{ gsub(/\\/, "\\\\", $1); gsub(/"/, "\\\"", $1)
      printf "dfo_database_table_rows{table=\"%s\"} %s\n", $1, $2 }'
  [ "${PIPESTATUS[0]}" = 0 ] || return 1
  echo '# HELP dfo_database_contents_as_of_seconds When the backup copy that the table figures come from last changed.'
  echo '# TYPE dfo_database_contents_as_of_seconds gauge'
  echo "dfo_database_contents_as_of_seconds $copy_modified"
  echo '# HELP dfo_database_contents_read_seconds How long reading the table figures from the copy took.'
  echo '# TYPE dfo_database_contents_read_seconds gauge'
  awk -v started="$started" -v ended="$(date +%s.%N)" \
    'BEGIN { printf "dfo_database_contents_read_seconds %.3f\n", ended - started }'
}

# Reads the copy again once the backup has changed it. A box with no backup has no figures from inside the store. A
# backup that runs now holds the lock, and the copy is read on a later round.
write_contents() {
  local store replica backup_lock status=0
  store=$(account_store)
  replica=$STAGE_DIRECTORY/state/${store#"$STATE_DIRECTORY"/}
  if [ -z "$store" ] || [ ! -f "$replica" ] || [ ! -f "$BACKUP_LOCK_FILE" ]; then
    rm -f "$CONTENTS_OUTPUT_FILE"
    return 0
  fi
  if [ -f "$CONTENTS_OUTPUT_FILE" ] &&
    grep -qx "dfo_database_contents_as_of_seconds $(stat -c %Y "$replica")" "$CONTENTS_OUTPUT_FILE"; then
    return 0
  fi
  exec {backup_lock}< "$BACKUP_LOCK_FILE"
  if flock -n "$backup_lock"; then
    publish "$CONTENTS_OUTPUT_FILE" read_copy "$replica" || status=1
  fi
  exec {backup_lock}<&-
  return "$status"
}

write_once() {
  local status=0
  publish "$FILES_OUTPUT_FILE" write_files || status=1
  write_contents || status=1
  return "$status"
}

if [[ ${BASH_SOURCE[0]} != "$0" ]]; then return 0; fi

mkdir -p "$TEXTFILE_DIRECTORY"
if [ "${1:-}" = --once ]; then
  write_once
  status=$?
  cat "$FILES_OUTPUT_FILE" "$CONTENTS_OUTPUT_FILE" 2> /dev/null
  exit "$status"
fi
while true; do
  # A box that now serves another realm starts again, to read that realm's folder.
  [ "$(cat /srv/dfo/realm 2>/dev/null || echo beta)" = "$REALM" ] || exec "$0" "$@"
  write_once || echo "could not write the database figures to $TEXTFILE_DIRECTORY"
  sleep "$INTERVAL_SECONDS"
done
