#!/bin/bash
# Copies live's save bucket into a root-only folder, read-only on live's side. Run it again to fetch only what
# changed since the last run.
set -euo pipefail
# shellcheck source=infra/live-move/live-common.sh
. "$(dirname "${BASH_SOURCE[0]}")/live-common.sh"
install -d -m 700 -o root -g root "$LIVE_R2_DIRECTORY" "$LIVE_SAVES"
"$LIVE_MOVE_DIRECTORY/live-rclone.sh" copy live:daggerfall-saves "$LIVE_SAVES" --fast-list --transfers 32 \
  --checkers 32 --log-level INFO --stats 1m --stats-one-line --log-file "$LIVE_R2_DIRECTORY/copy.log"
date -u +%FT%TZ > "$LIVE_R2_DIRECTORY/copied"
