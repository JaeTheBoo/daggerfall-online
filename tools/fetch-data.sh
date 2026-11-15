#!/bin/sh
# Fetches the official DFU DaggerfallGameFiles.zip (freeware Daggerfall data)
# and extracts arena2/ to /home/claude/dfdata. Data never enters the repo.
# Source: DFU cross-platform install wiki (Interkarma's Google Drive link).
set -e
DEST="${1:-/home/claude/dfdata}"
mkdir -p "$DEST"
cd "$DEST"
# The books are a folder of their own (arena2/books), so a copy without them is fetched again.
if [ ! -d arena2/books ] && [ ! -d arena2/BOOKS ]; then
  if [ ! -f gamefiles.zip ]; then
    echo "Downloading DaggerfallGameFiles.zip (~150MB)..."
    curl -sL -o gamefiles.zip "https://drive.usercontent.google.com/download?id=0B0i8ZocaUWLGWHc1WlF3dHNUNTQ&export=download&confirm=t"
  fi
  # 'arena2/*/*' as well: some unzip builds (Git for Windows') stop `*` at a slash and would leave the books out
  unzip -q -o gamefiles.zip 'arena2/*' 'arena2/*/*'
fi
echo "ARENA2 ready: $DEST/arena2 ($(ls "$DEST/arena2" | wc -l) files)"
echo "Run tests with: ARENA2_PATH=$DEST/arena2 npm test"
