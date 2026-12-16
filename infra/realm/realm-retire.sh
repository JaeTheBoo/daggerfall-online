#!/bin/bash
# Takes the realm this box serves off it, so the box can serve the other one (realm-stack.sh with the other REALM).
# A box that backs up keeps a snapshot first, tagged retire-<realm>, which the upkeep never thins. Then the realm's
# units, its settings door's sudo rule and its Caddy sites go, and the record goes last. The realm's folder (its state
# and secrets) stays where it is, for a restore on another box. Run as root, naming the realm, so a slip takes nothing.
#   sudo bash /srv/dfo/app/infra/realm/realm-retire.sh beta
set -euo pipefail
APP=/srv/dfo/app
REALM_RECORD=/srv/dfo/realm
CADDYFILE=/etc/caddy/Caddyfile
SYSTEMD_DIRECTORY=/etc/systemd/system

said=${1:-}
case "$said" in beta | live) ;; *) echo "name the realm to take off: beta or live"; exit 1 ;; esac
# A box with no record serves the beta (realm.sh).
serves=$(cat "$REALM_RECORD" 2>/dev/null || echo beta)
[ "$said" = "$serves" ] || { echo "this box serves the $serves realm, not $said: nothing changed"; exit 1; }
unit=dfo-$said
[ -d "/srv/dfo/$said" ] || { echo "/srv/dfo/$said is not here: nothing changed"; exit 1; }

echo "== a backup of the $said realm"
# Taken while the record still names the realm, so the snapshot holds its folder. One that fails stops the run here.
if [ -f /etc/dfo-backup/client.env ]; then
  bash "$APP/infra/backup/backup-client.sh" keep "retire-$said"
else
  echo "this box does not back up: /srv/dfo/$said stays, and nothing else keeps it"
fi

echo "== its units"
for wanted in "$SYSTEMD_DIRECTORY/$unit-relay.target.wants/"*.service; do
  [ -e "$wanted" ] || continue
  systemctl disable --now "$(basename "$wanted")" > /dev/null 2>&1 || true
done
systemctl disable --now "$unit-relay.target" "$unit-gs" "$unit-accounts" "$unit-settings" > /dev/null 2>&1 || true
rm -f "$SYSTEMD_DIRECTORY/$unit-relay@.service" "$SYSTEMD_DIRECTORY/$unit-relay.target" "$SYSTEMD_DIRECTORY/$unit-gs.service" \
  "$SYSTEMD_DIRECTORY/$unit-accounts.service" "$SYSTEMD_DIRECTORY/$unit-settings.service" "/etc/sudoers.d/$unit-settings"
rm -rf "$SYSTEMD_DIRECTORY/$unit-relay.target.wants"
systemctl daemon-reload

echo "== its sites"
# The stack's Caddyfile names the realm's services and the page's site its page. What stays gathers the sites the
# next realm writes, and the watch's own sites, which Caddy reads from main.caddy, answer as before.
rm -f /etc/caddy/sites/page.caddy
printf 'import sites/*.caddy\n' > "$CADDYFILE"
systemctl reload caddy
# The website pull stops too, until its owner turns it on for the next realm (site-pull.sh).
if [ -f /etc/dfo-site/pull ]; then printf 'off\n' > /etc/dfo-site/pull; fi

rm -f "$REALM_RECORD"
echo "== the $said realm is off this box; /srv/dfo/$said stays"
