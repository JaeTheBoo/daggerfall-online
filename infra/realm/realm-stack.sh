#!/bin/bash
# A realm's relay and game server on this box, and its account service here too unless VAULT_AT names the one across
# the line (vault-stack.sh on the VPS, over box-link.sh). REALM is beta or live (realm.sh); a box serves one, and a
# re-run that names none keeps it. Safe to run again: keys and data stay.
# The counts split the box's threads: the game server's room workers, the relay's processes and, when it runs
# here, the account service's workers, with the rest left to the game server's main thread, Caddy and the OS.
set -euo pipefail
APP=/srv/dfo/app
# shellcheck source=infra/realm/realm.sh
. "$APP/infra/realm/realm.sh"
UNITS=/etc/systemd/system
# A count or mode the box already runs with stands unless the caller names another, so a run that names nothing (the
# deploy door's, deploy-door.sh) moves none of them. The value is read from the realm's relay.conf or its units.
kept() { # name, file, the value when the file holds none
  local found
  found=$(sed -n "s/^\(Environment=\)\{0,1\}$1=//p" "$2" 2>/dev/null | tail -1)
  printf '%s' "${found:-$3}"
}
RELAY_PROCS=${RELAY_PROCS:-$(kept RELAY_PROCS "$REALM_DIR/relay.conf" 16)}
ACCOUNT_PROCS=${ACCOUNT_PROCS:-$(kept ACCOUNT_PROCS "$UNITS/$REALM_UNIT-accounts.service" 8)}
GS_WORKERS=${GS_WORKERS:-$(kept GS_WORKERS "$UNITS/$REALM_UNIT-gs.service" 24)}
# The realm judges: the shadow puts a flagged body back and the game server runs each dungeon's foes. Both are on
# unless the caller says otherwise. The relay's config follows GS_FOES (realmConfigs.mjs).
# GS_VITALS is how those dungeons count a player's health: enforce cuts a rise it cannot account for and calls a
# death at 0; measure only logs, for a local check.
GS_ENFORCE=${GS_ENFORCE:-$(kept GS_ENFORCE "$UNITS/$REALM_UNIT-gs.service" 1)}
GS_FOES=${GS_FOES:-$(kept GS_FOES "$UNITS/$REALM_UNIT-gs.service" 1)}
# A GS_VITALS the staff page saved stands in the game server's file over the unit's (settingsDoor.mjs), so one the
# caller names is written there too.
GS_VITALS_SAID=${GS_VITALS:-}
case "$GS_VITALS_SAID" in '' | measure | enforce | all) ;; *) echo "GS_VITALS is measure, enforce or all, not $GS_VITALS_SAID"; exit 1 ;; esac
GS_VITALS=${GS_VITALS:-$(kept GS_VITALS "$UNITS/$REALM_UNIT-gs.service" enforce)}
# GS_CHARACTERS=load holds each realm character that joins in the game server's memory, read from the database
# through the account service's door (game-server/src/live/characterHost.js). Nothing is saved from it yet.
GS_CHARACTERS=${GS_CHARACTERS:-$(kept GS_CHARACTERS "$UNITS/$REALM_UNIT-gs.service" load)}
# The game server's judge of the realm acts listens on 127.0.0.1 at this port, and the relay's homes ask it there.
GS_JUDGE_PORT=${GS_JUDGE_PORT:-$(kept GS_JUDGE_PORT "$UNITS/$REALM_UNIT-gs.service" 8791)}
# The staff page's settings door listens on 127.0.0.1 at this port while the account service runs here.
SETTINGS_DOOR_PORT=${SETTINGS_DOOR_PORT:-$(kept SETTINGS_DOOR_PORT "$UNITS/$REALM_UNIT-settings.service" 8792)}
for name in RELAY_PROCS ACCOUNT_PROCS GS_WORKERS GS_JUDGE_PORT SETTINGS_DOOR_PORT; do
  [[ "${!name}" =~ ^[1-9][0-9]{0,4}$ ]] || { echo "$name is a whole number, not ${!name}"; exit 1; }
