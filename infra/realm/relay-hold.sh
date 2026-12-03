#!/bin/bash
# Waits until a relay restart would cut no one off in the middle of something, since a restart drops every player and
# wakes every room again. realm-stack.sh runs it before it restarts a relay that serves players, unless RELAY_FORCE=1.
# A question that goes unanswered is not waited on, so a service that is down never holds a deploy.
#   The siege's blackout: no siege live or starting within thirty minutes (the account service's sieges/live).
#   The Spire's drain: a breach under a spec law this checkout does not draw is voided by its own room as it wakes,
#   so the restart waits until none is live or the longest one's last word has passed (`/relay egDrain on` meanwhile).
#   The Spire's hold: otherwise at most twenty minutes, until every live breach stands between trials.
set -euo pipefail
APP=${APP:-/srv/dfo/app}
ACCOUNTS_AT=${ACCOUNTS_AT:-http://127.0.0.1:8787}
RELAY_AT=${RELAY_AT:-http://127.0.0.1:8400}

echo "== the siege's blackout"
while :; do
  said=$(curl -fsS --max-time 10 "$ACCOUNTS_AT/v1/seats/sieges/live" || true)
  if [ -z "$said" ]; then
    echo "the sieges did not answer: not waiting on them"
    break
  fi
  if ! printf '%s' "$said" | grep -q '"live":true'; then
    echo "no siege is live or starting within thirty minutes"
    break
  fi
  echo "a siege is live or about to start ($said): asking again in five minutes"
  sleep 300
done

echo "== the Spire's drain and hold"
laws=$(cd "$APP" && node -e "const text=require('fs').readFileSync('src/net/eliteGates/egDurable.js','utf8');const found=/export const EG_LAWS = Object\.freeze\(\{([^}]*)\}/.exec(text);process.stdout.write(found?[...found[1].matchAll(/(\d+)\s*:/g)].map((law)=>law[1]).join(' '):'')")
if [ -z "$laws" ]; then
  echo "could not read EG_LAWS from src/net/eliteGates/egDurable.js: every live breach would look undrawn and the wait would never end"
  exit 1
fi
echo "this checkout draws the spec laws: $laws"
tries=0
while :; do
  said=$(curl -fsS --max-time 15 "$RELAY_AT/v1/eg/live" || true)
  if [ -z "$said" ]; then
    echo "the relay's breaches did not answer: not waiting on them"
    break
  fi
  live=$(printf '%s' "$said" | sed -n 's/.*"live":\([0-9]*\).*/\1/p')
  if [ "${live:-0}" = 0 ]; then
    echo "no Elite Breach is live"
    break
  fi
  undrawn=''
  for law in $(printf '%s' "$said" | sed -n 's/.*"laws":\[\([0-9,]*\)\].*/\1/p' | tr ',' ' '); do
    case " $laws " in *" $law "*) ;; *) undrawn="$undrawn $law" ;; esac
  done
  if [ -n "$undrawn" ]; then
    until=$(printf '%s' "$said" | sed -n 's/.*"until":\([0-9]*\).*/\1/p')
    if [ "${until:-0}" -le "$(($(date +%s) * 1000))" ]; then
      echo "the longest breach's last word has passed"
      break
    fi
    echo "the drain: $live breach(es) live under law(s)$undrawn this checkout does not draw ($said): asking again in five minutes"
    sleep 300
    continue
  fi
  if printf '%s' "$said" | grep -q '"between":true'; then
    echo "the hold: every live breach stands between trials, and each room holds for its company as it wakes"
    break
  fi
  tries=$((tries + 1))
  if [ "$tries" -ge 80 ]; then
    echo "a breach stayed in a trial for twenty minutes: restarting, and its room gives the gap back as it wakes"
    break
  fi
  echo "the hold: a breach is in a trial ($said): asking again in fifteen seconds"
  sleep 15
done
