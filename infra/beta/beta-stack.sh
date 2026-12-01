#!/bin/bash
# The beta's relay and game server on the dedicated box, and its account service here too unless VAULT_AT names the
# one across the line (vault-stack.sh on the VPS, over box-link.sh). Safe to run again: keys and data stay.
# The counts split the box's 64 threads: the game server's room workers, the relay's processes and, when it runs
# here, the account service's workers, with the rest left to the game server's main thread, Caddy and the OS.
set -euo pipefail
APP=/srv/dfo/app
BETA=/srv/dfo/beta
RELAY_PROCS=${RELAY_PROCS:-16}
ACCOUNT_PROCS=${ACCOUNT_PROCS:-8}
GS_WORKERS=${GS_WORKERS:-24}
# The beta judges: the shadow puts a flagged body back and the game server runs each dungeon's foes. Both are on
# unless the caller says otherwise, so a re-run keeps them. The relay's config follows GS_FOES (betaConfigs.mjs).
# GS_VITALS is how those dungeons count a player's health: enforce cuts a rise it cannot account for and calls a
# death at 0; measure only logs, for a local check.
GS_ENFORCE=${GS_ENFORCE:-1}
GS_FOES=${GS_FOES:-1}
# A GS_VITALS the staff page saved stands in the game server's file over the unit's (settingsDoor.mjs), so one the
# caller names is written there too.
GS_VITALS_SAID=${GS_VITALS:-}
case "$GS_VITALS_SAID" in '' | measure | enforce | all) ;; *) echo "GS_VITALS is measure, enforce or all, not $GS_VITALS_SAID"; exit 1 ;; esac
GS_VITALS=${GS_VITALS:-enforce}
# GS_CHARACTERS=load holds each realm character that joins in the game server's memory, read from the database
# through the account service's door (game-server/src/live/characterHost.js). Nothing is saved from it yet.
GS_CHARACTERS=${GS_CHARACTERS:-load}
# The game server's judge of the realm acts listens on 127.0.0.1 at this port, and the relay's homes ask it there.
GS_JUDGE_PORT=${GS_JUDGE_PORT:-8791}
# The staff page's settings door listens on 127.0.0.1 at this port while the account service runs here.
SETTINGS_DOOR_PORT=${SETTINGS_DOOR_PORT:-8792}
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
# Whether the game server seats a page of the build it runs alone (game-server/src/pageGate.js): on names this
# checkout's commit in GS_BUILD, again on every run while it is on, and off takes the name out, so a page of any build
# is seated. Left unset, the game server's file keeps what it holds; with none there, off.
PAGE_GATE=${PAGE_GATE:-}
case "$PAGE_GATE" in '' | off | on) ;; *) echo "PAGE_GATE is off or on, not $PAGE_GATE"; exit 1 ;; esac
WORKERD=$APP/server/node_modules/@cloudflare/workerd-linux-64/bin/workerd
# Keys made here and no account file left: the account service moved across the line, and its data with it.
if [ -z "$VAULT_AT" ] && [ -f "$BETA/secrets/relay.env" ] && [ ! -f "$BETA/secrets/account.env" ]; then
  echo "the account service runs across the line: set VAULT_AT=10.66.0.2:8787"
  exit 1
fi