done
case "$GS_ENFORCE:$GS_FOES" in [01]:[01]) ;; *) echo "GS_ENFORCE and GS_FOES are 0 or 1, not $GS_ENFORCE and $GS_FOES"; exit 1 ;; esac
case "$GS_VITALS" in measure | enforce | all) ;; *) echo "GS_VITALS is measure, enforce or all, not $GS_VITALS"; exit 1 ;; esac
[[ "$GS_CHARACTERS" =~ ^[a-z]+$ ]] || { echo "GS_CHARACTERS is one word, not $GS_CHARACTERS"; exit 1; }
# Which services this run restarts. changed restarts only one whose code (runningCode.mjs) or start settings moved, or
# that is not running: the relay's restart drops every player, and the game server's stops its judge until its room
# workers are up. all restarts every one. RELAY_FORCE=1 restarts the relay at once, through a live siege or a breach in
# a trial, and stamps it so each breach opened before the stamp is voided as its room wakes (egDurable.js).
RESTART=${RESTART:-changed}
case "$RESTART" in changed | all) ;; *) echo "RESTART is changed or all, not $RESTART"; exit 1 ;; esac
RELAY_FORCE=${RELAY_FORCE:-}
case "$RELAY_FORCE" in '' | 1) ;; *) echo "RELAY_FORCE is 1 or unset, not $RELAY_FORCE"; exit 1 ;; esac
# How many seconds ahead players are told that a restart is coming (server/src/restartNotice.js), 5 to 900. The run
# waits them out when anyone is on, so each page can save. 0 tells nobody, before the restart or after it.
RESTART_TELL_S=${RESTART_TELL_S:-60}
case "$RESTART_TELL_S" in 0 | [5-9] | [1-9][0-9] | [1-8][0-9][0-9] | 900) ;; *) echo "RESTART_TELL_S is 0 or 5 to 900, not $RESTART_TELL_S"; exit 1 ;; esac
# The load bots' box, or several with commas between. Its requests that carry the load key name their own address
# (tools/loadFleet.mjs). This box's own address is one when a part of a fleet runs here.
LOAD_FROM=${LOAD_FROM:-}
# The account service across the line, host:port, or empty to run it here. LINK_SELF is this box on the line.
VAULT_AT=${VAULT_AT:-}
LINK_SELF=${LINK_SELF:-10.66.0.1}
# A realm character lives in its home on the relay, and the home saves it to the account service's vault. Left unset,
# the relay's file keeps what it holds, which the staff page may have saved; with none there, on.
CHAR_HOME=${CHAR_HOME:-}
case "$CHAR_HOME" in '' | on | off) ;; *) echo "CHAR_HOME is on or off, not $CHAR_HOME"; exit 1 ;; esac
# Each value group's mode in the homes (src/net/realm/ownedFields.js): page commits the page's save, and measure also
# logs where it differs from the server's copy. A developer's `/relay ownMode` at the hub stands over it. The account
# service's own copy the staff page saved stands in its file, so one the caller names is written there too.
OWN_MODE_SAID=${OWN_MODE:-}
OWN_MODE=${OWN_MODE:-page}
# How the homes hold gold and pieces (src/net/realm/claimBook.js, pieceBook.js): log counts what each rule would say
# and takes nothing, on holds them, off answers none. Left unset, the relay's file keeps what it holds.
CLAIMS=${CLAIMS:-}
case "$CLAIMS" in '' | log | on | off) ;; *) echo "CLAIMS is log, on or off, not $CLAIMS"; exit 1 ;; esac
# How the rooms judge a step past its speed and a jump (src/net/realm/stepLaw.js): log counts and pulls nothing
# back, on puts a body back too, off judges none. Left unset, the relay's file keeps what it holds.
MOVES=${MOVES:-}
case "$MOVES" in '' | log | on | off) ;; *) echo "MOVES is log, on or off, not $MOVES"; exit 1 ;; esac
# Who credits a world event's kills at the relay (src/net/eventKillLaw.js): page credits the page's word, log does
# too and logs where the game server's kills differ, server credits those kills alone. Left unset, the relay's file
# keeps what it holds; with none there, page.
EVENT_KILLS=${EVENT_KILLS:-}
case "$EVENT_KILLS" in '' | page | log | server) ;; *) echo "EVENT_KILLS is page, log or server, not $EVENT_KILLS"; exit 1 ;; esac
# How the realm's players sign in, where its account service runs on this box (realmConfigs.mjs SIGN_IN_MODES):
# only, Discord is the one way in; on, Discord beside the password. Left unset, the realm's own: live on, the beta
# only. No file keeps it, so a run that does not name it writes the realm's own again.
DISCORD_LOGIN=${DISCORD_LOGIN:-}
case "$DISCORD_LOGIN" in '' | only | on) ;; *) echo "DISCORD_LOGIN is only or on, not $DISCORD_LOGIN"; exit 1 ;; esac
# How far the game server's rooms go past the Bay's public dungeons (src/net/gsReach.js): dungeons adds private
# instances, indoors buildings, all the open world's cells. The relay and the game server read the one word. Left
# unset, their files keep what they hold; with none there, bay.
GS_REACH=${GS_REACH:-}
case "$GS_REACH" in '' | bay | dungeons | indoors | all) ;; *) echo "GS_REACH is bay, dungeons, indoors or all, not $GS_REACH"; exit 1 ;; esac
# Who lands a foe's spell on a player in a dungeon the game server runs (game-server/src/seatMagic.js): page, as
# it was, or server. Left unset, the game server's file keeps what it holds; with none there, page.
GS_FOE_SPELLS=${GS_FOE_SPELLS:-}
case "$GS_FOE_SPELLS" in '' | page | server) ;; *) echo "GS_FOE_SPELLS is page or server, not $GS_FOE_SPELLS"; exit 1 ;; esac
# Who says when a held foe swings, in a cell and a building (game-server/src/ledFoes.js ledClock): page, as it was,
# log (the clock counts the blows it would swing) or server. Left unset, the game server's file keeps what it holds.
GS_HELD_SWINGS=${GS_HELD_SWINGS:-}
case "$GS_HELD_SWINGS" in '' | page | log | server) ;; *) echo "GS_HELD_SWINGS is page, log or server, not $GS_HELD_SWINGS"; exit 1 ;; esac
# What a dead player's rise in place meets when the game server knows no reason for it (game-server/src/seatVitals.js):
# log, as it was (it rises, and the log says so), or refuse. Left unset, the game server's file keeps what it holds.
GS_RISE=${GS_RISE:-}
case "$GS_RISE" in '' | log | refuse) ;; *) echo "GS_RISE is log or refuse, not $GS_RISE"; exit 1 ;; esac
# Whether a foe a page asks the game server to stand as an elite, a champion, a leader or a mini boss must show the
# relay's spawn grant for it (game-server/src/spawnGrant.js): off, as it was, log (nothing is refused, and the log
# says what on would refuse) or on. Left unset, the game server's file keeps what it holds; with none there, off.
GS_GRANTS=${GS_GRANTS:-}
case "$GS_GRANTS" in '' | off | log | on) ;; *) echo "GS_GRANTS is off, log or on, not $GS_GRANTS"; exit 1 ;; esac
# What a page's own shaft or spell number on a held foe meets (game-server/src/ledFoes.js ledDeclared): log, as it
# was (it stands, and the log names each), or refuse. Left unset, the game server's file keeps what it holds.
GS_DECLARED=${GS_DECLARED:-}
case "$GS_DECLARED" in '' | log | refuse) ;; *) echo "GS_DECLARED is log or refuse, not $GS_DECLARED"; exit 1 ;; esac
# Whether the game server keeps its dungeons' dead and loot, its characters' carries and the places' stock on disk
# under GS_FEED_DIR, so a restart forgets none (game-server/src/roomMemory.js): off, as it was, or on. Left unset, the
# game server's file keeps what it holds; with none there, off.
GS_MEMORY=${GS_MEMORY:-}
case "$GS_MEMORY" in '' | off | on) ;; *) echo "GS_MEMORY is off or on, not $GS_MEMORY"; exit 1 ;; esac
# What a long placement of a body meets when the game server knows no cause for it (game-server/src/placeCause.js):
# log, as it was (it stands, and the log says so), or on. Left unset, the game server's file keeps what it holds.
GS_PLACES=${GS_PLACES:-}
case "$GS_PLACES" in '' | log | on) ;; *) echo "GS_PLACES is log or on, not $GS_PLACES"; exit 1 ;; esac
# How a cell's body is held (game-server/src/cellPace.js): journey, as it was (to a journey's top pace), log (as it
# was, and the log says what own would hold), or own (the character's own pace, a journey's only while one stands).
# Left unset, the game server's file keeps what it holds; with none there, journey.
GS_CELL_PACE=${GS_CELL_PACE:-}
case "$GS_CELL_PACE" in '' | journey | log | own) ;; *) echo "GS_CELL_PACE is journey, log or own, not $GS_CELL_PACE"; exit 1 ;; esac
# GS_STAND_FAR: a foe a page asks for past its reach is refused, as it was, or stood and logged (ledFoes.js). Unset unless the caller says.
GS_STAND_FAR=${GS_STAND_FAR:-}
case "$GS_STAND_FAR" in '' | refuse | log) ;; *) echo "GS_STAND_FAR is refuse or log, not $GS_STAND_FAR"; exit 1 ;; esac
# GS_AHEAD_M: the leeway a walled room's movement check gives, in metres a second (shadow.js). Unset unless the caller says.
GS_AHEAD_M=${GS_AHEAD_M:-}
case "$GS_AHEAD_M" in '' | [0-3] | [0-2].[0-9] | [0-2].[0-9][0-9]) ;; *) echo "GS_AHEAD_M is a number of metres from 0.5 to 3, not $GS_AHEAD_M"; exit 1 ;; esac
# The stricter laws a deploy may name, each with the file of the side that reads it and the values it takes: the
# arena's bouts between players (server/src/arenaPvp.js), who rolls a blow on a big boss (src/net/bossBlowLaw.js), what
# the homes hold past the stock's proof (src/net/realm/stockBook.js), what a home took in unproved and whether it keeps
# what nothing proves (src/net/realm/handOverLaw.js), an event's asked foes (game-server/src/eventAsks.js), the bank a
# count keeps (game-server/src/seatVitals.js) and who sends a boss's lost spoils (server-account/src/lostSpoils.js).
# Left unset, the file keeps what it holds; with none there, as it was. STAFF_METRICS is the staff's measure
# (src/net/metricsLaw.js): the homes and the game server count it and the account service keeps it, so the one word
# goes into all three files. The name METRICS is the relay's own.
STOCK_WORD='(takes|sales|buys|wagers|sea|prizes)'
LAWS="ARENA_PVP relay.env open|queue|closed
BOSS_BLOWS relay.env page|log|server
STOCK_LAW relay.env none|all|$STOCK_WORD(,$STOCK_WORD)*
HANDOVER relay.env off|log|on
UNPROVED relay.env refuse|keep
GS_EVENT_ASKS gs.env page|log|server
GS_VIT_BANK gs.env on|off
STAFF_METRICS relay.env off|on
STAFF_METRICS gs.env off|on
HANDOVER account.env off|log|on
LOST_SPOILS account.env page|home
STAFF_METRICS account.env off|on"
while read -r name file takes; do
  said=${!name:-}
  [[ -z "$said" || "$said" =~ ^($takes)$ ]] || { echo "$name is $takes, not $said"; exit 1; }
