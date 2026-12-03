#!/bin/bash
# Puts the copies of live's database and bucket into the game server on this box: keeps the state it replaces, stops
# the game, loads both copies and starts the game again. The account service runs the box's own migrations as it
# starts.
set -euo pipefail
# shellcheck source=infra/live-move/live-common.sh
. "$(dirname "${BASH_SOURCE[0]}")/live-common.sh"
APP_DIRECTORY=$(cd "$LIVE_MOVE_DIRECTORY/../.." && pwd)
# The realm the box serves (infra/realm/realm.sh; a box with no record serves the beta) takes the copy into its state.
REALM=$(cat /srv/dfo/realm 2>/dev/null || echo beta)
STATE_DIRECTORY=/srv/dfo/$REALM/state
GAME_UNIT=dfo-$REALM
ACCOUNT_HEALTH=http://127.0.0.1:8801/v1/health

[ -f "$LIVE_DATABASE.done" ] || fail "the database copy has not finished: run live-d1-copy.sh"
[ -f "$LIVE_R2_DIRECTORY/finished" ] || fail "the last pass has not run: run live-finish.sh"
[ "$LIVE_R2_DIRECTORY/finished" -nt "$LIVE_DATABASE.done" ] ||
  fail "the database was read again after the last pass: run live-finish.sh"
# The hub of Cloudflare's relay holds what no database does (live-hub.sh). HUB_COPY=skip swaps without it, and only the
# Abyss Dungeons' slots go in, read off the database.
[ -f "$LIVE_HUB_DIRECTORY/hub.done" ] || [ "${HUB_COPY:-}" = skip ] ||
  fail "no copy of the hub: run live-hub.sh after the export door is on Cloudflare's relay, or HUB_COPY=skip"
wrangler_entry=$(cd "$APP_DIRECTORY/server" && node -p "require.resolve('wrangler')")

# Kept before anything stops, as a deploy's is: a box that cannot keep it stays up.
if [ -f /etc/dfo-backup/client.env ]; then
  bash "$APP_DIRECTORY/infra/backup/backup-client.sh" keep before-live-swap
else
  kept_state=/root/predeploy/state-before-live-swap-$(date -u +%Y%m%dT%H%M%SZ).tgz
  install -d -m 700 /root/predeploy
  tar -C "$(dirname "$STATE_DIRECTORY")" -czf "$kept_state" state
  echo "the state as it was: $kept_state"
fi

echo "stopping the $REALM realm's game"
systemctl stop $GAME_UNIT-relay.target $GAME_UNIT-gs $GAME_UNIT-accounts
node "$LIVE_MOVE_DIRECTORY/loadLiveCopy.mjs" "$LIVE_DATABASE" "$LIVE_SAVES" "$STATE_DIRECTORY" "$wrangler_entry"
chown -R dfo:dfo "$STATE_DIRECTORY"

echo "starting the account service (its migrations run first)"
systemctl start $GAME_UNIT-accounts
for _ in $(seq 1 300); do
  if curl -fsS -m 5 "$ACCOUNT_HEALTH" > /dev/null; then break; fi
  sleep 2
done
if ! curl -fsS -m 5 "$ACCOUNT_HEALTH" > /dev/null; then
  journalctl -u $GAME_UNIT-accounts -n 40 --no-pager
  fail "the account service did not come up"
fi
systemctl start $GAME_UNIT-gs $GAME_UNIT-relay.target
echo "carrying live's hub into the $REALM relay's"
# A hub that serves accounts already is refused; HUB_FORCE=1 writes over it.
node "$LIVE_MOVE_DIRECTORY/hubImport.mjs" "$LIVE_HUB_DIRECTORY" "$LIVE_DATABASE" "/srv/dfo/$REALM/secrets/relay.env" ${HUB_FORCE:+--force}
# The hub reads what it holds once it wakes, so it starts again before any player comes.
systemctl restart $GAME_UNIT-relay.target
sleep 5
systemctl is-active $GAME_UNIT-accounts $GAME_UNIT-gs $GAME_UNIT-relay.target
