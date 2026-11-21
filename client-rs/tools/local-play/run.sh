#!/usr/bin/env bash
# The local play run: local copies of the account service, the relay and the game server on 127.0.0.1
# (servers.mjs), then the whole Rust client, headless, signing in and playing against them
# (crates/dfo-app/src/online/local_play.rs). Needs ARENA2_PATH, the repo's node_modules (npm ci) and a GPU
# adapter wgpu can open (a software one does). Writes everything to $OUT (default: a fresh temp folder):
# LOCAL_PLAY_START=dungeon with LOCAL_PLAY_TEST=online::local_play::local_play_dungeon runs the dungeon loot claim.
# run.json (the servers), local-play.json (each step and both sockets' traffic), shots/v*_<step>.png, gs.log.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
crate_root="$(cd "$here/../.." && pwd)"
: "${ARENA2_PATH:?set ARENA2_PATH to the ARENA2 folder}"
# the game server builds its rooms' walls and the judge its places from the game files
export ARENA2_PATH
OUT="${OUT:-$(mktemp -d -t dfo-local-play-XXXXXX)}"
mkdir -p "$OUT"
rm -f "$OUT/run.json"
node "$here/servers.mjs" "$OUT/run.json" > "$OUT/servers.log" 2>&1 &
servers=$!
trap 'kill "$servers" 2>/dev/null || true' EXIT
for _ in $(seq 1 120); do
  [ -s "$OUT/run.json" ] && break
  kill -0 "$servers" 2>/dev/null || { cat "$OUT/servers.log"; exit 1; }
  sleep 1
done
[ -s "$OUT/run.json" ] || { echo "the servers never came up"; cat "$OUT/servers.log"; exit 1; }
cd "$crate_root"
# the ground the gather, fell and fish steps stand on: the continent bake, made once if this machine has none
cont="${DFO_CONTINENT:-${XDG_CACHE_HOME:-$HOME/.cache}/dfo/continent.bin}"
[ -s "$cont" ] || (cd conformance && node --input-type=module -e \
  "await (await import('./assets/world.mjs')).default(process.argv[1])" "$ARENA2_PATH")
# the servers stand the character homes (CHAR_HOME on): a tab's join of a saved character is refused with 'home', so
# the pick boots through the home as the page does
export DFO_CHAR_HOME="${DFO_CHAR_HOME:-1}"
DFO_LOCAL_PLAY="$OUT/run.json" cargo test -j "${JOBS:-2}" -p dfo-app --bin dfo-app -- --nocapture --exact \
  "${LOCAL_PLAY_TEST:-online::local_play::local_play}"
# the level-up through the character's home (headless): Ascend's `do` and the home's `did`
DFO_LOCAL_PLAY="$OUT/run.json" cargo test -j "${JOBS:-2}" -p dfo-app --bin dfo-app -- --nocapture --exact \
  online::local_play::local_level_up
# a spellbook's new name through the character's home: the spellEdit act's `do` and the home's `did`
DFO_LOCAL_PLAY="$OUT/run.json" cargo test -j "${JOBS:-2}" -p dfo-app --bin dfo-app -- --nocapture --exact \
  online::local_play::local_spell_rename
# the watch's surrender, court and prison, then the maker's spellMake, through the character's home
DFO_LOCAL_PLAY="$OUT/run.json" cargo test -j "${JOBS:-2}" -p dfo-app --bin dfo-app -- --nocapture --exact \
  online::local_play::local_spell_make_and_court
# the join's REST save with the character homes off: a checkpoint's put lands
DFO_CHAR_HOME=0 DFO_LOCAL_PLAY="$OUT/run.json" cargo test -j "${JOBS:-2}" -p dfo-app --bin dfo-app -- --nocapture \
  --exact online::local_play::local_rest_save
echo "local play: $OUT"
