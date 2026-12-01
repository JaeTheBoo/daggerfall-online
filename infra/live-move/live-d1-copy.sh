#!/bin/bash
# Reads live's D1 database into the local copy with the read-only key. Run it again to carry on after a stop.
# REFRESH=table,table reads only those tables again, from their first row.
set -euo pipefail
# shellcheck source=infra/live-move/live-common.sh
. "$(dirname "${BASH_SOURCE[0]}")/live-common.sh"
read_key_file "$D1_KEY_FILE"
install -d -m 700 -o root -g root "$LIVE_D1_DIRECTORY"
exec node "$LIVE_MOVE_DIRECTORY/copyLiveDatabase.mjs" "$LIVE_DATABASE"