echo "== keys and configs"
# The settings door writes the env files this run edits, so it is stopped while the run edits them: no save lands
# between the run's own edits. However the run ends, the door is started again, so a run that stops early leaves it
# as it found it.
systemctl stop dfo-beta-settings >/dev/null 2>&1 || true
trap 'systemctl start dfo-beta-settings >/dev/null 2>&1 || true' EXIT
sudo -u dfo -H env CHAR_HOME="$CHAR_HOME" GS_FOES="$GS_FOES" OWN_MODE="$OWN_MODE" CLAIMS="$CLAIMS" MOVES="$MOVES" EVENT_KILLS="$EVENT_KILLS" GS_REACH="$GS_REACH" GS_FOE_SPELLS="$GS_FOE_SPELLS" GS_HELD_SWINGS="$GS_HELD_SWINGS" GS_RISE="$GS_RISE" GS_GRANTS="$GS_GRANTS" bash -euo pipefail <<'AS_DFO'
APP=/srv/dfo/app
BETA=/srv/dfo/beta
cd "$APP"
mkdir -p "$BETA/state" "$BETA/secrets" "$BETA/run"
chmod 700 "$BETA/secrets"
umask 077
# The relay's file is the one that stays on this box, so it says whether the keys were made.
if [ ! -f "$BETA/secrets/relay.env" ]; then
  mapfile -t id < <(node tools/mintIdentityKeys.mjs --pipe)
  mapfile -t gate < <(node tools/mintGateKeys.mjs --pipe)
  printf 'IDENTITY_PRIVATE_KEY=%s\nIDENTITY_PUBLIC_KEY=%s\nGATE_PUBLIC_KEY=%s\n' "${id[0]}" "${id[1]}" "${gate[1]}" > "$BETA/secrets/account.env"
  printf 'IDENTITY_PUBLIC_KEY=%s\nGATE_SIGNING_KEY=%s\n' "${id[1]}" "${gate[0]}" > "$BETA/secrets/relay.env"
  printf 'IDENTITY_PUBLIC_KEY=%s\nGS_ACCOUNT_URL=http://127.0.0.1:8787\nGS_PORT=8790\nARENA2_PATH=/srv/dfo/dfdata/arena2\n' "${id[1]}" > "$BETA/secrets/gs.env"
fi
# The relay's processes prove themselves to each other with this key.
grep -q '^RELAY_PEER_KEY=' "$BETA/secrets/relay.env" || printf 'RELAY_PEER_KEY=%s\n' "$(openssl rand -hex 32)" >> "$BETA/secrets/relay.env"
# The homes prove themselves to the vault with this key. The account service needs the same one.
grep -q '^VAULT_KEY=' "$BETA/secrets/relay.env" || printf 'VAULT_KEY=%s\n' "$(openssl rand -hex 32)" >> "$BETA/secrets/relay.env"
if [ -f "$BETA/secrets/account.env" ] && ! grep -q '^VAULT_KEY=' "$BETA/secrets/account.env"; then
  grep '^VAULT_KEY=' "$BETA/secrets/relay.env" >> "$BETA/secrets/account.env"
fi
# The relay seals each player's relay id for the game server with this key (src/net/gsPass.js), and the game server
# opens it with the same one. The game server's copy is written again from the relay's on every run.
grep -q '^GS_PASS_KEY=.' "$BETA/secrets/relay.env" || { sed -i '/^GS_PASS_KEY=/d' "$BETA/secrets/relay.env"; printf 'GS_PASS_KEY=%s\n' "$(openssl rand -hex 32)" >> "$BETA/secrets/relay.env"; }
sed -i '/^GS_PASS_KEY=/d' "$BETA/secrets/gs.env"
grep '^GS_PASS_KEY=.' "$BETA/secrets/relay.env" >> "$BETA/secrets/gs.env"
# The relay's homes ask the game server's judge of the realm acts with this key, and the judge hears nothing without
# it. The game server's copy is written again from the relay's on every run.
grep -q '^GS_JUDGE_KEY=.' "$BETA/secrets/relay.env" || { sed -i '/^GS_JUDGE_KEY=/d' "$BETA/secrets/relay.env"; printf 'GS_JUDGE_KEY=%s\n' "$(openssl rand -hex 32)" >> "$BETA/secrets/relay.env"; }
sed -i '/^GS_JUDGE_KEY=/d' "$BETA/secrets/gs.env"
grep '^GS_JUDGE_KEY=.' "$BETA/secrets/relay.env" >> "$BETA/secrets/gs.env"
# The judge prices a voyage by the sea's Tide, which turns on the Season and the seats. Both are settings in the
# account service's config, and the game server's copy is written again from it on every run.
sed -i '/^SEASON_ZERO_WEEK=/d; /^SEATS_OPEN=/d' "$BETA/secrets/gs.env"
node infra/beta/betaConfigs.mjs --tide >> "$BETA/secrets/gs.env"
# The game server signs what its rooms grant with this key, and the account service checks it with the public half.
# Across the line the half goes to the VPS through grant-key.sh, never through a file elsewhere. A pair is made
# again only where no private half stands, and a mint that fails stops the run with nothing written.
if ! grep -q '^GS_GRANT_KEY=.' "$BETA/secrets/gs.env"; then
  mapfile -t grant < <(node tools/mintGateKeys.mjs --pipe)
  if [ -z "${grant[0]:-}" ] || [ -z "${grant[1]:-}" ]; then
    echo "the game server's grant key was not minted: nothing written"
    exit 1
  fi
  sed -i '/^GS_GRANT_KEY=/d; /^GS_GRANT_PUBLIC_KEY=/d' "$BETA/secrets/gs.env"
  printf 'GS_GRANT_KEY=%s\nGS_GRANT_PUBLIC_KEY=%s\n' "${grant[0]}" "${grant[1]}" >> "$BETA/secrets/gs.env"
  if [ -f "$BETA/secrets/account.env" ]; then sed -i '/^GS_GRANT_PUBLIC_KEY=/d' "$BETA/secrets/account.env"; fi