done <<< "$LAWS"
# Whether the game server seats a page of one build alone (game-server/src/pageGate.js): on names the served page's
# commit in GS_BUILD, again on every run while it is on, and off takes the name out, so a page of any build is seated.
# Left unset, the game server's file keeps what it holds; with none there, off.
PAGE_GATE=${PAGE_GATE:-}
case "$PAGE_GATE" in '' | off | on) ;; *) echo "PAGE_GATE is off or on, not $PAGE_GATE"; exit 1 ;; esac
WORKERD=$APP/server/node_modules/@cloudflare/workerd-linux-64/bin/workerd
# Keys made here and no account file left: the account service moved across the line, and its data with it.
if [ -z "$VAULT_AT" ] && [ -f "$REALM_DIR/secrets/relay.env" ] && [ ! -f "$REALM_DIR/secrets/account.env" ]; then
  echo "the account service runs across the line: set VAULT_AT=10.66.0.2:8787"
  exit 1
fi
# The box serves this realm from now on, and a run that names none keeps it.
echo "== the $REALM realm"
# The mode box-base.sh gives a new box, so each deploy leaves /srv/dfo as setup made it.
install -d -m 750 /srv/dfo
printf '%s\n' "$REALM" > "$REALM_RECORD"

# The files each service reads as it starts, beside its code, so a run that changes one restarts that service.
started_with() { # service
  case $1 in
    relay) printf '%s\n' "$REALM_DIR/relay.conf" "$REALM_DIR/secrets/relay.env" "$APP/server/$REALM_CONFIG" "$UNITS/$REALM_UNIT-relay@.service" ;;
    accounts) printf '%s\n' "$REALM_DIR/secrets/account.env" "$APP/server-account/$REALM_CONFIG" "$UNITS/$REALM_UNIT-accounts.service" ;;
    gs) printf '%s\n' "$REALM_DIR/secrets/gs.env" "$UNITS/$REALM_UNIT-gs.service" ;;
  esac
}
# One print of those files: each line after its file's name, sorted, since a run deletes and appends its own lines,
# which moves them without changing what they say. A comment or a blank line is no setting.
settings_print() { # service
  local file
  for file in $(started_with "$1"); do [ ! -f "$file" ] || sed -e '/^[[:space:]]*#/d' -e '/^[[:space:]]*$/d' -e "s|^|$file |" "$file"; done | LC_ALL=C sort | sha256sum | cut -d' ' -f1
}
declare -A SETTINGS_BEFORE=()
for service in relay accounts gs; do SETTINGS_BEFORE[$service]=$(settings_print "$service"); done

echo "== keys and configs"
# The settings door writes the env files this run edits, so it is stopped while the run edits them: no save lands
# between the run's own edits. However the run ends, the door is started again, so a run that stops early leaves it
# as it found it.
systemctl stop $REALM_UNIT-settings >/dev/null 2>&1 || true
trap 'systemctl start $REALM_UNIT-settings >/dev/null 2>&1 || true' EXIT
sudo -u dfo -H env REALM="$REALM" REALM_DIR="$REALM_DIR" REALM_CONFIG="$REALM_CONFIG" REALM_GRANT_AUDIENCE="$REALM_GRANT_AUDIENCE" CHAR_HOME="$CHAR_HOME" GS_FOES="$GS_FOES" OWN_MODE="$OWN_MODE" CLAIMS="$CLAIMS" MOVES="$MOVES" EVENT_KILLS="$EVENT_KILLS" DISCORD_LOGIN="$DISCORD_LOGIN" GS_REACH="$GS_REACH" GS_FOE_SPELLS="$GS_FOE_SPELLS" GS_HELD_SWINGS="$GS_HELD_SWINGS" GS_RISE="$GS_RISE" GS_GRANTS="$GS_GRANTS" bash -euo pipefail <<'AS_DFO'
APP=/srv/dfo/app
cd "$APP"
mkdir -p "$REALM_DIR/state" "$REALM_DIR/secrets" "$REALM_DIR/run"
chmod 700 "$REALM_DIR/secrets"
umask 077
# The relay's file is the one that stays on this box, so it says whether the keys were made.
if [ ! -f "$REALM_DIR/secrets/relay.env" ]; then
  mapfile -t id < <(node tools/mintIdentityKeys.mjs --pipe)
  mapfile -t gate < <(node tools/mintGateKeys.mjs --pipe)
  printf 'IDENTITY_PRIVATE_KEY=%s\nIDENTITY_PUBLIC_KEY=%s\nGATE_PUBLIC_KEY=%s\n' "${id[0]}" "${id[1]}" "${gate[1]}" > "$REALM_DIR/secrets/account.env"
  printf 'IDENTITY_PUBLIC_KEY=%s\nGATE_SIGNING_KEY=%s\n' "${id[1]}" "${gate[0]}" > "$REALM_DIR/secrets/relay.env"
  printf 'IDENTITY_PUBLIC_KEY=%s\nGS_ACCOUNT_URL=http://127.0.0.1:8787\nGS_PORT=8790\nARENA2_PATH=/srv/dfo/dfdata/arena2\n' "${id[1]}" > "$REALM_DIR/secrets/gs.env"
fi
# The relay's processes prove themselves to each other with this key.
grep -q '^RELAY_PEER_KEY=' "$REALM_DIR/secrets/relay.env" || printf 'RELAY_PEER_KEY=%s\n' "$(openssl rand -hex 32)" >> "$REALM_DIR/secrets/relay.env"
# The homes prove themselves to the vault with this key. The account service needs the same one.
grep -q '^VAULT_KEY=' "$REALM_DIR/secrets/relay.env" || printf 'VAULT_KEY=%s\n' "$(openssl rand -hex 32)" >> "$REALM_DIR/secrets/relay.env"
if [ -f "$REALM_DIR/secrets/account.env" ] && ! grep -q '^VAULT_KEY=' "$REALM_DIR/secrets/account.env"; then
  grep '^VAULT_KEY=' "$REALM_DIR/secrets/relay.env" >> "$REALM_DIR/secrets/account.env"
