# The realm this box serves, for the stack's scripts to source after they set APP. A box serves one realm, since two
# would share its ports: the stack records it in /srv/dfo/realm, a run that names no REALM takes the recorded one,
# and a run that names another stops. realm-retire.sh takes a realm off the box first. A box with no record serves
# the beta. The folders, the units' names and the host names come from realms.mjs, the one table of them.
REALM_RECORD=/srv/dfo/realm
REALM_RECORDED=$(cat "$REALM_RECORD" 2>/dev/null || true)
REALM=${REALM:-${REALM_RECORDED:-beta}}
case "$REALM" in beta | live) ;; *) echo "REALM is beta or live, not $REALM"; exit 1 ;; esac
if [ -n "$REALM_RECORDED" ] && [ "$REALM_RECORDED" != "$REALM" ]; then
  echo "this box serves the $REALM_RECORDED realm, not $REALM: take it off with realm-retire.sh first"
  exit 1
fi
REALM_LINES=$(node "$APP/infra/realm/realms.mjs" --shell "$REALM") || { echo "realms.mjs named no folders for $REALM"; exit 1; }
eval "$REALM_LINES"
