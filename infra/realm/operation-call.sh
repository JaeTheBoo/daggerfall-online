#!/bin/bash
# Asks live's operation door (operation-door.sh) for one step of a hand-run operation, and prints the database's answer
# as wrangler's `d1 execute --json` printed it. The step's inputs are read from the environment by the names given
# and sent as NAME=value lines, never spliced into a command line.
#   operation-call.sh OPERATION STEP [NAME...]
# It needs DOOR_KEY (the door key's private half), BOX_HOST and BOX_HOST_KEY.
set -euo pipefail
operation=${1:?the operation}
step=${2:?the step}
shift 2
for name in DOOR_KEY BOX_HOST BOX_HOST_KEY; do
  if [ -z "${!name:-}" ]; then
    echo "::error::$name is not set for this repository: nothing was asked" >&2
    exit 1
  fi
done
for name in "$@"; do
  if [[ "${!name-}" == *$'\n'* ]]; then
    echo "::error::$name holds more than one line: nothing was asked" >&2
    exit 1
  fi
done
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
printf '%s %s\n' "$BOX_HOST" "$BOX_HOST_KEY" > "$dir/known_hosts"
(umask 077 && printf '%s\n' "$DOOR_KEY" > "$dir/door")
{
  printf '%s %s\n' "$operation" "$step"
  for name in "$@"; do printf '%s=%s\n' "$name" "${!name-}"; done
} | ssh -T -i "$dir/door" -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=yes \
  -o UserKnownHostsFile="$dir/known_hosts" -o ConnectTimeout=15 -o ServerAliveInterval=30 "dfooperation@$BOX_HOST"