fi
# The relay seals each player's relay id for the game server with this key (src/net/gsPass.js), and the game server
# opens it with the same one. The game server's copy is written again from the relay's on every run.
grep -q '^GS_PASS_KEY=.' "$REALM_DIR/secrets/relay.env" || { sed -i '/^GS_PASS_KEY=/d' "$REALM_DIR/secrets/relay.env"; printf 'GS_PASS_KEY=%s\n' "$(openssl rand -hex 32)" >> "$REALM_DIR/secrets/relay.env"; }
sed -i '/^GS_PASS_KEY=/d' "$REALM_DIR/secrets/gs.env"
grep '^GS_PASS_KEY=.' "$REALM_DIR/secrets/relay.env" >> "$REALM_DIR/secrets/gs.env"
# The relay's homes ask the game server's judge of the realm acts with this key, and the judge hears nothing without
# it. The game server's copy is written again from the relay's on every run.
grep -q '^GS_JUDGE_KEY=.' "$REALM_DIR/secrets/relay.env" || { sed -i '/^GS_JUDGE_KEY=/d' "$REALM_DIR/secrets/relay.env"; printf 'GS_JUDGE_KEY=%s\n' "$(openssl rand -hex 32)" >> "$REALM_DIR/secrets/relay.env"; }
sed -i '/^GS_JUDGE_KEY=/d' "$REALM_DIR/secrets/gs.env"
grep '^GS_JUDGE_KEY=.' "$REALM_DIR/secrets/relay.env" >> "$REALM_DIR/secrets/gs.env"
# The account service asks the same judge what ground a harvest's pixel stands on, with the same key. Its copy is
# written again from the relay's on every run, where the service runs on this box.
if [ -f "$REALM_DIR/secrets/account.env" ]; then
  sed -i '/^GS_JUDGE_KEY=/d' "$REALM_DIR/secrets/account.env"
  grep '^GS_JUDGE_KEY=.' "$REALM_DIR/secrets/relay.env" >> "$REALM_DIR/secrets/account.env"
fi
# The judge prices a voyage by the sea's Tide, which turns on the Season and the seats. Both are settings in the
# account service's config, and the game server's copy is written again from it on every run.
sed -i '/^SEASON_ZERO_WEEK=/d; /^SEATS_OPEN=/d' "$REALM_DIR/secrets/gs.env"
node infra/realm/realmConfigs.mjs --tide >> "$REALM_DIR/secrets/gs.env"
# The game server signs what its rooms grant with this key, and the account service checks it with the public half.
# Across the line the half goes to the VPS through grant-key.sh, never through a file elsewhere. A pair is made
# again only where no private half stands, and a mint that fails stops the run with nothing written.
if ! grep -q '^GS_GRANT_KEY=.' "$REALM_DIR/secrets/gs.env"; then
  mapfile -t grant < <(node tools/mintGateKeys.mjs --pipe)
  if [ -z "${grant[0]:-}" ] || [ -z "${grant[1]:-}" ]; then
    echo "the game server's grant key was not minted: nothing written"
    exit 1
  fi
  sed -i '/^GS_GRANT_KEY=/d; /^GS_GRANT_PUBLIC_KEY=/d' "$REALM_DIR/secrets/gs.env"
  printf 'GS_GRANT_KEY=%s\nGS_GRANT_PUBLIC_KEY=%s\n' "${grant[0]}" "${grant[1]}" >> "$REALM_DIR/secrets/gs.env"
  if [ -f "$REALM_DIR/secrets/account.env" ]; then sed -i '/^GS_GRANT_PUBLIC_KEY=/d' "$REALM_DIR/secrets/account.env"; fi
fi
if [ -f "$REALM_DIR/secrets/account.env" ] && ! grep -q '^GS_GRANT_PUBLIC_KEY=.' "$REALM_DIR/secrets/account.env"; then
  sed -i '/^GS_GRANT_PUBLIC_KEY=/d' "$REALM_DIR/secrets/account.env"
  grep '^GS_GRANT_PUBLIC_KEY=.' "$REALM_DIR/secrets/gs.env" >> "$REALM_DIR/secrets/account.env"
fi
# The relay's homes check what the game server decides for them (src/net/gsEvLaw.js) with the same public half, signed
# for this realm. Both are written again from the game server's on every run.
sed -i '/^GS_GRANT_PUBLIC_KEY=/d; /^GS_GRANT_AUDIENCE=/d' "$REALM_DIR/secrets/relay.env"
grep '^GS_GRANT_PUBLIC_KEY=.' "$REALM_DIR/secrets/gs.env" >> "$REALM_DIR/secrets/relay.env"
printf 'GS_GRANT_AUDIENCE=%s\n' "$REALM_GRANT_AUDIENCE" >> "$REALM_DIR/secrets/relay.env"
sed -i '/^OWN_MODE=/d' "$REALM_DIR/secrets/relay.env"
printf 'OWN_MODE=%s\n' "$OWN_MODE" >> "$REALM_DIR/secrets/relay.env"
# the homes' switch moves only when the caller names it, so a deploy keeps what the staff page saved; a new file is on
if [ -n "$CHAR_HOME" ] || ! grep -q '^CHAR_HOME=' "$REALM_DIR/secrets/relay.env"; then
  sed -i '/^CHAR_HOME=/d' "$REALM_DIR/secrets/relay.env"
  printf 'CHAR_HOME=%s\n' "${CHAR_HOME:-on}" >> "$REALM_DIR/secrets/relay.env"
fi
# The staff page's settings door hears the account service by this key (settingsDoor.mjs), kept in the service's file.
if [ -f "$REALM_DIR/secrets/account.env" ] && ! grep -q '^SETTINGS_DOOR_KEY=.' "$REALM_DIR/secrets/account.env"; then
  printf 'SETTINGS_DOOR_KEY=%s\n' "$(openssl rand -hex 32)" >> "$REALM_DIR/secrets/account.env"
fi
# the claims and moves settings move only when the caller names one, so a deploy that says nothing keeps them
if [ -n "$CLAIMS" ]; then
  sed -i '/^CLAIMS=/d' "$REALM_DIR/secrets/relay.env"
  printf 'CLAIMS=%s\n' "$CLAIMS" >> "$REALM_DIR/secrets/relay.env"
fi
if [ -n "$MOVES" ]; then
  sed -i '/^MOVES=/d' "$REALM_DIR/secrets/relay.env"
  printf 'MOVES=%s\n' "$MOVES" >> "$REALM_DIR/secrets/relay.env"
fi
if [ -n "$EVENT_KILLS" ]; then
  sed -i '/^EVENT_KILLS=/d' "$REALM_DIR/secrets/relay.env"
  printf 'EVENT_KILLS=%s\n' "$EVENT_KILLS" >> "$REALM_DIR/secrets/relay.env"
fi
# the reach is one word for the relay and the game server, written for both or for neither
if [ -n "$GS_REACH" ]; then
  sed -i '/^GS_REACH=/d' "$REALM_DIR/secrets/relay.env" "$REALM_DIR/secrets/gs.env"
  printf 'GS_REACH=%s\n' "$GS_REACH" >> "$REALM_DIR/secrets/relay.env"
  printf 'GS_REACH=%s\n' "$GS_REACH" >> "$REALM_DIR/secrets/gs.env"
fi
if [ -n "$GS_FOE_SPELLS" ]; then
  sed -i '/^GS_FOE_SPELLS=/d' "$REALM_DIR/secrets/gs.env"
  printf 'GS_FOE_SPELLS=%s\n' "$GS_FOE_SPELLS" >> "$REALM_DIR/secrets/gs.env"
fi
if [ -n "$GS_HELD_SWINGS" ]; then
  sed -i '/^GS_HELD_SWINGS=/d' "$REALM_DIR/secrets/gs.env"
  printf 'GS_HELD_SWINGS=%s\n' "$GS_HELD_SWINGS" >> "$REALM_DIR/secrets/gs.env"
fi
if [ -n "$GS_RISE" ]; then
  sed -i '/^GS_RISE=/d' "$REALM_DIR/secrets/gs.env"
  printf 'GS_RISE=%s\n' "$GS_RISE" >> "$REALM_DIR/secrets/gs.env"
