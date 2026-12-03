#!/bin/bash
# The door the secrets' workflows put the account service's secrets through (beta-discord-secret: the Discord client
# secret; live-secrets: live's too), into the realm the box serves (realm.sh). Run it as root on the box that runs the
# account service, with DOOR_KEY set to the workflow key's public half. Safe to run again.
# The key opens one root command and nothing else: no shell, no forwarding. The command reads the secrets from its
# input, writes them into the account service's secrets file, restarts the service, and never prints a secret.
set -euo pipefail
DOOR_KEY=${DOOR_KEY:?the workflow key public half, one ssh-ed25519 line}
[[ "$DOOR_KEY" =~ ^ssh-ed25519\ [A-Za-z0-9+/=]+(\ [A-Za-z0-9._@-]*)?$ ]] || { echo "DOOR_KEY is one ssh-ed25519 line"; exit 1; }
DOOR_USER=dfodoor
PUT=/usr/local/sbin/dfo-discord-secret

echo "== the command"
# Root owns it, outside the checkout: the dfo user owns the checkout, and must not change what root runs.
cat > "$PUT.new" <<'PUT'
#!/bin/bash
# Reads secrets from its input into the secrets file of the account service of the realm the box serves (a box with no
# record serves the beta), then restarts it. Each line is NAME=value, or a bare value, which is the Discord client
# secret. Only live takes the secrets of the services the beta leaves off. One line it cannot take changes nothing.
set -euo pipefail
REALM=$(cat /srv/dfo/realm 2>/dev/null || echo beta)
ENV_FILE=/srv/dfo/$REALM/secrets/account.env
EVERY_REALM=(DISCORD_CLIENT_SECRET)
LIVE_ONLY=(DISCORD_BOT_TOKEN PATREON_CLIENT_SECRET PATREON_WEBHOOK_SECRET STRIPE_SECRET_KEY STRIPE_WEBHOOK_SECRET ANTHROPIC_API_KEY)
taken=" ${EVERY_REALM[*]} "
[ "$REALM" != live ] || taken+="${LIVE_ONLY[*]} "
declare -A said=()
line=
while IFS= read -r -t 10 line || [ -n "$line" ]; do
  line=${line%$'\r'}
  if [ -z "$line" ]; then continue; fi
  if [[ "$line" == *=* ]]; then name=${line%%=*}; value=${line#*=}; else name=DISCORD_CLIENT_SECRET; value=$line; fi
  line=
  if [[ "$taken" != *" $name "* ]]; then echo "the $REALM realm takes no $name here: nothing changed"; exit 1; fi
  if [ -n "${said[$name]+set}" ]; then echo "$name came twice: nothing changed"; exit 1; fi
  # The file is read as NAME=value lines, so a value holds no space, quote, # or $.
  form='^[A-Za-z0-9._+/=:-]+$' most=1024
  if [ "$name" = DISCORD_CLIENT_SECRET ]; then form='^[A-Za-z0-9_-]+$' most=128; fi
  if [[ ! "$value" =~ $form ]] || [ "${#value}" -lt 16 ] || [ "${#value}" -gt "$most" ]; then
    echo "$name is not a value its service gives: nothing changed"
    exit 1
  fi
  said[$name]=$value
done
if [ "${#said[@]}" = 0 ]; then echo "no secret read: nothing changed"; exit 1; fi
if [ ! -f "$ENV_FILE" ]; then echo "the account service does not run on this box: nothing changed"; exit 1; fi
tmp=$(mktemp "$ENV_FILE.XXXXXX")
cp "$ENV_FILE" "$tmp"
for name in "${EVERY_REALM[@]}" "${LIVE_ONLY[@]}"; do
  [ -n "${said[$name]+set}" ] || continue
  sed -i "/^$name=/d" "$tmp"
  printf '%s=%s\n' "$name" "${said[$name]}" >> "$tmp"
done
chown dfo:dfo "$tmp"
chmod 600 "$tmp"
mv "$tmp" "$ENV_FILE"
systemctl restart "dfo-$REALM-accounts"
echo "in place: ${!said[*]}; the $REALM account service is $(systemctl is-active "dfo-$REALM-accounts")"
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
