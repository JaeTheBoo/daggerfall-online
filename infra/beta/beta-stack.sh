#!/bin/bash
# The beta's relay, account service and game server on the dedicated box. Safe to run again: keys and data stay.
set -euo pipefail
APP=/srv/dfo/app
BETA=/srv/dfo/beta
WRANGLER=$APP/server/node_modules/.bin/wrangler

echo "== keys and configs"
sudo -u dfo -H bash -euo pipefail <<'AS_DFO'
APP=/srv/dfo/app
BETA=/srv/dfo/beta
cd "$APP"
mkdir -p "$BETA/state" "$BETA/secrets"
chmod 700 "$BETA/secrets"
if [ ! -f "$BETA/secrets/account.env" ]; then
  mapfile -t id < <(node tools/mintIdentityKeys.mjs --pipe)
  mapfile -t gate < <(node tools/mintGateKeys.mjs --pipe)
  umask 077
  printf 'IDENTITY_PRIVATE_KEY=%s\nIDENTITY_PUBLIC_KEY=%s\nGATE_PUBLIC_KEY=%s\n' "${id[0]}" "${id[1]}" "${gate[1]}" > "$BETA/secrets/account.env"
  printf 'IDENTITY_PUBLIC_KEY=%s\nGATE_SIGNING_KEY=%s\n' "${id[1]}" "${gate[0]}" > "$BETA/secrets/relay.env"
  printf 'IDENTITY_PUBLIC_KEY=%s\nGS_ACCOUNT_URL=http://127.0.0.1:8787\nGS_PORT=8790\nARENA2_PATH=/srv/dfo/dfdata/arena2\n' "${id[1]}" > "$BETA/secrets/gs.env"
fi
PUB=$(grep '^IDENTITY_PUBLIC_KEY=' "$BETA/secrets/relay.env" | cut -d= -f2-)
PUB="$PUB" node --input-type=module <<'NODE'
import { readFileSync, writeFileSync } from 'node:fs';
const blank = (s, re) => s.replace(re, (_, name) => `${name} = ""`);
const toBeta = (s) => s
  .replaceAll('https://daggerfall-accounts.mackcothran.workers.dev', 'https://beta-accounts.daggerfalljs.dev')
  .replaceAll('https://daggerfall-online.mackcothran.workers.dev', 'https://beta-relay.daggerfalljs.dev');
let a = toBeta(readFileSync('server-account/wrangler.toml', 'utf8'));
a = blank(a, /^([A-Z_0-9]*(?:HANDLES|OWNER_KEYS)) = ".*"$/gm);
a = blank(a, /^(DISCORD_(?:MOD_CHANNEL|PUBLIC_KEY|MODERATORS|INVITE_URL)) = ".*"$/gm);
a = blank(a, /^(PATREON_(?:CLIENT_ID|TIERS|CAMPAIGN_ID)) = ".*"$/gm);
writeFileSync('server-account/wrangler.beta.toml', a);
let r = toBeta(readFileSync('server/wrangler.toml', 'utf8'));
r = blank(r, /^([A-Z_]*_DISCORD_(?:ROLE|THREAD)) = ".*"$/gm);
r = r.replace(/^IDENTITY_PUBLIC_KEY = ".*"$/m, `IDENTITY_PUBLIC_KEY = "${process.env.PUB}"`);
writeFileSync('server/wrangler.beta.toml', r);
NODE
grep -qx 'wrangler.beta.toml' .git/info/exclude || echo 'wrangler.beta.toml' >> .git/info/exclude
echo "-- live addresses left in beta configs: $(grep -hvE '^\s*#' server/wrangler.beta.toml server-account/wrangler.beta.toml | grep -c 'workers\.dev' || true)"
echo "-- staff handles left: $(grep -hE '^(OWNER_HANDLES|OWNER_KEYS|MODERATOR_HANDLES|DEVELOPER_HANDLES|APPROVER_HANDLES|REPORT_READER_HANDLES|CLAUDE_ORDER_HANDLES|DISCORD_MODERATORS) = ' server-account/wrangler.beta.toml | grep -vc '= ""$' || true)"