fi
if [ -n "$GS_GRANTS" ]; then
  sed -i '/^GS_GRANTS=/d' "$REALM_DIR/secrets/gs.env"
  printf 'GS_GRANTS=%s\n' "$GS_GRANTS" >> "$REALM_DIR/secrets/gs.env"
fi
# The game server reads a spawn's grant with the public half of the relay's receipt key. It is worked out from the
# relay's own key on every run and never printed. A key that cannot be read leaves the value empty, and the game
# server then asks for no grant and says so as it starts.
sed -i '/^GS_SPAWN_KEY=/d' "$REALM_DIR/secrets/gs.env"
printf 'GS_SPAWN_KEY=%s\n' "$(grep '^GATE_SIGNING_KEY=' "$REALM_DIR/secrets/relay.env" | cut -d= -f2- | node tools/gatePublicKey.mjs)" >> "$REALM_DIR/secrets/gs.env"
node infra/realm/realmConfigs.mjs --relay "$(grep '^IDENTITY_PUBLIC_KEY=' "$REALM_DIR/secrets/relay.env" | cut -d= -f2-)"
grep -qx "$REALM_CONFIG" .git/info/exclude || echo "$REALM_CONFIG" >> .git/info/exclude
AS_DFO
# GS_DECLARED is the game server's alone to read, written as dfo only when the caller names it
if [ -n "$GS_DECLARED" ]; then
  sudo -u dfo -H env F="$REALM_DIR/secrets/gs.env" GS_DECLARED="$GS_DECLARED" bash -euo pipefail -c 'sed -i "/^GS_DECLARED=/d" "$F"; printf "GS_DECLARED=%s\n" "$GS_DECLARED" >> "$F"'
fi
# GS_MEMORY is the game server's alone to read, written the same way
if [ -n "$GS_MEMORY" ]; then
  sudo -u dfo -H env F="$REALM_DIR/secrets/gs.env" GS_MEMORY="$GS_MEMORY" bash -euo pipefail -c 'sed -i "/^GS_MEMORY=/d" "$F"; printf "GS_MEMORY=%s\n" "$GS_MEMORY" >> "$F"'
fi
# GS_PLACES is the game server's alone to read, written as dfo only when the caller names it
if [ -n "$GS_PLACES" ]; then
  sudo -u dfo -H env F="$REALM_DIR/secrets/gs.env" GS_PLACES="$GS_PLACES" bash -euo pipefail -c 'sed -i "/^GS_PLACES=/d" "$F"; printf "GS_PLACES=%s\n" "$GS_PLACES" >> "$F"'
fi
# GS_CELL_PACE is the game server's alone to read, written the same way
if [ -n "$GS_CELL_PACE" ]; then
  sudo -u dfo -H env F="$REALM_DIR/secrets/gs.env" GS_CELL_PACE="$GS_CELL_PACE" bash -euo pipefail -c 'sed -i "/^GS_CELL_PACE=/d" "$F"; printf "GS_CELL_PACE=%s\n" "$GS_CELL_PACE" >> "$F"'
fi
# GS_STAND_FAR is the game server's alone to read, written the same way
if [ -n "$GS_STAND_FAR" ]; then
  sudo -u dfo -H env F="$REALM_DIR/secrets/gs.env" GS_STAND_FAR="$GS_STAND_FAR" bash -euo pipefail -c 'sed -i "/^GS_STAND_FAR=/d" "$F"; printf "GS_STAND_FAR=%s\n" "$GS_STAND_FAR" >> "$F"'
fi
# GS_AHEAD_M is the game server's alone to read, written the same way
if [ -n "$GS_AHEAD_M" ]; then
  sudo -u dfo -H env F="$REALM_DIR/secrets/gs.env" GS_AHEAD_M="$GS_AHEAD_M" bash -euo pipefail -c 'sed -i "/^GS_AHEAD_M=/d" "$F"; printf "GS_AHEAD_M=%s\n" "$GS_AHEAD_M" >> "$F"'
fi
# Each law the caller names is written as dfo into the file of the side that reads it, and stays for later runs.
# The account service's file is this box's only while the service runs here: across the line, vault-stack.sh names
# the service's laws on the VPS.
while read -r name file takes; do
  said=${!name:-}
  [ "$file" != account.env ] || [ -z "${VAULT_AT:-}" ] || continue
  if [ -n "$said" ]; then
    sudo -u dfo -H env N="$name" V="$said" F="$REALM_DIR/secrets/$file" bash -euo pipefail -c 'sed -i "/^$N=/d" "$F"; printf "%s=%s\n" "$N" "$V" >> "$F"' < /dev/null
  fi
done <<< "$LAWS"
# A setting the staff page saved stands in its file over the deploy's config or unit (settingsDoor.mjs), so one the
# caller names is written into that file too and is the one that runs.
if [ -n "$GS_VITALS_SAID" ]; then
  sudo -u dfo -H env F="$REALM_DIR/secrets/gs.env" V="$GS_VITALS_SAID" bash -euo pipefail -c 'sed -i "/^GS_VITALS=/d" "$F"; printf "GS_VITALS=%s\n" "$V" >> "$F"'
fi
if [ -z "$VAULT_AT" ]; then
  for said in "OWN_MODE=$OWN_MODE_SAID" "EVENT_KILLS=$EVENT_KILLS"; do
    [ -n "${said#*=}" ] || continue
    sudo -u dfo -H env N="${said%%=*}" V="${said#*=}" F="$REALM_DIR/secrets/account.env" bash -euo pipefail -c 'sed -i "/^$N=/d" "$F"; printf "%s=%s\n" "$N" "$V" >> "$F"' < /dev/null
  done
fi
# The page's build the game server seats: the commit of the page the realm serves once this deploy is done, which keeps
# the served page while no file a page is built from changed. Without an answer it is this checkout's commit.
PAGE_COMMIT=$(realm_page_after) || PAGE_COMMIT=$(sudo -u dfo git -C "$APP" rev-parse HEAD)
# GS_BUILD is the game server's alone to read, said as dfo, which owns the checkout
sudo -u dfo -H env F="$REALM_DIR/secrets/gs.env" PAGE_GATE="$PAGE_GATE" PAGE_COMMIT="$PAGE_COMMIT" bash -euo pipefail -c 'f="$F"; on=$PAGE_GATE; if [ -z "$on" ]; then if grep -q "^GS_BUILD=" "$f"; then on=on; else on=off; fi; fi; sed -i "/^GS_BUILD=/d" "$f"; if [ "$on" = on ]; then printf "GS_BUILD=%s\n" "$PAGE_COMMIT" >> "$f"; fi'

echo "== the relay's judge"
# A relay whose homes are on with no judge to ask refuses every act and boots no record, so the run stops here,
# before it stops or restarts any unit.
sudo -u dfo -H bash -c "cd $APP && node infra/realm/relayPreflight.mjs --toml server/$REALM_CONFIG --env-file $REALM_DIR/secrets/relay.env --judge 127.0.0.1:$GS_JUDGE_PORT"

echo "== a backup before the deploy"
# The restarts below run the database's migrations and may move the relay's rooms, so a box that backs up
# (backup-client.sh install) takes a snapshot first, named by this commit, and a failed one stops the deploy here.
# BACKUP_SKIP=1 deploys without one, for when the store cannot be reached.
if [ -f /etc/dfo-backup/client.env ] && [ "${BACKUP_SKIP:-}" != 1 ]; then
  bash "$APP/infra/backup/backup-client.sh" deploy "$(sudo -u dfo git -C "$APP" rev-parse HEAD)"
