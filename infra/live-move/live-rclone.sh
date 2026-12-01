#!/bin/bash
# rclone with live's read-only R2 key, as the remote "live:". Example: live-rclone.sh lsf live:daggerfall-saves/realm/
set -euo pipefail
# shellcheck source=infra/live-move/live-common.sh
. "$(dirname "${BASH_SOURCE[0]}")/live-common.sh"
read_key_file "$R2_KEY_FILE"
export RCLONE_CONFIG_LIVE_TYPE=s3
export RCLONE_CONFIG_LIVE_PROVIDER=Cloudflare
export RCLONE_CONFIG_LIVE_ENDPOINT=https://$LIVE_ACCOUNT.r2.cloudflarestorage.com
export RCLONE_CONFIG_LIVE_ACCESS_KEY_ID="$R2_ACCESS_KEY_ID"
export RCLONE_CONFIG_LIVE_SECRET_ACCESS_KEY="$R2_SECRET_ACCESS_KEY"
export RCLONE_CONFIG_LIVE_NO_CHECK_BUCKET=true
unset R2_ACCESS_KEY_ID R2_SECRET_ACCESS_KEY
exec rclone "$@"
