#!/bin/bash
# The game server's grant key on the VPS: the public half beta-stack.sh made on the dedicated box, read from stdin
# and written into the account service's keys. It comes through one ssh pipe from the box, so it is never in a file
# or on a screen between them. Run it as root on the VPS. Safe to run again: the same half changes nothing.
#   ssh BOX "grep '^GS_GRANT_PUBLIC_KEY=' /srv/dfo/beta/secrets/gs.env" | ssh VPS bash /srv/dfo/app/infra/beta/grant-key.sh
set -euo pipefail
KEYS=/srv/dfo/beta/secrets/account.env

[ -f "$KEYS" ] || { echo "no $KEYS: run vault-stack.sh first"; exit 1; }
line=$(head -n 1)
if ! [[ "$line" =~ ^GS_GRANT_PUBLIC_KEY=[A-Za-z0-9_-]{43}$ ]]; then
  echo "no grant key came in: run beta-stack.sh on the dedicated box first"
  exit 1
fi
if grep -qxF "$line" "$KEYS"; then
  echo "the account service has this grant key already"
  exit 0
fi
next=$(mktemp "$KEYS.XXXXXX")
{ grep -v '^GS_GRANT_PUBLIC_KEY=' "$KEYS" || true; printf '%s\n' "$line"; } > "$next"
chown dfo:dfo "$next"
chmod 600 "$next"
mv "$next" "$KEYS"
systemctl restart dfo-beta-accounts
echo "the account service checks the game server's grants now"