fi

echo "== the development-mode units go"
# wrangler dev's relay and its cron timers held the same ports and files the new units take.
systemctl disable --now $REALM_UNIT-relay.service $REALM_UNIT-cron-minute.timer $REALM_UNIT-cron-hour.timer >/dev/null 2>&1 || true
rm -f /etc/systemd/system/$REALM_UNIT-relay.service /etc/systemd/system/$REALM_UNIT-cron-{minute,hour}.{service,timer}

echo "== the relay's rooms, laid out by process"
# A room's owner is its id modulo the count, so the rooms move once from wrangler dev's one directory, and
# again whenever the count changes. The copy before the first move is taken with nothing writing the state.
migrate() { sudo -u dfo -H bash -c "cd $APP && node infra/relay/relayMigrate.mjs $*"; }
laid=$(sed -n 's/.*"procs": *\([0-9]*\).*/\1/p' "$REALM_DIR/state/relay/layout.json" 2>/dev/null || true)
if [ -z "$laid" ] && [ -d "$REALM_DIR/state/v3/do/daggerfall-online-Room" ]; then
  systemctl stop $REALM_UNIT-accounts $REALM_UNIT-gs 2>/dev/null || true
  [ -d "$REALM_DIR/state.before-procs" ] || cp -a "$REALM_DIR/state" "$REALM_DIR/state.before-procs"
  migrate --from "$REALM_DIR/state/v3/do/daggerfall-online-Room" --to "$REALM_DIR/state/relay" --procs "$RELAY_PROCS"
elif [ -n "$laid" ] && [ "$laid" != "$RELAY_PROCS" ]; then
  systemctl stop $REALM_UNIT-relay.target
  migrate --to "$REALM_DIR/state/relay" --procs "$RELAY_PROCS"
fi
printf 'RELAY_PROCS=%s\nRELAY_ACCOUNTS=127.0.0.1:8787\nRELAY_JUDGE=127.0.0.1:%s\n' "$RELAY_PROCS" "$GS_JUDGE_PORT" > "$REALM_DIR/relay.conf"
chown dfo:dfo "$REALM_DIR/relay.conf"

echo "== services"
if [ -n "$VAULT_AT" ]; then
  # The account service runs on the VPS now, so its unit here goes and never starts again beside it, and the settings
  # door, which only it asks, goes with it.
  systemctl disable --now $REALM_UNIT-accounts $REALM_UNIT-settings >/dev/null 2>&1 || true
  rm -f /etc/systemd/system/$REALM_UNIT-accounts.service /etc/systemd/system/$REALM_UNIT-settings.service /etc/sudoers.d/$REALM_UNIT-settings
else
# The staff page's settings door (settingsDoor.mjs) writes a setting read at start into its file and restarts the units
# that read it. dfo may restart those three units through sudo, and nothing else. A rule visudo refuses is never laid.
door_rule=$(mktemp)
printf 'dfo ALL=(root) NOPASSWD: /usr/bin/systemctl restart %s-gs.service, /usr/bin/systemctl restart %s-relay.target, /usr/bin/systemctl restart %s-accounts.service\n' "$REALM_UNIT" "$REALM_UNIT" "$REALM_UNIT" > "$door_rule"
visudo -cqf "$door_rule"
install -m 440 -o root -g root "$door_rule" /etc/sudoers.d/$REALM_UNIT-settings
rm -f "$door_rule"
cat > /etc/systemd/system/$REALM_UNIT-settings.service <<EOF
[Unit]
Description=Daggerfall Online $REALM: the staff page's settings door
After=network-online.target
Wants=network-online.target

[Service]
User=dfo
WorkingDirectory=$APP
Environment=NODE_ENV=production
Environment=SETTINGS_DOOR_PORT=$SETTINGS_DOOR_PORT
Environment=SETTINGS_DOOR_DIR=$REALM_DIR/secrets
Environment=SETTINGS_DOOR_UNIT_PREFIX=$REALM_UNIT
Environment=SETTINGS_DOOR_RELAY_TOML=server/$REALM_CONFIG
ExecStart=/usr/local/bin/node infra/realm/settingsDoor.mjs
Restart=always
RestartSec=3

[Install]
WantedBy=multi-user.target
EOF

# The account service's supervisor reads its secrets and hands them to its worker processes alone.
cat > /etc/systemd/system/$REALM_UNIT-accounts.service <<EOF
[Unit]
Description=Daggerfall Online $REALM: the account service, a store and $ACCOUNT_PROCS workers
After=network-online.target
Wants=network-online.target

[Service]
User=dfo
WorkingDirectory=$APP
Environment=WRANGLER_SEND_METRICS=false
Environment=NODE_ENV=production
Environment=ACCOUNT_PROCS=$ACCOUNT_PROCS
Environment=ACCOUNT_CONFIG=server-account/$REALM_CONFIG
Environment=ACCOUNT_STATE=$REALM_DIR/state
Environment=ACCOUNT_RUN_DIR=$REALM_DIR/run/accounts
Environment=ACCOUNT_ENV_FILE=$REALM_DIR/secrets/account.env
Environment=ACCOUNTS_RELAY_URL=http://127.0.0.1:8400
Environment=ACCOUNT_MIGRATE=on
Environment=ACCOUNT_SETTINGS_DOOR_URL=http://127.0.0.1:$SETTINGS_DOOR_PORT
Environment=ACCOUNT_JUDGE_URL=http://127.0.0.1:$GS_JUDGE_PORT
ExecStart=/usr/local/bin/node infra/accounts/run.mjs
KillMode=control-group
TimeoutStopSec=20
Restart=always
RestartSec=3
LimitNOFILE=200000
MemoryMax=$ACCOUNTS_MEMORY_MAX

[Install]
WantedBy=multi-user.target
EOF
fi

# One unit a relay process, so each restarts alone and keeps its own log.
cat > /etc/systemd/system/$REALM_UNIT-relay@.service <<EOF
[Unit]
Description=Daggerfall Online $REALM: relay process %i
After=network-online.target
Wants=network-online.target
PartOf=$REALM_UNIT-relay.target

[Service]
User=dfo
WorkingDirectory=$APP
EnvironmentFile=$REALM_DIR/relay.conf
EnvironmentFile=$REALM_DIR/secrets/relay.env
ExecStartPre=/usr/local/bin/node infra/relay/relayConfig.mjs --proc %i --out $REALM_DIR/run/relay --state $REALM_DIR/state/relay --toml server/$REALM_CONFIG --env-file $REALM_DIR/secrets/relay.env
ExecStart=$WORKERD serve $REALM_DIR/run/relay/p%i/relay.capnp
Restart=always
RestartSec=2
TimeoutStopSec=5
LimitNOFILE=200000
MemoryMax=$RELAY_MEMORY_MAX

[Install]
WantedBy=$REALM_UNIT-relay.target
EOF
cat > /etc/systemd/system/$REALM_UNIT-relay.target <<EOF
[Unit]
Description=Daggerfall Online $REALM: every relay process

[Install]
WantedBy=multi-user.target
EOF

cat > /etc/systemd/system/$REALM_UNIT-gs.service <<EOF
[Unit]
Description=Daggerfall Online $REALM: the game server, $GS_WORKERS room workers
After=network-online.target
Wants=network-online.target