fi
if [ -f "$BETA/secrets/account.env" ] && ! grep -q '^GS_GRANT_PUBLIC_KEY=.' "$BETA/secrets/account.env"; then
  sed -i '/^GS_GRANT_PUBLIC_KEY=/d' "$BETA/secrets/account.env"
  grep '^GS_GRANT_PUBLIC_KEY=.' "$BETA/secrets/gs.env" >> "$BETA/secrets/account.env"
fi
# The relay's homes check what the game server decides for them (src/net/gsEvLaw.js) with the same public half, signed
# for the beta. Both are written again from the game server's on every run.
sed -i '/^GS_GRANT_PUBLIC_KEY=/d; /^GS_GRANT_AUDIENCE=/d' "$BETA/secrets/relay.env"
grep '^GS_GRANT_PUBLIC_KEY=.' "$BETA/secrets/gs.env" >> "$BETA/secrets/relay.env"
printf 'GS_GRANT_AUDIENCE=beta\n' >> "$BETA/secrets/relay.env"
sed -i '/^OWN_MODE=/d' "$BETA/secrets/relay.env"
printf 'OWN_MODE=%s\n' "$OWN_MODE" >> "$BETA/secrets/relay.env"
# the homes' switch moves only when the caller names it, so a deploy keeps what the staff page saved; a new file is on
if [ -n "$CHAR_HOME" ] || ! grep -q '^CHAR_HOME=' "$BETA/secrets/relay.env"; then
  sed -i '/^CHAR_HOME=/d' "$BETA/secrets/relay.env"
  printf 'CHAR_HOME=%s\n' "${CHAR_HOME:-on}" >> "$BETA/secrets/relay.env"
fi
# The staff page's settings door hears the account service by this key (settingsDoor.mjs), kept in the service's file.
if [ -f "$BETA/secrets/account.env" ] && ! grep -q '^SETTINGS_DOOR_KEY=.' "$BETA/secrets/account.env"; then
  printf 'SETTINGS_DOOR_KEY=%s\n' "$(openssl rand -hex 32)" >> "$BETA/secrets/account.env"
fi
# the claims and moves settings move only when the caller names one, so a deploy that says nothing keeps them
if [ -n "$CLAIMS" ]; then
  sed -i '/^CLAIMS=/d' "$BETA/secrets/relay.env"
  printf 'CLAIMS=%s\n' "$CLAIMS" >> "$BETA/secrets/relay.env"
fi
if [ -n "$MOVES" ]; then
  sed -i '/^MOVES=/d' "$BETA/secrets/relay.env"
  printf 'MOVES=%s\n' "$MOVES" >> "$BETA/secrets/relay.env"
