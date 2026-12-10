# Shared by the live-move scripts: where the copies of live sit and how the read-only keys are read. Sourced only.
# shellcheck shell=bash
LIVE_MOVE_DIRECTORY=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
# Cloudflare's account that holds live, the one liveDatabase.mjs reads.
LIVE_ACCOUNT=a27adccb38c8e8b82fa32e5736274a94
# The owner makes both keys, read-only on live's side. They stay outside the checkout and the backups.
D1_KEY_FILE=/root/d1-read.env
R2_KEY_FILE=/root/r2-saves.env
LIVE_D1_DIRECTORY=/srv/dfo/live-d1
LIVE_DATABASE=$LIVE_D1_DIRECTORY/live.sqlite
LIVE_R2_DIRECTORY=/srv/dfo/live-r2
LIVE_SAVES=$LIVE_R2_DIRECTORY/daggerfall-saves
# The copy of the hub of Cloudflare's relay (hubExport.mjs), read through the door that relay is deployed with after the
# freeze. The relay it is read from is its workers.dev origin, given in LIVE_RELAY_ORIGIN when live-hub.sh runs.
LIVE_HUB_DIRECTORY=/srv/dfo/live-hub
LIVE_RELAY_ORIGIN=${LIVE_RELAY_ORIGIN:-}

fail() {
  echo "$*" >&2
  exit 1
}

# Exports the variables a key file sets: D1_READ_TOKEN, or R2_ACCESS_KEY_ID and R2_SECRET_ACCESS_KEY.
read_key_file() {
  [ -f "$1" ] || fail "no $1: the owner makes it"
  set -a
  # shellcheck source=/dev/null
  . "$1"
  set +a
}
