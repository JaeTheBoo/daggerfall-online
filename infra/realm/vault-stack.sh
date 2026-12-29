#!/bin/bash
# A realm's account service on the VPS (REALM, realm.sh): sign-in, the database, the saves, the vault and the crons.
# The dedicated box reaches it over the line (box-link.sh) at 10.66.0.2:8787, and it reaches the box's relay at
# 10.66.0.1:8400.
# Its keys come from the dedicated box, never minted here: the relay and game server hold their public halves.
# Safe to run again: keys and data stay.
set -euo pipefail
APP=/srv/dfo/app
# shellcheck source=infra/realm/realm.sh
. "$APP/infra/realm/realm.sh"
ACCOUNT_PROCS=${ACCOUNT_PROCS:-8}
LINK_SELF=${LINK_SELF:-10.66.0.2}
RELAY_AT=${RELAY_AT:-10.66.0.1:8400}
# The homes' door: refuse refuses what goes around a character's home, measure logs it (src/net/realm/vaultWire.js).
HOME_DOOR=${HOME_DOOR:-refuse}
# The realm's sign-in (realmConfigs.mjs SIGN_IN_MODES). Live is on: Discord beside the password. The beta is only:
# Discord is the one way in, and on lets a guest in beside it, for the hours of a load test, whose bots are guests, on
# the owner's word alone. It is never kept: a run that does not name it takes the realm's own again.
DISCORD_LOGIN=${DISCORD_LOGIN:-$([ "$REALM" = live ] && echo on || echo only)}
# The own mode, the relay's OWN_MODE on the box (realm-stack.sh): the service reads the skills' mode from it as the homes
# do (server-account/src/renownServed.js), so the deploy names it to both. page when unnamed, as the box's.
OWN_MODE=${OWN_MODE:-page}
# The beta's own developers: handles the beta's accounts hold, in lower case, named on the owner's word alone
# (realmConfigs.mjs betaDevelopersOf). No live name is staff here. A named list is kept for later runs; none clears it.
BETA_DEVELOPERS=${BETA_DEVELOPERS:-}
DEVELOPERS_KEPT=$REALM_DIR/state/beta-developers
if [ -n "$BETA_DEVELOPERS" ]; then
  mkdir -p "$REALM_DIR/state"
  printf '%s\n' "$BETA_DEVELOPERS" > "$DEVELOPERS_KEPT"
elif [ -f "$DEVELOPERS_KEPT" ]; then
  BETA_DEVELOPERS=$(head -n 1 "$DEVELOPERS_KEPT")
fi
# The world events' kills, the relay's EVENT_KILLS on the box (realm-stack.sh): at server the service pays a Resonant
# Maul only on the relay's proof of the strike (server-account/src/seasonClaim.js). One name in the deploy sets both
# and both keep it, so the service never asks for a proof the relay does not sign. page when never named.
EVENT_KILLS=${EVENT_KILLS:-}
case "$EVENT_KILLS" in '' | page | log | server) ;; *) echo "EVENT_KILLS is page, log or server, not $EVENT_KILLS"; exit 1 ;; esac
EVENT_KILLS_KEPT=$REALM_DIR/state/event-kills
if [ -n "$EVENT_KILLS" ]; then
  mkdir -p "$REALM_DIR/state"
  printf '%s
' "$EVENT_KILLS" > "$EVENT_KILLS_KEPT"
elif [ -f "$EVENT_KILLS_KEPT" ]; then
  EVENT_KILLS=$(head -n 1 "$EVENT_KILLS_KEPT")
fi
EVENT_KILLS=${EVENT_KILLS:-page}
# How the service runs. node: plain Node over one database file in $REALM_DIR/data (infra/accounts/node), taken over from
# the old runtime's state the first time. workerd: Cloudflare's runtime over that state, which is left as it was at
# the take-over, so it is only the way back.
ACCOUNT_HOST=${ACCOUNT_HOST:-node}
case "$ACCOUNT_HOST" in
  workerd) RUNNER=infra/accounts/run.mjs; RUNS="a store and $ACCOUNT_PROCS workers" ;;
  node) RUNNER=infra/accounts/node/serve.mjs; RUNS="$ACCOUNT_PROCS processes of Node on one database" ;;
  *) echo "ACCOUNT_HOST=$ACCOUNT_HOST: workerd or node"; exit 1 ;;
esac

[ -f "$REALM_DIR/secrets/account.env" ] || { echo "no $REALM_DIR/secrets/account.env: move it from the dedicated box first"; exit 1; }
grep -q '^VAULT_KEY=.' "$REALM_DIR/secrets/account.env" || { echo "account.env has no VAULT_KEY: the relay's homes could not reach the vault"; exit 1; }
grep -q '^GS_GRANT_PUBLIC_KEY=.' "$REALM_DIR/secrets/account.env" || echo "account.env has no GS_GRANT_PUBLIC_KEY: no grant is recorded until grant-key.sh brings it"
# The VPS serves this realm from now on, and a run that names none keeps it.
printf '%s\n' "$REALM" > "$REALM_RECORD"
# The laws the service reads beside the relay's homes, named in the deploy for both: what a home took in unproved
# (src/net/realm/handOverLaw.js) and who sends a boss's lost spoils (server-account/src/lostSpoils.js). A named one is
# written into the service's own file, whose names stand over its config's, and stays for later runs. STAFF_METRICS is
# the staff's measure (server-account/src/staffMetrics.js): on, the service keeps what the servers tell and serves it
# to its admins. The deploy names it to the box's stack too, so the tellers and the keeper turn on together.
LAWS="HANDOVER off|log|on
LOST_SPOILS page|home
STAFF_METRICS off|on"
while read -r name takes; do
  said=${!name:-}
  [[ -z "$said" || "$said" =~ ^($takes)$ ]] || { echo "$name is $takes, not $said"; exit 1; }
  if [ -n "$said" ]; then
    sed -i "/^$name=/d" "$REALM_DIR/secrets/account.env"
    printf '%s=%s\n' "$name" "$said" >> "$REALM_DIR/secrets/account.env"
  fi
