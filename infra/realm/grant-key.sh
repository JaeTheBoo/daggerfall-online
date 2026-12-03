#!/bin/bash
# The game server's grant key on the VPS: the public half realm-stack.sh made on the dedicated box, read from stdin
# and written into the account service's keys. It comes through one ssh pipe from the box, so it is never in a file
# or on a screen between them. Run it as root on the VPS. Safe to run again: the same half changes nothing. A keys
# file it cannot read stops it with nothing changed. GRANT_KEYS_FILE names another file, for a dry run. The keys are
# the realm's the VPS serves (realm.sh; a box with no record serves the beta).
#   ssh BOX "grep '^GS_GRANT_PUBLIC_KEY=' /srv/dfo/beta/secrets/gs.env" | ssh VPS bash /srv/dfo/app/infra/realm/grant-key.sh
set -euo pipefail
REALM=$(cat /srv/dfo/realm 2>/dev/null || echo beta)
KEYS=${GRANT_KEYS_FILE:-/srv/dfo/$REALM/secrets/account.env}

[ -f "$KEYS" ] || { echo "no $KEYS: run vault-stack.sh first"; exit 1; }
line=$(head -n 1)
if ! [[ "$line" =~ ^GS_GRANT_PUBLIC_KEY=[A-Za-z0-9_-]{43}$ ]]; then
  echo "no grant key came in: run realm-stack.sh on the dedicated box first"
  exit 1
fi
found=0
grep -qxF "$line" "$KEYS" || found=$?
if [ "$found" -eq 0 ]; then
  echo "the account service has this grant key already"
  exit 0
fi
next=$(mktemp "$KEYS.XXXXXX")
kept=0
grep -v '^GS_GRANT_PUBLIC_KEY=' "$KEYS" > "$next" || kept=$?
# grep answers 1 when it keeps no line, and 2 when it could not read the file
if [ "$found" -gt 1 ] || [ "$kept" -gt 1 ]; then
  rm -f "$next"
  echo "could not read $KEYS: nothing changed"
  exit 1
fi
printf '%s\n' "$line" >> "$next"
chown dfo:dfo "$next"
chmod 600 "$next"
mv "$next" "$KEYS"
systemctl restart "dfo-$REALM-accounts"
echo "the account service checks the game server's grants now"