fi
if [ -n "$EVENT_KILLS" ]; then
  sed -i '/^EVENT_KILLS=/d' "$BETA/secrets/relay.env"
  printf 'EVENT_KILLS=%s\n' "$EVENT_KILLS" >> "$BETA/secrets/relay.env"
fi
# the reach is one word for the relay and the game server, written for both or for neither
if [ -n "$GS_REACH" ]; then
  sed -i '/^GS_REACH=/d' "$BETA/secrets/relay.env" "$BETA/secrets/gs.env"
  printf 'GS_REACH=%s\n' "$GS_REACH" >> "$BETA/secrets/relay.env"
  printf 'GS_REACH=%s\n' "$GS_REACH" >> "$BETA/secrets/gs.env"
fi
if [ -n "$GS_FOE_SPELLS" ]; then
  sed -i '/^GS_FOE_SPELLS=/d' "$BETA/secrets/gs.env"
  printf 'GS_FOE_SPELLS=%s\n' "$GS_FOE_SPELLS" >> "$BETA/secrets/gs.env"
fi
if [ -n "$GS_HELD_SWINGS" ]; then
  sed -i '/^GS_HELD_SWINGS=/d' "$BETA/secrets/gs.env"
  printf 'GS_HELD_SWINGS=%s\n' "$GS_HELD_SWINGS" >> "$BETA/secrets/gs.env"
fi
if [ -n "$GS_RISE" ]; then
  sed -i '/^GS_RISE=/d' "$BETA/secrets/gs.env"
  printf 'GS_RISE=%s\n' "$GS_RISE" >> "$BETA/secrets/gs.env"
fi
if [ -n "$GS_GRANTS" ]; then
  sed -i '/^GS_GRANTS=/d' "$BETA/secrets/gs.env"
  printf 'GS_GRANTS=%s\n' "$GS_GRANTS" >> "$BETA/secrets/gs.env"
fi
# The game server reads a spawn's grant with the public half of the relay's receipt key. It is worked out from the
# relay's own key on every run and never printed. A key that cannot be read leaves the value empty, and the game
# server then asks for no grant and says so as it starts.
sed -i '/^GS_SPAWN_KEY=/d' "$BETA/secrets/gs.env"
printf 'GS_SPAWN_KEY=%s\n' "$(grep '^GATE_SIGNING_KEY=' "$BETA/secrets/relay.env" | cut -d= -f2- | node tools/gatePublicKey.mjs)" >> "$BETA/secrets/gs.env"
node infra/beta/betaConfigs.mjs --relay "$(grep '^IDENTITY_PUBLIC_KEY=' "$BETA/secrets/relay.env" | cut -d= -f2-)"
grep -qx 'wrangler.beta.toml' .git/info/exclude || echo 'wrangler.beta.toml' >> .git/info/exclude
AS_DFO
# GS_DECLARED is the game server's alone to read, written as dfo only when the caller names it
if [ -n "$GS_DECLARED" ]; then
  sudo -u dfo -H env GS_DECLARED="$GS_DECLARED" bash -euo pipefail -c 'sed -i "/^GS_DECLARED=/d" /srv/dfo/beta/secrets/gs.env; printf "GS_DECLARED=%s\n" "$GS_DECLARED" >> /srv/dfo/beta/secrets/gs.env'
fi
# GS_MEMORY is the game server's alone to read, written the same way
if [ -n "$GS_MEMORY" ]; then
  sudo -u dfo -H env GS_MEMORY="$GS_MEMORY" bash -euo pipefail -c 'sed -i "/^GS_MEMORY=/d" /srv/dfo/beta/secrets/gs.env; printf "GS_MEMORY=%s\n" "$GS_MEMORY" >> /srv/dfo/beta/secrets/gs.env'
fi
# GS_PLACES is the game server's alone to read, written as dfo only when the caller names it
if [ -n "$GS_PLACES" ]; then
  sudo -u dfo -H env GS_PLACES="$GS_PLACES" bash -euo pipefail -c 'sed -i "/^GS_PLACES=/d" /srv/dfo/beta/secrets/gs.env; printf "GS_PLACES=%s\n" "$GS_PLACES" >> /srv/dfo/beta/secrets/gs.env'
