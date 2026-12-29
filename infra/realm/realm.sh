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

# The most memory one of the realm's services may hold before systemd stops it and starts it again. Without a cap, one
# service that runs away fills the box and takes the game server, its biggest, down with it. Each is about twice the
# most live's held in a month. The game server has none: it holds every room, so it is the last to stop.
ACCOUNTS_MEMORY_MAX=8G
RELAY_MEMORY_MAX=4G

# The commit the served page was built from, which realm-page.sh records beside the services' records. Deleting it has
# the next deploy build the page again.
REALM_PAGE_RECORD=$REALM_DIR/running/page
# The commit the page is built from once a deploy of the checkout is done: the served one while no file a page is built
# from changed since it was built (deployParts.mjs), else the checkout's. The page's script builds only then, and the
# stack names this commit to the game server, so the two always agree.
realm_page_after() {
  local built
  built=$(cat "$REALM_PAGE_RECORD" 2>/dev/null || true)
  [ -d "$REALM_WWW" ] || built=
  sudo -u dfo -H env APP="$APP" BUILT="$built" bash -c 'cd "$APP" && node infra/realm/deployParts.mjs --page-after "$BUILT"'
}

# Caddy closes every WebSocket it carries when its config reloads, and the box's unit reloads with --force, so a run
# that rewrote the same config would drop every player. A run reads caddy_said before it writes, and reloads only if
# the config changed or Caddy is down. The proxies' stream_close_delay keeps a reload that must happen from dropping
# anyone at once.
caddy_said() {
  find /etc/caddy -type f \( -name Caddyfile -o -name '*.caddy' \) -print0 2>/dev/null | sort -z | xargs -0 -r cat | sha256sum | cut -d' ' -f1
}
caddy_reload_if_changed() {
  if [ "$(caddy_said)" = "$1" ] && systemctl is-active --quiet caddy; then
    echo "caddy: its config is as it was, so it is not reloaded"
  else
    systemctl reload caddy
  fi
}
