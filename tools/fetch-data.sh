#!/bin/sh
# Fetches the official DFU DaggerfallGameFiles.zip (freeware Daggerfall data)
# and extracts arena2/ to /home/claude/dfdata. Data never enters the repo.
# Source: DFU cross-platform install wiki (Interkarma's Google Drive link).
set -e
DEST="${1:-/home/claude/dfdata}"
# The zip's SHA-256. A changed file, or a page sent in its place, is deleted
# before anything is unpacked.
ZIP_SHA256=8be67a4ebb76ed684968f49d29cbbe57b0c10dc4554d111d64356a2355be5083
mkdir -p "$DEST"
cd "$DEST"
if [ ! -d arena2 ]; then
  echo "Downloading DaggerfallGameFiles.zip (~150MB)..."
  curl -fsSL -o gamefiles.zip "https://drive.usercontent.google.com/download?id=0B0i8ZocaUWLGWHc1WlF3dHNUNTQ&export=download&confirm=t"
  sum=$( (sha256sum gamefiles.zip 2>/dev/null || shasum -a 256 gamefiles.zip) | cut -d ' ' -f 1)
  if [ "$sum" != "$ZIP_SHA256" ]; then
    rm -f gamefiles.zip
    echo "gamefiles.zip is not the expected file (SHA-256 ${sum:-unknown}). It was deleted, and nothing was unpacked." >&2
    exit 1
  fi
  unzip -q gamefiles.zip 'arena2/*'
fi
echo "ARENA2 ready: $DEST/arena2 ($(ls "$DEST/arena2" | wc -l) files)"
echo "Run tests with: ARENA2_PATH=$DEST/arena2 npm test"