fi
# GS_CELL_PACE is the game server's alone to read, written the same way
if [ -n "$GS_CELL_PACE" ]; then
  sudo -u dfo -H env GS_CELL_PACE="$GS_CELL_PACE" bash -euo pipefail -c 'sed -i "/^GS_CELL_PACE=/d" /srv/dfo/beta/secrets/gs.env; printf "GS_CELL_PACE=%s\n" "$GS_CELL_PACE" >> /srv/dfo/beta/secrets/gs.env'
fi
# GS_STAND_FAR is the game server's alone to read, written the same way
if [ -n "$GS_STAND_FAR" ]; then
  sudo -u dfo -H env GS_STAND_FAR="$GS_STAND_FAR" bash -euo pipefail -c 'sed -i "/^GS_STAND_FAR=/d" /srv/dfo/beta/secrets/gs.env; printf "GS_STAND_FAR=%s\n" "$GS_STAND_FAR" >> /srv/dfo/beta/secrets/gs.env'
fi
# GS_AHEAD_M is the game server's alone to read, written the same way
if [ -n "$GS_AHEAD_M" ]; then
  sudo -u dfo -H env GS_AHEAD_M="$GS_AHEAD_M" bash -euo pipefail -c 'sed -i "/^GS_AHEAD_M=/d" /srv/dfo/beta/secrets/gs.env; printf "GS_AHEAD_M=%s\n" "$GS_AHEAD_M" >> /srv/dfo/beta/secrets/gs.env'
fi
# Each law the caller names is written as dfo into the file of the side that reads it, and stays for later runs.
# The account service's file is this box's only while the service runs here: across the line, vault-stack.sh names
# the service's laws on the VPS.
while read -r name file takes; do
  said=${!name:-}
  [ "$file" != account.env ] || [ -z "${VAULT_AT:-}" ] || continue
  if [ -n "$said" ]; then
    sudo -u dfo -H env N="$name" V="$said" F="$BETA/secrets/$file" bash -euo pipefail -c 'sed -i "/^$N=/d" "$F"; printf "%s=%s\n" "$N" "$V" >> "$F"' < /dev/null
  fi
done <<< "$LAWS"
# A setting the staff page saved stands in its file over the deploy's config or unit (settingsDoor.mjs), so one the
# caller names is written into that file too and is the one that runs.
if [ -n "$GS_VITALS_SAID" ]; then
  sudo -u dfo -H env V="$GS_VITALS_SAID" bash -euo pipefail -c 'sed -i "/^GS_VITALS=/d" /srv/dfo/beta/secrets/gs.env; printf "GS_VITALS=%s\n" "$V" >> /srv/dfo/beta/secrets/gs.env'
fi
if [ -z "$VAULT_AT" ]; then
  for said in "OWN_MODE=$OWN_MODE_SAID" "EVENT_KILLS=$EVENT_KILLS"; do
    [ -n "${said#*=}" ] || continue
    sudo -u dfo -H env N="${said%%=*}" V="${said#*=}" F="$BETA/secrets/account.env" bash -euo pipefail -c 'sed -i "/^$N=/d" "$F"; printf "%s=%s\n" "$N" "$V" >> "$F"' < /dev/null
  done
fi
# GS_BUILD is the game server's alone to read: the commit it runs, said as dfo, which owns the checkout
sudo -u dfo -H env PAGE_GATE="$PAGE_GATE" bash -euo pipefail -c 'f=/srv/dfo/beta/secrets/gs.env; on=$PAGE_GATE; if [ -z "$on" ]; then if grep -q "^GS_BUILD=" "$f"; then on=on; else on=off; fi; fi; sed -i "/^GS_BUILD=/d" "$f"; if [ "$on" = on ]; then printf "GS_BUILD=%s\n" "$(git -C /srv/dfo/app rev-parse HEAD)" >> "$f"; fi'

