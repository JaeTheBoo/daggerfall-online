#!/bin/bash
# The last pass before the swap. Saves new or changed since the bucket's copy come first. Then the tables whose rows
# name saves are read again, and each save they name that the copy lacks is fetched at once, before live drops it: a
# playing character's older saves go within minutes. Last, characters still short of their save are settled.
set -euo pipefail
# shellcheck source=infra/live-move/live-common.sh
. "$(dirname "${BASH_SOURCE[0]}")/live-common.sh"
[ -f "$LIVE_DATABASE.done" ] || fail "the database copy has not finished: run live-d1-copy.sh"
MISSING_LIST=$LIVE_R2_DIRECTORY/missing.txt
MISSING_LOG=$LIVE_R2_DIRECTORY/missing.log

rclone_live() {
  "$LIVE_MOVE_DIRECTORY/live-rclone.sh" "$@" 2>&1 | tail -3 || true
}

list_missing() {
  node "$LIVE_MOVE_DIRECTORY/listMissingSaves.mjs" "$LIVE_DATABASE" "$LIVE_SAVES" > "$MISSING_LIST" 2> "$MISSING_LOG"
}

echo "bucket: new and changed saves"
install -d -m 700 -o root -g root "$LIVE_R2_DIRECTORY" "$LIVE_SAVES"
rclone_live copy live:daggerfall-saves "$LIVE_SAVES" --fast-list --transfers 32 --checkers 32 --log-level ERROR
list_missing
tables_naming_saves=$(grep -o -E '^[a-z0-9_]+\.[a-z0-9_]+: [0-9]+ keys' "$MISSING_LOG" | cut -d. -f1 | sort -u |
  paste -sd, -)
echo "tables that name saves: $tables_naming_saves"
for pass in 1 2; do
  echo "database: those tables read again (pass $pass)"
  REFRESH="$tables_naming_saves" bash "$LIVE_MOVE_DIRECTORY/live-d1-copy.sh" 2>&1 | grep -E '^20[0-9-]+T' | tail -4
  list_missing
  missing_count=$(wc -l < "$MISSING_LIST")
  echo "saves named but not copied: $missing_count"
  if [ "$missing_count" -eq 0 ]; then break; fi
  rclone_live copy live:daggerfall-saves "$LIVE_SAVES" --files-from "$MISSING_LIST" --transfers 32 --log-level ERROR
done

echo "characters still short of their save"
read_key_file "$D1_KEY_FILE"
node "$LIVE_MOVE_DIRECTORY/settleLiveCopy.mjs" "$LIVE_DATABASE" "$LIVE_SAVES" 2>&1 | grep -E '^20[0-9-]+T'
list_missing
grep -v -E 'ExperimentalWarning|trace-warnings' "$MISSING_LOG" | tail -1
date -u +%FT%TZ > "$LIVE_R2_DIRECTORY/finished"