done <<< "$LAWS"

echo "== the app and its config"
chown -R dfo:dfo "$APP" "$REALM_DIR"
chmod 700 "$REALM_DIR/secrets"
chmod 600 "$REALM_DIR/secrets/"*
sudo -u dfo -H env REALM="$REALM" REALM_DIR="$REALM_DIR" HOME_DOOR="$HOME_DOOR" BETA_DEVELOPERS="$BETA_DEVELOPERS" DISCORD_LOGIN="$DISCORD_LOGIN" OWN_MODE="$OWN_MODE" EVENT_KILLS="$EVENT_KILLS" bash -euo pipefail <<'AS_DFO'
cd /srv/dfo/app
mkdir -p "$REALM_DIR/state" "$REALM_DIR/run"
# server/'s install holds the wrangler, miniflare and workerd the service runs on; the root's has nothing it needs.
lock=$(sha256sum server/package-lock.json | cut -c1-16)
if [ "$(cat server/node_modules/.dfo-lock 2>/dev/null)" != "$lock" ]; then
  (cd server && npm ci --no-audit --no-fund --loglevel=error)
  echo "$lock" > server/node_modules/.dfo-lock
fi
node infra/realm/realmConfigs.mjs
AS_DFO

if [ "$ACCOUNT_HOST" = node ] && [ ! -f "$REALM_DIR/data/game.sqlite" ] && [ -d "$REALM_DIR/state/v3/d1" ]; then
  echo "== taking the data over"
  systemctl stop $REALM_UNIT-accounts 2>/dev/null || true
  sudo -u dfo -H node "$APP/infra/accounts/node/takeOver.mjs" --state "$REALM_DIR/state" --data "$REALM_DIR/data"
fi

echo "== the service"
cat > /etc/systemd/system/$REALM_UNIT-accounts.service <<EOF
[Unit]
Description=Daggerfall Online $REALM: the account service, $RUNS
After=network-online.target wg-quick@wg0.service
Wants=network-online.target wg-quick@wg0.service

[Service]
User=dfo
WorkingDirectory=$APP
Environment=WRANGLER_SEND_METRICS=false
Environment=NODE_ENV=production
Environment=ACCOUNT_PROCS=$ACCOUNT_PROCS
Environment=ACCOUNT_CONFIG=server-account/$REALM_CONFIG
Environment=ACCOUNT_STATE=$REALM_DIR/state
Environment=ACCOUNT_DATA=$REALM_DIR/data
Environment=ACCOUNT_RUN_DIR=$REALM_DIR/run/accounts
Environment=ACCOUNT_ENV_FILE=$REALM_DIR/secrets/account.env
Environment=ACCOUNTS_RELAY_URL=http://$RELAY_AT
Environment=ACCOUNT_MIGRATE=on
ExecStart=/usr/local/bin/node $RUNNER
KillMode=control-group
TimeoutStopSec=20
Restart=always
RestartSec=3
LimitNOFILE=200000
MemoryMax=$ACCOUNTS_MEMORY_MAX

[Install]
WantedBy=multi-user.target
EOF
systemctl daemon-reload
systemctl enable $REALM_UNIT-accounts >/dev/null 2>&1
systemctl restart $REALM_UNIT-accounts

echo "== caddy"
# Each part of the VPS writes its own site. The page's came first, as the whole Caddyfile, so it moves to its own.
mkdir -p /etc/caddy/sites
if ! grep -qx 'import sites/\*.caddy' /etc/caddy/Caddyfile 2>/dev/null; then
  [ -f /etc/caddy/sites/page.caddy ] || [ ! -s /etc/caddy/Caddyfile ] || cp /etc/caddy/Caddyfile /etc/caddy/sites/page.caddy
  echo 'import sites/*.caddy' > /etc/caddy/Caddyfile
fi
ACCOUNTS=""
for i in $(seq 1 "$ACCOUNT_PROCS"); do ACCOUNTS+=" 127.0.0.1:$((8800 + i))"; done
# The box's Caddy sets CF-Connecting-IP for every request it sends, and only the box can reach this address.
cat > /etc/caddy/sites/vault.caddy <<EOF
http://:8787 {
	bind $LINK_SELF
	reverse_proxy$ACCOUNTS {
		lb_policy least_conn
		lb_try_duration 5s
		fail_duration 10s
		health_uri /v1/health
		health_interval 5s
	}
}
EOF
caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile 2>&1 | tail -1
systemctl reload caddy

echo "== waiting for the service"
for i in $(seq 1 90); do
  a=$(curl -s -o /dev/null -m 2 -w '%{http_code}' "http://$LINK_SELF:8787/v1/health" || true)
  [ "$a" = 200 ] && break
  sleep 2
done
up=0
for i in $(seq 1 "$ACCOUNT_PROCS"); do
  [ "$(curl -s -o /dev/null -m 2 -w '%{http_code}' "http://127.0.0.1:$((8800 + i))/v1/health" || true)" = 200 ] && up=$((up + 1))
done
r=$(curl -s -o /dev/null -m 3 -w '%{http_code}' "http://$RELAY_AT/health" || true)
echo "accounts $a on the line, workers up $up of $ACCOUNT_PROCS, the box's relay $r"
systemctl is-active $REALM_UNIT-accounts caddy