echo "== the relay's judge"
# A relay whose homes are on with no judge to ask refuses every act and boots no record, so the run stops here,
# before it stops or restarts any unit.
sudo -u dfo -H bash -c "cd $APP && node infra/beta/relayPreflight.mjs --toml server/wrangler.beta.toml --env-file $BETA/secrets/relay.env --judge 127.0.0.1:$GS_JUDGE_PORT"

echo "== a backup before the deploy"
# The restarts below run the database's migrations and may move the relay's rooms, so a box that backs up
# (backup-client.sh install) takes a snapshot first, named by this commit, and a failed one stops the deploy here.
# BACKUP_SKIP=1 deploys without one, for when the store cannot be reached.
if [ -f /etc/dfo-backup/client.env ] && [ "${BACKUP_SKIP:-}" != 1 ]; then
  bash "$APP/infra/backup/backup-client.sh" deploy "$(sudo -u dfo git -C "$APP" rev-parse HEAD)"
fi

echo "== the development-mode units go"
# wrangler dev's relay and its cron timers held the same ports and files the new units take.
systemctl disable --now dfo-beta-relay.service dfo-beta-cron-minute.timer dfo-beta-cron-hour.timer >/dev/null 2>&1 || true
rm -f /etc/systemd/system/dfo-beta-relay.service /etc/systemd/system/dfo-beta-cron-{minute,hour}.{service,timer}

echo "== the relay's rooms, laid out by process"
# A room's owner is its id modulo the count, so the rooms move once from wrangler dev's one directory, and
# again whenever the count changes. The copy before the first move is taken with nothing writing the state.
migrate() { sudo -u dfo -H bash -c "cd $APP && node infra/relay/relayMigrate.mjs $*"; }
laid=$(sed -n 's/.*"procs": *\([0-9]*\).*/\1/p' "$BETA/state/relay/layout.json" 2>/dev/null || true)
if [ -z "$laid" ] && [ -d "$BETA/state/v3/do/daggerfall-online-Room" ]; then
  systemctl stop dfo-beta-accounts dfo-beta-gs 2>/dev/null || true
  [ -d "$BETA/state.before-procs" ] || cp -a "$BETA/state" "$BETA/state.before-procs"
  migrate --from "$BETA/state/v3/do/daggerfall-online-Room" --to "$BETA/state/relay" --procs "$RELAY_PROCS"
elif [ -n "$laid" ] && [ "$laid" != "$RELAY_PROCS" ]; then
  systemctl stop dfo-beta-relay.target
  migrate --to "$BETA/state/relay" --procs "$RELAY_PROCS"
fi
printf 'RELAY_PROCS=%s\nRELAY_ACCOUNTS=127.0.0.1:8787\nRELAY_JUDGE=127.0.0.1:%s\n' "$RELAY_PROCS" "$GS_JUDGE_PORT" > "$BETA/relay.conf"
chown dfo:dfo "$BETA/relay.conf"

echo "== services"
if [ -n "$VAULT_AT" ]; then
  # The account service runs on the VPS now, so its unit here goes and never starts again beside it, and the settings
  # door, which only it asks, goes with it.
  systemctl disable --now dfo-beta-accounts dfo-beta-settings >/dev/null 2>&1 || true
  rm -f /etc/systemd/system/dfo-beta-accounts.service /etc/systemd/system/dfo-beta-settings.service /etc/sudoers.d/dfo-beta-settings
else
# The staff page's settings door (settingsDoor.mjs) writes a setting read at start into its file and restarts the units
# that read it. dfo may restart those three units through sudo, and nothing else. A rule visudo refuses is never laid.
door_rule=$(mktemp)
printf 'dfo ALL=(root) NOPASSWD: /usr/bin/systemctl restart dfo-beta-gs.service, /usr/bin/systemctl restart dfo-beta-relay.target, /usr/bin/systemctl restart dfo-beta-accounts.service\n' > "$door_rule"
visudo -cqf "$door_rule"
install -m 440 -o root -g root "$door_rule" /etc/sudoers.d/dfo-beta-settings
rm -f "$door_rule"
cat > /etc/systemd/system/dfo-beta-settings.service <<EOF
[Unit]
Description=Daggerfall Online beta: the staff page's settings door
After=network-online.target
Wants=network-online.target

