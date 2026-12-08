#!/bin/bash
# Reads the hub of Cloudflare's relay into this box's copy (hubExport.mjs): friend lists, parties, the rewards it holds
# for players who were away, the Abyss Dungeons' slots, the staff events and the relay's settings. Run it after the
# freeze, once Cloudflare's relay runs the export door (the branch feature/cloudflare-hub-export), and before the swap.
# Run it again to read the whole hub again.
set -euo pipefail
# shellcheck source=infra/live-move/live-common.sh
. "$(dirname "${BASH_SOURCE[0]}")/live-common.sh"
[ -n "$LIVE_RELAY_ORIGIN" ] || fail "set LIVE_RELAY_ORIGIN: the origin of Cloudflare's relay, https://<name>.<account>.workers.dev"
install -d -m 700 "$LIVE_HUB_DIRECTORY"
rm -f "$LIVE_HUB_DIRECTORY/hub.done"
node "$LIVE_MOVE_DIRECTORY/hubExport.mjs" "$LIVE_RELAY_ORIGIN" "$LIVE_HUB_DIRECTORY"
