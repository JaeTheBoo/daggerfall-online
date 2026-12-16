#!/bin/bash
# The door the secrets' workflows put the services' secrets through (beta-discord-secret: the Discord client secret and
# the title lists; live-secrets: live's too, every name list and the relay's herald webhook), into the realm the box
# serves (realm.sh). Run it as root on
# the box that runs the account service, with DOOR_KEY set to the workflow key's public half. Safe to run again.
# The key opens one root command and nothing else: no shell, no forwarding. The command reads the secrets from its
# input, writes them into the services' secrets files, restarts what it may, and never prints a secret.
set -euo pipefail
DOOR_KEY=${DOOR_KEY:?the workflow key public half, one ssh-ed25519 line}
[[ "$DOOR_KEY" =~ ^ssh-ed25519\ [A-Za-z0-9+/=]+(\ [A-Za-z0-9._@-]*)?$ ]] || { echo "DOOR_KEY is one ssh-ed25519 line"; exit 1; }
DOOR_USER=dfodoor
PUT=/usr/local/sbin/dfo-discord-secret

echo "== the command"
# Root owns it, outside the checkout: the dfo user owns the checkout, and must not change what root runs.
cat > "$PUT.new" <<'PUT'
#!/bin/bash
# Reads secrets from its input into the secrets files of the realm the box serves (a box with no record serves the
# beta). Each line is NAME=value, or a bare value, which is the Discord client secret. Only live takes the secrets of
# the services the beta leaves off, and every name list. The account service restarts at once. The relay restarts only on RESTART_RELAY=now,
# since a restart drops every player; else it reads its file at its next start. One line it cannot take changes nothing.
set -euo pipefail
REALM=$(cat /srv/dfo/realm 2>/dev/null || echo beta)
ENV_FILE=/srv/dfo/$REALM/secrets/account.env
RELAY_FILE=/srv/dfo/$REALM/secrets/relay.env
EVERY_REALM=(DISCORD_CLIENT_SECRET)
LIVE_ONLY=(DISCORD_BOT_TOKEN PATREON_CLIENT_SECRET PATREON_WEBHOOK_SECRET STRIPE_SECRET_KEY STRIPE_WEBHOOK_SECRET ANTHROPIC_API_KEY)
RELAY_LIVE_ONLY=(GATE_DISCORD_WEBHOOK)
# The name lists, which the repository keeps blank: who holds each role and title. Live takes every one. The beta takes
# the lists it keeps from live (infra/realm/realmConfigs.mjs BETA_TITLE_LISTS) and skips the rest, so one set of lines
# serves both. A list may be empty, which clears it.
BETA_LISTS=(FOUNDER_HANDLES HOURS_FIRST_HANDLES EG_FIRST_HANDLES FIRST_WYRM_RIDER_HANDLES DISCIPLE_HANDLES APOSTLE_HANDLES HERALD_HANDLES HIEROPHANT_HANDLES PENITENT_HANDLES AEGIS_HANDLES PRIMARCH_HANDLES CRYSTAL_FIST_HANDLES WIKIMAID_HANDLES NIRNROOT_SAGE_HANDLES COLDHARBOUR_HANDLES WORLD_TURTLE_HANDLES)
is_name_list() { [[ "$1" =~ ^[A-Z][A-Z0-9_]*_HANDLES$ || "$1" == DISCORD_MODERATORS || "$1" == OWNER_KEYS ]]; }
taken=" ${EVERY_REALM[*]} "
[ "$REALM" != live ] || taken+="${LIVE_ONLY[*]} ${RELAY_LIVE_ONLY[*]} RESTART_RELAY "
declare -A said=()
restart_relay=
line=
while IFS= read -r -t 10 line || [ -n "$line" ]; do
  line=${line%$'\r'}
  if [ -z "$line" ]; then continue; fi
  if [[ "$line" == *=* ]]; then name=${line%%=*}; value=${line#*=}; else name=DISCORD_CLIENT_SECRET; value=$line; fi
  line=
  if is_name_list "$name"; then
    if [ "$REALM" != live ] && [[ " ${BETA_LISTS[*]} " != *" $name "* ]]; then
      echo "the $REALM realm keeps no $name: skipped"
      continue
    fi
  elif [[ "$taken" != *" $name "* ]]; then
    echo "the $REALM realm takes no $name here: nothing changed"
    exit 1
  fi
  if [ "$name" = RESTART_RELAY ]; then
    if [ "$value" != now ]; then echo "RESTART_RELAY is now or absent: nothing changed"; exit 1; fi
    restart_relay=1
    continue
  fi
  if [ -n "${said[$name]+set}" ]; then echo "$name came twice: nothing changed"; exit 1; fi
  # The file is read as NAME=value lines, so a value holds no space, quote, # or $.
  form='^[A-Za-z0-9._+/=:-]+$' least=16 most=1024
  if [ "$name" = DISCORD_CLIENT_SECRET ]; then form='^[A-Za-z0-9_-]+$' most=128; fi
  # the relay's own check of a webhook (src/net/herald/heraldCard.js WEBHOOK_RE)
  if [ "$name" = GATE_DISCORD_WEBHOOK ]; then form='^https://((ptb|canary)\.)?discord(app)?\.com/api(/v[0-9]{1,2})?/webhooks/[0-9]{1,20}/[A-Za-z0-9_-]{1,128}$' most=300; fi
  # a name list: handles, Discord ids and public keys, comma-separated
  if is_name_list "$name"; then form='^[A-Za-z0-9._,:+/=-]*$' least=0 most=8192; fi
  if [[ ! "$value" =~ $form ]] || [ "${#value}" -lt "$least" ] || [ "${#value}" -gt "$most" ]; then
    echo "$name is not a value its service gives: nothing changed"
    exit 1
  fi
  said[$name]=$value
done
if [ "${#said[@]}" = 0 ]; then echo "no secret read: nothing changed"; exit 1; fi
if [ ! -f "$ENV_FILE" ]; then echo "the account service does not run on this box: nothing changed"; exit 1; fi
account_said= relay_said=
for name in "${EVERY_REALM[@]}" "${LIVE_ONLY[@]}"; do [ -z "${said[$name]+set}" ] || account_said=1; done
lists_said=()
for name in "${!said[@]}"; do if is_name_list "$name"; then lists_said+=("$name"); account_said=1; fi; done
for name in "${RELAY_LIVE_ONLY[@]}"; do [ -z "${said[$name]+set}" ] || relay_said=1; done
if [ -n "$relay_said" ] && [ ! -f "$RELAY_FILE" ]; then echo "the relay does not run on this box: nothing changed"; exit 1; fi
if [ -n "$restart_relay" ] && [ -z "$relay_said" ]; then echo "RESTART_RELAY=now came with no relay secret: nothing changed"; exit 1; fi
# Each file is written whole and private before it takes the old one's place.
put_into() {
  local file=$1 tmp name
  shift
  tmp=$(mktemp "$file.XXXXXX")
  cp "$file" "$tmp"
  for name in "$@"; do
    [ -n "${said[$name]+set}" ] || continue
    sed -i "/^$name=/d" "$tmp"
    printf '%s=%s\n' "$name" "${said[$name]}" >> "$tmp"
  done
  chown dfo:dfo "$tmp"
  chmod 600 "$tmp"
  mv "$tmp" "$file"
}
echo "in place: ${!said[*]}"
if [ -n "$account_said" ]; then
  put_into "$ENV_FILE" "${EVERY_REALM[@]}" "${LIVE_ONLY[@]}" "${lists_said[@]}"
  systemctl restart "dfo-$REALM-accounts"
  echo "the $REALM account service is $(systemctl is-active "dfo-$REALM-accounts")"
fi
if [ -n "$relay_said" ]; then
  put_into "$RELAY_FILE" "${RELAY_LIVE_ONLY[@]}"
  if [ -n "$restart_relay" ]; then
    systemctl restart "dfo-$REALM-relay.target"
    echo "the $REALM relay restarted: every player was dropped once and reconnects"
  else
    echo "the $REALM relay reads it at its next start: the next deploy restarts it, since its secrets file changed"
  fi
fi
PUT
chown root:root "$PUT.new"
chmod 755 "$PUT.new"
mv "$PUT.new" "$PUT"

echo "== the account"
id "$DOOR_USER" >/dev/null 2>&1 || useradd --system --create-home --home-dir "/var/lib/$DOOR_USER" --shell /bin/sh "$DOOR_USER"
usermod -p '*' "$DOOR_USER"

echo "== what it may run"
# A file in sudoers.d with a dot in its name is skipped, so the check runs on the .new copy before it moves in.
printf '%s ALL=(root) NOPASSWD: %s\n' "$DOOR_USER" "$PUT" > /etc/sudoers.d/dfo-door.new
chmod 440 /etc/sudoers.d/dfo-door.new
visudo -cf /etc/sudoers.d/dfo-door.new >/dev/null
mv /etc/sudoers.d/dfo-door.new /etc/sudoers.d/dfo-door

echo "== the key"
# Root owns the key file, so the account cannot widen what its key opens.
home=$(getent passwd "$DOOR_USER" | cut -d: -f6)
install -d -m 755 -o root -g root "$home/.ssh"
printf 'restrict,command="sudo -n %s" %s\n' "$PUT" "$DOOR_KEY" > "$home/.ssh/authorized_keys"
chown root:root "$home/.ssh/authorized_keys"
chmod 644 "$home/.ssh/authorized_keys"
sudo -l -U "$DOOR_USER" | tail -1
echo "== done: the workflow logs in as $DOOR_USER and runs $PUT alone"