[Service]
User=dfo
WorkingDirectory=$APP
Environment=NODE_ENV=production
Environment=SETTINGS_DOOR_PORT=$SETTINGS_DOOR_PORT
Environment=SETTINGS_DOOR_DIR=$BETA/secrets
ExecStart=/usr/local/bin/node infra/beta/settingsDoor.mjs
Restart=always
RestartSec=3

[Install]
WantedBy=multi-user.target
EOF

# The account service's supervisor reads its secrets and hands them to its worker processes alone.
cat > /etc/systemd/system/dfo-beta-accounts.service <<EOF
[Unit]
Description=Daggerfall Online beta: the account service, a store and $ACCOUNT_PROCS workers
After=network-online.target
Wants=network-online.target

[Service]
User=dfo
WorkingDirectory=$APP
Environment=WRANGLER_SEND_METRICS=false
Environment=NODE_ENV=production
Environment=ACCOUNT_PROCS=$ACCOUNT_PROCS
Environment=ACCOUNT_CONFIG=server-account/wrangler.beta.toml
Environment=ACCOUNT_STATE=$BETA/state
Environment=ACCOUNT_RUN_DIR=$BETA/run/accounts
Environment=ACCOUNT_ENV_FILE=$BETA/secrets/account.env
Environment=ACCOUNTS_RELAY_URL=http://127.0.0.1:8400
Environment=ACCOUNT_MIGRATE=on
Environment=ACCOUNT_SETTINGS_DOOR_URL=http://127.0.0.1:$SETTINGS_DOOR_PORT
ExecStart=/usr/local/bin/node infra/accounts/run.mjs
KillMode=control-group
TimeoutStopSec=20
Restart=always
RestartSec=3
LimitNOFILE=200000

[Install]
WantedBy=multi-user.target
EOF
fi

# One unit a relay process, so each restarts alone and keeps its own log.
cat > /etc/systemd/system/dfo-beta-relay@.service <<EOF
[Unit]
Description=Daggerfall Online beta: relay process %i
After=network-online.target
Wants=network-online.target
PartOf=dfo-beta-relay.target

[Service]
User=dfo
WorkingDirectory=$APP
EnvironmentFile=$BETA/relay.conf
EnvironmentFile=$BETA/secrets/relay.env
ExecStartPre=/usr/local/bin/node infra/relay/relayConfig.mjs --proc %i --out $BETA/run/relay --state $BETA/state/relay --toml server/wrangler.beta.toml --env-file $BETA/secrets/relay.env
ExecStart=$WORKERD serve $BETA/run/relay/p%i/relay.capnp
Restart=always
RestartSec=2
TimeoutStopSec=5
LimitNOFILE=200000

[Install]
WantedBy=dfo-beta-relay.target
EOF
cat > /etc/systemd/system/dfo-beta-relay.target <<'EOF'
[Unit]
Description=Daggerfall Online beta: every relay process

[Install]
WantedBy=multi-user.target
EOF

cat > /etc/systemd/system/dfo-beta-gs.service <<EOF
[Unit]
Description=Daggerfall Online beta: the game server, $GS_WORKERS room workers
After=network-online.target
Wants=network-online.target

