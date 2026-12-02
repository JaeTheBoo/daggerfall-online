#!/bin/bash
# Points the Discord bot's application at the account service of the realm this box serves, as Cloudflare's account
# deploy does: its Interactions Endpoint URL, the bot's commands in the moderators' server, and a check of the bot's
# permissions there (tools/discordModCommands.mjs --setup). Only live runs the bot. Discord asks the service before it
# keeps the URL, so this works once the realm's accounts name points at this box. beta-stack.sh runs it after each
# live deploy; run it by hand after the DNS change or after live-secrets puts a new token.
#   sudo bash /srv/dfo/app/infra/beta/discord-point.sh
set -euo pipefail
APP=/srv/dfo/app
# shellcheck source=infra/beta/realm.sh
. "$APP/infra/beta/realm.sh"
[ "$REALM" = live ] || { echo "the $REALM realm runs no Discord bot: Discord is left as it is"; exit 0; }
CONFIG=$APP/server-account/$REALM_CONFIG
ENV_FILE=$REALM_DIR/secrets/account.env

# Prints a setting's value from the realm's account config, or nothing.
config_value() {
  sed -n "s/^$1 = \"\\([^\"]*\\)\"\$/\\1/p" "$CONFIG" | head -n 1
}

channel=$(config_value DISCORD_MOD_CHANNEL)
key=$(config_value DISCORD_PUBLIC_KEY)
DISCORD_BOT_TOKEN=$(sed -n 's/^DISCORD_BOT_TOKEN=//p' "$ENV_FILE" 2> /dev/null | head -n 1)
if [ -z "$DISCORD_BOT_TOKEN" ] || [ -z "$channel" ] || [ -z "$key" ]; then
  echo "the bot's token (live-secrets), DISCORD_MOD_CHANNEL or DISCORD_PUBLIC_KEY is not set: Discord is left as it is"
  exit 0
fi
# The token reaches the tool in its environment alone, never as an argument, so no other user reads it.
export DISCORD_BOT_TOKEN DISCORD_MOD_CHANNEL=$channel DISCORD_PUBLIC_KEY=$key
export DISCORD_INTERACTIONS_URL=https://$ACCOUNTS_HOST/v1/discord/interactions
cd "$APP"
runuser -u dfo -- node tools/discordModCommands.mjs --setup