[Service]
User=dfo
WorkingDirectory=$APP
EnvironmentFile=$REALM_DIR/secrets/gs.env
Environment=NODE_ENV=production
Environment=GS_WORKERS=$GS_WORKERS
Environment=GS_HOST=127.0.0.1
Environment=GS_JUDGE_PORT=$GS_JUDGE_PORT
Environment=GS_ENFORCE=$GS_ENFORCE
Environment=GS_FOES=$GS_FOES
Environment=GS_VITALS=$GS_VITALS
Environment=GS_CHARACTERS=$GS_CHARACTERS
Environment=GS_GRANT_AUDIENCE=$REALM_GRANT_AUDIENCE
Environment=GS_HOME_URL=http://127.0.0.1:8400
Environment=GS_FEED_DIR=$REALM_DIR/state/gs-feed
ExecStart=/usr/local/bin/node game-server/src/gameServer.js
Restart=always
RestartSec=3
# a stop drains each room worker (pool.js DRAIN_WAIT_MS) and the feeds (grantFeed.js FEED_DRAIN_MS) in seconds
TimeoutStopSec=30
LimitNOFILE=200000

[Install]
WantedBy=multi-user.target
EOF

systemctl daemon-reload
for u in /etc/systemd/system/$REALM_UNIT-relay.target.wants/$REALM_UNIT-relay@*.service; do
  [ -e "$u" ] || continue
  n=${u##*@}; n=${n%.service}
  [ "$n" -lt "$RELAY_PROCS" ] || systemctl disable --now "$REALM_UNIT-relay@$n.service" >/dev/null 2>&1
done
for n in $(seq 0 $((RELAY_PROCS - 1))); do systemctl enable "$REALM_UNIT-relay@$n.service" >/dev/null 2>&1; done
# the settings door runs beside the account service, which alone asks it
LOCAL_ACCOUNTS=$([ -n "$VAULT_AT" ] || echo $REALM_UNIT-accounts $REALM_UNIT-settings)
systemctl enable $REALM_UNIT-relay.target $LOCAL_ACCOUNTS $REALM_UNIT-gs >/dev/null 2>&1

echo "== what restarts"
# Each service's code as this checkout holds it, against the record of what it last started with.
RUNNING_DIR=$REALM_DIR/running
install -d -m 755 -o root -g root "$RUNNING_DIR"
declare -A RUNNING_NOW=()
while read -r service fingerprint; do RUNNING_NOW[$service]=$fingerprint; done < <(sudo -u dfo -H bash -c "cd $APP && node infra/realm/runningCode.mjs")
units_of() { # service
  case $1 in
    relay) for n in $(seq 0 $((RELAY_PROCS - 1))); do printf '%s\n' "$REALM_UNIT-relay@$n.service"; done ;;
    accounts) printf '%s\n' "$REALM_UNIT-accounts.service" ;;
    gs) printf '%s\n' "$REALM_UNIT-gs.service" ;;
  esac
}
every_unit_active() { # service
  local unit
  for unit in $(units_of "$1"); do systemctl is-active --quiet "$unit" || return 1; done
}
RESTARTING=()
for service in relay accounts gs; do
  [ "$service" != accounts ] || [ -z "$VAULT_AT" ] || continue
  why=
  if [ "$RESTART" = all ]; then
    why="RESTART=all"
  elif [ "$service" = relay ] && [ "$RELAY_FORCE" = 1 ]; then
    why="RELAY_FORCE=1"
  elif ! every_unit_active "$service"; then
    why="it is not running"
  elif [ "${RUNNING_NOW[$service]:-unknown}" = unknown ]; then
    why="what it runs cannot be told"
  elif [ "$(cat "$RUNNING_DIR/$service" 2>/dev/null)" != "${RUNNING_NOW[$service]}" ]; then
    why="its code changed"
  elif [ "${SETTINGS_BEFORE[$service]}" != "$(settings_print "$service")" ]; then
    why="its settings changed"
  fi
  if [ -n "$why" ]; then
    RESTARTING+=("$service")
    echo "$service restarts: $why"
  else
    echo "$service keeps running: neither its code nor its settings changed"
  fi
done
restarting() { [[ " ${RESTARTING[*]} " == *" $1 "* ]]; }
# Every edit is in, so the staff page's door may save again, through a wait below too.
[ -n "$VAULT_AT" ] || systemctl start $REALM_UNIT-settings

# A relay that serves players restarts once no siege is live and every breach stands between trials (relay-hold.sh),
# and the others wait with it, so the account service never signs ahead of the relay that checks it. RELAY_FORCE=1
# skips the wait, and its stamp voids each breach opened before it. An unforced restart takes an old stamp off.
relay_stamp() { # the stamp's moment in milliseconds, or nothing to take it off
  sudo -u dfo -H env F="$REALM_DIR/secrets/relay.env" V="$1" bash -euo pipefail -c 'sed -i "/^EG_VOID_BEFORE=/d" "$F"; [ -z "$V" ] || printf "EG_VOID_BEFORE=%s\n" "$V" >> "$F"'
}
if restarting relay; then
  if [ "$RELAY_FORCE" = 1 ]; then
    relay_stamp "$(date +%s%3N)"
  else
    relay_stamp ''
    if systemctl is-active --quiet $(units_of relay); then APP=$APP bash "$APP/infra/realm/relay-hold.sh"; fi
  fi
fi

# Players hear that a restart is coming, and later that it is done (server/src/restartNotice.js). The relay is the
# Relay; the game server and the account service are the Server. The vault's key goes to curl on stdin, so it is never
# on a command line. A relay that does not answer tells nobody, and the run goes on.
RESTART_WHAT=
if restarting relay && { restarting gs || restarting accounts; }; then
  RESTART_WHAT=both
elif restarting relay; then
  RESTART_WHAT=relay
elif restarting gs || restarting accounts; then
  RESTART_WHAT=server
fi
tell_players() { # the word's JSON; prints the door's answer, or nothing when the relay did not answer
  local key
  key=$(sed -n 's/^VAULT_KEY=//p' "$REALM_DIR/secrets/relay.env" | tail -1)
  printf 'x-dfo-vault-key: %s\n' "$key" | curl -sS -m 10 -H @- -H 'content-type: application/json' --data-binary "$1" http://127.0.0.1:8400/v1/restart 2>/dev/null || true
}
told_count() { # the door's answer; prints how many sockets the hub told, 0 for none
  local n
  n=$(printf '%s' "$1" | sed -n 's/.*"n":\([0-9]*\).*/\1/p')
  echo "${n:-0}"
}
PLAYERS_TOLD=0
if [ -n "$RESTART_WHAT" ] && [ "$RESTART_TELL_S" != 0 ]; then
  echo "== telling players the $RESTART_WHAT is being updated"
  said=$(tell_players "{\"s\":$RESTART_TELL_S,\"w\":\"$RESTART_WHAT\"}")
  PLAYERS_TOLD=$(told_count "$said")
  echo "the relay said: ${said:-nothing}"
  if [ "$PLAYERS_TOLD" -gt 0 ]; then
    echo "waiting $RESTART_TELL_S s, so each page can save"
    sleep "$RESTART_TELL_S"
  fi
fi

if restarting accounts; then systemctl restart $REALM_UNIT-accounts; fi
if restarting gs; then systemctl restart $REALM_UNIT-gs; fi
# Every relay process is PartOf the target, so this restarts them all.
if restarting relay; then systemctl restart $REALM_UNIT-relay.target; fi