[Service]
User=dfo
WorkingDirectory=$APP
EnvironmentFile=$BETA/secrets/gs.env
Environment=NODE_ENV=production
Environment=GS_WORKERS=$GS_WORKERS
Environment=GS_HOST=127.0.0.1
Environment=GS_JUDGE_PORT=$GS_JUDGE_PORT
Environment=GS_ENFORCE=$GS_ENFORCE
Environment=GS_FOES=$GS_FOES
Environment=GS_VITALS=$GS_VITALS
Environment=GS_CHARACTERS=$GS_CHARACTERS
Environment=GS_GRANT_AUDIENCE=beta
Environment=GS_HOME_URL=http://127.0.0.1:8400
Environment=GS_FEED_DIR=$BETA/state/gs-feed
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
for u in /etc/systemd/system/dfo-beta-relay.target.wants/dfo-beta-relay@*.service; do
  [ -e "$u" ] || continue
  n=${u##*@}; n=${n%.service}
  [ "$n" -lt "$RELAY_PROCS" ] || systemctl disable --now "dfo-beta-relay@$n.service" >/dev/null 2>&1
done
for n in $(seq 0 $((RELAY_PROCS - 1))); do systemctl enable "dfo-beta-relay@$n.service" >/dev/null 2>&1; done
# the settings door runs beside the account service, which alone asks it
LOCAL_ACCOUNTS=$([ -n "$VAULT_AT" ] || echo dfo-beta-accounts dfo-beta-settings)
systemctl enable dfo-beta-relay.target $LOCAL_ACCOUNTS dfo-beta-gs >/dev/null 2>&1
systemctl restart $LOCAL_ACCOUNTS dfo-beta-gs
# Every relay process is PartOf the target, so this restarts them all.
systemctl restart dfo-beta-relay.target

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
RELAY_LINK=""
if [ -n "$VAULT_AT" ]; then
  ACCOUNTS=" $VAULT_AT"
  ACCOUNT_FAIL=""
  RELAY_LINK=$(printf 'http://:8400 {\n\tbind %s\n\treverse_proxy%s {\n\t\tlb_policy least_conn\n\t\tlb_try_duration 5s\n\t\thealth_uri /health\n\t\thealth_interval 5s\n\t}\n}' "$LINK_SELF" "$RELAYS")
fi
# A request names its own address only from LOAD_FROM with the load key; every other is set to its peer's.
# Caddy reads the key from its own environment, so the key is never in the Caddyfile.
LOAD_ENV=$BETA/secrets/load.env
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
# answers only that address.
cat > /etc/caddy/Caddyfile <<EOF
(runtime_closed) {
	@runtime path /__* /cdn-cgi/*
	respond @runtime 404
}

beta-accounts.daggerfalljs.dev {
	import runtime_closed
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
		header_up CF-Connecting-IP {remote_host}
	}
}

beta-relay.daggerfalljs.dev {
	import runtime_closed
	reverse_proxy$RELAYS {
		lb_policy least_conn
		lb_try_duration 5s
		health_uri /health
		health_interval 5s
	}
}

beta-gs.daggerfalljs.dev {
	reverse_proxy 127.0.0.1:8790
}

$RELAY_LINK

# What else this box serves writes its own site here, as beta-page.sh writes the page's.
import sites/*.caddy
EOF
mkdir -p /etc/caddy/sites
(set -a &&{ [ ! -f "$LOAD_ENV" ] || . "$LOAD_ENV"; } && caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile 2>&1 | tail -1)
systemctl reload caddy

echo "== waiting for the services"
for i in $(seq 1 90); do
  a=$(curl -s -o /dev/null -m 2 -w '%{http_code}' http://127.0.0.1:8787/v1/health || true)
  r=$(curl -s -o /dev/null -m 2 -w '%{http_code}' http://127.0.0.1:8400/health || true)
  [ "$a" = 200 ] && [ "$r" = 200 ] && break
  sleep 2
done
up=0
for n in $(seq 0 $((RELAY_PROCS - 1))); do
  [ "$(curl -s -o /dev/null -m 2 -w '%{http_code}' "http://127.0.0.1:$((8400 + n))/health" || true)" = 200 ] && up=$((up + 1))
done
echo "accounts $a, relay $r, relay processes up $up of $RELAY_PROCS"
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
systemctl is-active $LOCAL_ACCOUNTS dfo-beta-gs caddy
journalctl -u dfo-beta-gs -n 3 --no-pager | cut -c1-150
if [ "$g" != 200 ]; then
  echo "== FAILED: the game server's room workers were not all up within two minutes: ${gs:-no answer}" >&2
  exit 1
fi