echo "== migrations"
cd "$APP/server-account"
export WRANGLER_SEND_METRICS=false
"$APP/server/node_modules/.bin/wrangler" d1 migrations apply daggerfall-accounts --local --persist-to "$BETA/state" --config wrangler.beta.toml 2>&1 | tail -3
AS_DFO

echo "== services"
unit() { # name, working dir, env file, exec line
  cat > "/etc/systemd/system/$1.service" <<EOF
[Unit]
Description=DFO beta: $1
After=network-online.target
Wants=network-online.target

[Service]
User=dfo
WorkingDirectory=$2
EnvironmentFile=-$3
Environment=WRANGLER_SEND_METRICS=false
Environment=NODE_ENV=production
ExecStart=$4
Restart=always
RestartSec=3
LimitNOFILE=200000

[Install]
WantedBy=multi-user.target
EOF
}
# wrangler reads its secrets from --env-file; EnvironmentFile would hand the private key to every child as well.
unit dfo-beta-accounts "$APP/server-account" /dev/null "$WRANGLER dev --config wrangler.beta.toml --local --persist-to $BETA/state --port 8787 --ip 127.0.0.1 --inspector-port 8887 --env-file $BETA/secrets/account.env --test-scheduled --show-interactive-dev-session=false"
unit dfo-beta-relay "$APP/server" /dev/null "$WRANGLER dev --config wrangler.beta.toml --local --persist-to $BETA/state --port 8788 --ip 127.0.0.1 --inspector-port 8888 --env-file $BETA/secrets/relay.env --show-interactive-dev-session=false"
unit dfo-beta-gs "$APP" "$BETA/secrets/gs.env" "/usr/local/bin/node game-server/src/gameServer.js"

cron() { # name, calendar, cron string
  cat > "/etc/systemd/system/$1.service" <<EOF
[Unit]
Description=DFO beta: fires the account service's $1 job
[Service]
Type=oneshot
User=dfo
ExecStart=/usr/bin/curl -fsS -m 55 -o /dev/null --get --data-urlencode "cron=$3" http://127.0.0.1:8787/__scheduled
EOF
  cat > "/etc/systemd/system/$1.timer" <<EOF
[Unit]
Description=DFO beta: $1
[Timer]
OnCalendar=$2
AccuracySec=5s
[Install]
WantedBy=timers.target
EOF
}
cron dfo-beta-cron-minute 'minutely' '* * * * *'
cron dfo-beta-cron-hour '*:41' '41 * * * *'

systemctl daemon-reload
systemctl enable --now dfo-beta-accounts dfo-beta-relay dfo-beta-gs >/dev/null 2>&1
systemctl restart dfo-beta-accounts dfo-beta-relay dfo-beta-gs
systemctl enable --now dfo-beta-cron-minute.timer dfo-beta-cron-hour.timer >/dev/null 2>&1

echo "== caddy"
cat > /etc/caddy/Caddyfile <<'EOF'
(runtime_closed) {
	@runtime path /__* /cdn-cgi/*
	respond @runtime 404
}

beta-accounts.daggerfalljs.dev {
	import runtime_closed
	reverse_proxy 127.0.0.1:8787
}

beta-relay.daggerfalljs.dev {
	import runtime_closed
	reverse_proxy 127.0.0.1:8788
}

beta-gs.daggerfalljs.dev {
	reverse_proxy 127.0.0.1:8790
}
EOF
caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile 2>&1 | tail -1
systemctl reload caddy

echo "== waiting for the services"
for i in $(seq 1 90); do
  a=$(curl -s -o /dev/null -m 2 -w '%{http_code}' http://127.0.0.1:8787/v1/health || true)
  r=$(curl -s -o /dev/null -m 2 -w '%{http_code}' http://127.0.0.1:8788/health || true)
  [ "$a" = 200 ] && [ "$r" = 200 ] && break
  sleep 2
done
echo "accounts $a, relay $r"
systemctl is-active dfo-beta-accounts dfo-beta-relay dfo-beta-gs caddy
journalctl -u dfo-beta-gs -n 3 --no-pager | cut -c1-150