echo "== caddy"
upstreams() { # first port, count
  local out=""
  for i in $(seq 0 $(($2 - 1))); do out+=" 127.0.0.1:$(($1 + i))"; done
  echo "$out"
}
RELAYS=$(upstreams 8400 "$RELAY_PROCS")
ACCOUNTS=$(upstreams 8801 "$ACCOUNT_PROCS")
# One failed request takes a worker out for a while. Across the line the VPS's Caddy spreads the requests over
# its workers, so this box sends them all to one address, which must never be taken out. The account service
# reaches the relay over the line at this box's line address.
ACCOUNT_FAIL="fail_duration 10s"
# How long a player's socket outlives a Caddy reload before it is closed: it ends sooner by itself, when the player
# leaves or the relay restarts, so a config change drops nobody at once.
STREAM_CLOSE_DELAY=1h
RELAY_LINK=""
if [ -n "$VAULT_AT" ]; then
  ACCOUNTS=" $VAULT_AT"
  ACCOUNT_FAIL=""
  RELAY_LINK=$(printf 'http://:8400 {\n\tbind %s\n\treverse_proxy%s {\n\t\tlb_policy least_conn\n\t\tlb_try_duration 5s\n\t\thealth_uri /health\n\t\thealth_interval 5s\n\t\tstream_close_delay %s\n\t}\n}' "$LINK_SELF" "$RELAYS" "$STREAM_CLOSE_DELAY")
fi
# A request names its own address only from LOAD_FROM with the load key; every other is set to its peer's.
# Caddy reads the key from its own environment, so the key is never in the Caddyfile.
LOAD_ENV=$REALM_DIR/secrets/load.env
OWN_ADDRESS="request_header X-DFO-Load-Ip {remote_host}"
if [ -n "$LOAD_FROM" ]; then
  [ -f "$LOAD_ENV" ] || (umask 077 && printf 'DFO_LOAD_KEY=%s\n' "$(openssl rand -hex 32)" > "$LOAD_ENV")
  mkdir -p /etc/systemd/system/caddy.service.d
  printf '[Service]\nEnvironmentFile=-%s\n' "$LOAD_ENV" > /etc/systemd/system/caddy.service.d/dfo-load.conf
  systemctl daemon-reload
  OWN_ADDRESS=$(printf '@notload not {\n\t\tremote_ip %s\n\t\theader X-DFO-Load-Key {$DFO_LOAD_KEY}\n\t}\n\trequest_header @notload X-DFO-Load-Ip {remote_host}' "${LOAD_FROM//,/ }")
fi
# The account service keys its sign-in line and address limits on CF-Connecting-IP, which only Caddy can set.
# The 127.0.0.1:8787 site is how the relay and the game server reach the account service. It answers any host,
# since the relay's binding names its own (https://vault for a home's commit), and a site named by its address
# answers only that address. It names no address: those calls are the realm's own, as Cloudflare's bindings were,
# so no player's address limit counts every home's commit together.
CADDY_BEFORE=$(caddy_said)
cat > /etc/caddy/Caddyfile <<EOF
(runtime_closed) {
	@runtime path /__* /cdn-cgi/*
	respond @runtime 404
}

$ACCOUNTS_HOST {
	import runtime_closed
	@store path /v1/store/*
	respond @store 404
	$OWN_ADDRESS
	reverse_proxy$ACCOUNTS {
		lb_policy least_conn
		lb_try_duration 5s
		$ACCOUNT_FAIL
		health_uri /v1/health
		health_interval 5s
		header_up CF-Connecting-IP {http.request.header.X-DFO-Load-Ip}
		header_up -X-DFO-Load-Ip
		header_up -X-DFO-Load-Key
	}
}

http://:8787 {
	bind 127.0.0.1
	reverse_proxy$ACCOUNTS {
		lb_policy least_conn
		lb_try_duration 5s
		header_up -CF-Connecting-IP
	}
}

$RELAY_HOST {
	import runtime_closed
	reverse_proxy$RELAYS {
		lb_policy least_conn
		lb_try_duration 5s
		health_uri /health
		health_interval 5s
		stream_close_delay $STREAM_CLOSE_DELAY
	}
}

$GAME_SERVER_HOST {
	reverse_proxy 127.0.0.1:8790 {
		stream_close_delay $STREAM_CLOSE_DELAY
	}
}

$RELAY_LINK

# What else this box serves writes its own site here, as realm-page.sh writes the page's.
import sites/*.caddy
EOF
mkdir -p /etc/caddy/sites
(set -a &&{ [ ! -f "$LOAD_ENV" ] || . "$LOAD_ENV"; } && caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile 2>&1 | tail -1)
caddy_reload_if_changed "$CADDY_BEFORE"

echo "== waiting for the services"
relay_processes_up() {
  local n count=0
  for n in $(seq 0 $((RELAY_PROCS - 1))); do
    [ "$(curl -s -o /dev/null -m 2 -w '%{http_code}' "http://127.0.0.1:$((8400 + n))/health" || true)" != 200 ] || count=$((count + 1))
  done
  echo "$count"
}
for i in $(seq 1 90); do
  a=$(curl -s -o /dev/null -m 2 -w '%{http_code}' http://127.0.0.1:8787/v1/health || true)
  up=$(relay_processes_up)
  [ "$a" = 200 ] && [ "$up" = "$RELAY_PROCS" ] && break
  sleep 2
done
echo "accounts $a, relay processes up $up of $RELAY_PROCS"
# The game server says on 127.0.0.1 how many of its room workers are up (game-server/src/health.js), 200 once all are.
g=000
gs=
for i in $(seq 1 60); do
  gs=$(curl -s -m 2 -w ' %{http_code}' http://127.0.0.1:8790/health || true)
  g=${gs##* }
  [ "$g" = 200 ] && break
  sleep 2
done
echo "game server: ${gs:-no answer}"
systemctl is-active $LOCAL_ACCOUNTS $REALM_UNIT-gs caddy
journalctl -u $REALM_UNIT-gs -n 3 --no-pager | cut -c1-150
if [ "$g" != 200 ]; then
  echo "== FAILED: the game server's room workers were not all up within two minutes: ${gs:-no answer}" >&2
  exit 1
fi
if [ "$a" != 200 ] || [ "$up" != "$RELAY_PROCS" ]; then
  echo "== FAILED: the account service answered $a, and $up of $RELAY_PROCS relay processes were up, within three minutes" >&2
  exit 1
fi
# What each restarted service runs now, for the next run to measure against. A start that failed above leaves its
# record as it was, so the next run restarts it again.
for service in "${RESTARTING[@]}"; do printf '%s\n' "${RUNNING_NOW[$service]:-unknown}" > "$RUNNING_DIR/$service"; done

# Every service answers, so the players told of the restart hear that it is done. The hub says it again to each page
# that comes back over the next few minutes, since a restarted relay dropped them all.
if [ "$PLAYERS_TOLD" -gt 0 ]; then
  echo "== telling players the $RESTART_WHAT has been updated"
  said=$(tell_players "{\"done\":true,\"w\":\"$RESTART_WHAT\"}")
  echo "the relay said: ${said:-nothing}"
fi

# Live's bot answers at the realm's accounts name, as Cloudflare's deploy points it each time. The services are up
# whatever Discord says, so a refusal is only reported: Discord refuses until that name points at this box.
if [ "$REALM" = live ] && [ -z "$VAULT_AT" ]; then
  echo "== the Discord bot"
  bash "$APP/infra/realm/discord-point.sh" || echo "== Discord was not pointed at $ACCOUNTS_HOST: run discord-point.sh once it answers here"
fi
