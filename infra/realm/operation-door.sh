#!/bin/bash
# The door the hand-run operations' workflows reach a realm's account database through: one root command that runs
# one step of an operation infra/realm/operations.mjs names, on the realm this box serves, and prints the database's
# answer. Run it as root on the box, with DOOR_KEY set to the workflows' key's public half. Safe to run again.
# The key opens that command alone: no shell, no forwarding, and no SQL. The command reads a step's name and its inputs
# by name, and refuses a step it does not know, a name the step does not read and a value with a control character.
set -euo pipefail
DOOR_KEY=${DOOR_KEY:?the workflows key public half, one ssh-ed25519 line}
[[ "$DOOR_KEY" =~ ^ssh-ed25519\ [A-Za-z0-9+/=]+(\ [A-Za-z0-9._@-]*)?$ ]] || { echo "DOOR_KEY is one ssh-ed25519 line"; exit 1; }
DOOR_USER=dfooperation
OPERATION=/usr/local/sbin/dfo-operation

echo "== the command"
# Root owns it, outside the checkout: the dfo user owns the checkout, and must not change what the door lets in.
cat > "$OPERATION.new" <<'OPERATION'
#!/bin/bash
# Runs one step of a hand-run operation (infra/realm/operations.mjs) on the realm this box serves. Its input is the
# operation and the step on the first line, then one NAME=value line for each input the step reads. A deploy that is
# running is waited for, since it restarts the account service under the step.
set -euo pipefail
APP=/srv/dfo/app
LINES_MAX=8
VALUE_LENGTH_MAX=2000
DEPLOY_WAIT_SECONDS=1800
refuse() { echo "$*: nothing was asked" >&2; exit 1; }

# A box with no realm record serves the beta (realm.sh).
realm=$(cat /srv/dfo/realm 2>/dev/null || echo beta)
first=
IFS= read -r -t 10 first || [ -n "$first" ] || refuse "the door takes the operation and its step first"
first=${first%$'\r'}
case "$first" in
  'account-recovery reissue') reads='HANDLE HASH' ;;
  'guild-grant look') reads='GUILD' ;;
  'guild-grant grant') reads='GUILD GOLD' ;;
  'server-post look') reads='HANDLES BATCH' ;;
  'server-post send') reads='HANDLES BATCH ITEM SUBJECT MESSAGE' ;;
  'sd-clears list') reads='' ;;
  'sd-clears names') reads='SLOT' ;;
  *) refuse "no operation step is named ${first:0:60}" ;;
esac

declare -A given=()
count=0
line=
while IFS= read -r -t 10 line || [ -n "$line" ]; do
  line=${line%$'\r'}
  count=$((count + 1))
  [ "$count" -le "$LINES_MAX" ] || refuse "more lines than a step reads"
  [[ "$line" =~ ^([A-Z]+)=(.*)$ ]] || refuse "an input line is NAME=value"
  name=${BASH_REMATCH[1]}
  value=${BASH_REMATCH[2]}
  [[ " $reads " == *" $name "* ]] || refuse "the $first step reads no $name"
  [ -z "${given[$name]+set}" ] || refuse "$name is given twice"
  [ "${#value}" -le "$VALUE_LENGTH_MAX" ] || refuse "$name is longer than $VALUE_LENGTH_MAX characters"
  [[ "$value" != *[[:cntrl:]]* ]] || refuse "$name holds a control character"
  given[$name]=$value
  line=
done
inputs=()
for name in $reads; do
  [ -n "${given[$name]+set}" ] || refuse "the $first step needs $name"
  inputs+=("$name=${given[$name]}")
done

waited=0
while systemctl is-active --quiet dfo-deploy; do
  [ "$waited" -lt "$DEPLOY_WAIT_SECONDS" ] || refuse "a deploy has run for half an hour"
  [ "$waited" != 0 ] || echo "a deploy is running: waiting for it" >&2
  sleep 10
  waited=$((waited + 10))
done
cd /
exec sudo -u dfo -H env -i PATH=/usr/local/bin:/usr/bin:/bin HOME=/srv/dfo "${inputs[@]}" \
  node "$APP/infra/realm/operations.mjs" --realm "$realm" "${first% *}" "${first#* }"
OPERATION
chown root:root "$OPERATION.new"
chmod 755 "$OPERATION.new"
mv "$OPERATION.new" "$OPERATION"

echo "== the account"
id "$DOOR_USER" >/dev/null 2>&1 || useradd --system --create-home --home-dir "/var/lib/$DOOR_USER" --shell /bin/sh "$DOOR_USER"
usermod -p '*' "$DOOR_USER"

echo "== what it may run"
# A file in sudoers.d with a dot in its name is skipped, so the check runs on the .new copy before it moves in.
printf '%s ALL=(root) NOPASSWD: %s\n' "$DOOR_USER" "$OPERATION" > /etc/sudoers.d/dfo-operation.new
chmod 440 /etc/sudoers.d/dfo-operation.new
visudo -cf /etc/sudoers.d/dfo-operation.new >/dev/null
mv /etc/sudoers.d/dfo-operation.new /etc/sudoers.d/dfo-operation

echo "== the key"
# Root owns the key file, so the account cannot widen what its key opens.
home=$(getent passwd "$DOOR_USER" | cut -d: -f6)
install -d -m 755 -o root -g root "$home/.ssh"
printf 'restrict,command="sudo -n %s" %s\n' "$OPERATION" "$DOOR_KEY" > "$home/.ssh/authorized_keys"
chown root:root "$home/.ssh/authorized_keys"
chmod 644 "$home/.ssh/authorized_keys"
sudo -l -U "$DOOR_USER" | tail -1
echo "== done: the operations' workflows log in as $DOOR_USER and run $OPERATION alone"
