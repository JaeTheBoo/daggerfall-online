#!/bin/bash
# The daily upkeep of the game server's backups on the CI box, run by dfo-backup-upkeep.timer as the store's own user.
# It thins old snapshots, reads a tenth of the stored data back to catch damage on disk, and restores the newest
# snapshot to prove that every database in it opens whole. A backup nobody has restored is only a hope.
# RESTIC_REPOSITORY and RESTIC_PASSWORD_FILE come from the service (ci-box.sh writes them).
set -euo pipefail
: "${RESTIC_REPOSITORY:?set RESTIC_REPOSITORY}"
: "${RESTIC_PASSWORD_FILE:?set RESTIC_PASSWORD_FILE}"

echo "== thin"
restic forget --retry-lock 30m --keep-hourly 48 --keep-daily 30 --keep-weekly 12 --keep-monthly 12 --prune

echo "== read back"
restic check --retry-lock 30m --read-data-subset 10%

echo "== restore the newest"
restore_directory=$(mktemp -d)
trap 'rm -rf "$restore_directory"' EXIT
# only the timer's own backups: a snapshot taken by hand for something else must not stand in for them
restic restore latest --tag hourly --target "$restore_directory" >/dev/null
database_count=0
while IFS= read -r -d '' database; do
  integrity=$(sqlite3 -readonly "$database" 'PRAGMA integrity_check')
  if [ "$integrity" != ok ]; then
    echo "damaged in the newest snapshot: ${database#"$restore_directory"} ($integrity)"
    exit 1
  fi
  database_count=$((database_count + 1))
done < <(find "$restore_directory" -type f -name '*.sqlite' -print0)
if [ "$database_count" -eq 0 ]; then
  echo "the newest snapshot holds no database"
  exit 1
fi
echo "the newest snapshot restores: $database_count databases, each whole"
