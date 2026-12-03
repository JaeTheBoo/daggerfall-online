#!/bin/bash
# The door deploy.yml deploys through: one root command that deploys a commit of the branch this box follows to the
# realm it serves (realm.sh), then builds its page. Run it as root on the box, with DOOR_KEY set to the workflow key's
# public half. BRANCH is the branch the box deploys from, main unless named. Safe to run again.
# The key opens that command alone: no shell, no forwarding. The command reads one commit from its input and refuses a
# commit its branch does not hold, one older than the box runs, and a checkout with changes of its own.
set -euo pipefail
DOOR_KEY=${DOOR_KEY:?the workflow key public half, one ssh-ed25519 line}
[[ "$DOOR_KEY" =~ ^ssh-ed25519\ [A-Za-z0-9+/=]+(\ [A-Za-z0-9._@-]*)?$ ]] || { echo "DOOR_KEY is one ssh-ed25519 line"; exit 1; }
BRANCH=${BRANCH:-main}
[[ "$BRANCH" =~ ^[A-Za-z0-9._/-]+$ ]] || { echo "BRANCH is a branch's name, not $BRANCH"; exit 1; }
DOOR_USER=dfodeploy
DEPLOY=/usr/local/sbin/dfo-deploy

echo "== the branch"
install -d -m 755 -o root -g root /etc/dfo-deploy /var/lib/dfo-deploy
printf '%s\n' "$BRANCH" > /etc/dfo-deploy/branch

echo "== the command"
# Root owns it, outside the checkout: the dfo user owns the checkout, and must not change what the door does.
cat > "$DEPLOY.new" <<'DEPLOY'
#!/bin/bash
# Deploys one commit of the branch this box follows (/etc/dfo-deploy/branch). Its input is one line: the commit, and
# `force` after it to restart the relay at once (realm-stack.sh RELAY_FORCE). The deploy runs as a unit of its own, so a
# workflow that stops or loses its connection never stops a deploy halfway: this command follows the unit's log and
# ends with its result. One deploy runs at a time; another waits for it.
set -euo pipefail
APP=/srv/dfo/app
UNIT=dfo-deploy
DEPLOYED=/var/lib/dfo-deploy/deployed
as_dfo() { sudo -u dfo -H git -C "$APP" "$@"; }

if [ "${1:-}" = --run ]; then
  commit=$2 force=$3
  realm=$(cat /srv/dfo/realm 2>/dev/null || true)
  if [ -z "$realm" ]; then echo "this box serves no realm yet: stand it up by hand first (Hosting.md)"; exit 1; fi
  branch=$(cat /etc/dfo-deploy/branch)
  as_dfo fetch --quiet origin "$branch"
  if ! as_dfo merge-base --is-ancestor "$commit" "origin/$branch" 2>/dev/null; then
    echo "$commit is not on $branch: nothing deployed"
    exit 1
  fi
  deployed=$(cat "$DEPLOYED" 2>/dev/null || true)
  if [ "$deployed" = "$commit" ] && [ "$force" != force ]; then
    echo "the $realm realm runs $commit already"
    exit 0
  fi
  if [ -n "$deployed" ] && [ "$deployed" != "$commit" ] && as_dfo merge-base --is-ancestor "$commit" "$deployed" 2>/dev/null; then
    echo "the $realm realm runs $deployed, which is past $commit: nothing deployed"
    exit 1
  fi
  if [ -n "$(as_dfo status --porcelain --untracked-files=no)" ]; then
    echo "the checkout has changes of its own: nothing deployed"
    exit 1
  fi
  before=$(as_dfo rev-parse HEAD)
  echo "== $realm: $before to $commit"
  as_dfo checkout --quiet --detach "$commit"
  # npm ci only when a lock file moved: it empties node_modules under the running services first
  for folder in . server; do
    if ! as_dfo diff --quiet "$before" "$commit" -- "$folder/package-lock.json"; then
      echo "== the dependencies of $folder"
      sudo -u dfo -H bash -c "cd '$APP/$folder' && npm ci --no-audit --no-fund"
    fi
  done
  cd "$APP"
  env RELAY_FORCE="$([ "$force" != force ] || echo 1)" bash infra/realm/realm-stack.sh
  bash infra/realm/realm-page.sh --build
  printf '%s\n' "$commit" > "$DEPLOYED"
  echo "== the $realm realm runs $commit"
  exit 0
fi

line=
IFS= read -r -t 10 line || [ -n "$line" ]
line=${line%$'\r'}
if [[ ! "$line" =~ ^([0-9a-f]{40})( force)?$ ]]; then
  echo "the door takes one line: a commit's full id, and force after it if the relay restarts at once"
  exit 1
fi
commit=${BASH_REMATCH[1]}
force=$([ -z "${BASH_REMATCH[2]}" ] && echo plain || echo force)
# One door at a time starts a deploy. A deploy a lost connection left running is waited for, too.
exec 9> /run/dfo-deploy.lock
flock 9
waited=0
while systemctl is-active --quiet "$UNIT"; do
  if [ "$waited" -ge 21600 ]; then echo "a deploy has run for six hours: not starting another"; exit 1; fi
  if [ "$waited" = 0 ]; then echo "another deploy is running: waiting for it"; fi
  sleep 10
  waited=$((waited + 10))
done
journalctl --follow --lines 0 --output cat --unit "$UNIT" &
follower=$!
trap 'kill "$follower" 2>/dev/null || true' EXIT
if systemd-run --wait --quiet --collect --unit "$UNIT" -p StandardOutput=journal -p StandardError=journal -- /usr/local/sbin/dfo-deploy --run "$commit" "$force"; then
  result=0
else
  result=$?
fi
sleep 2
exit "$result"
DEPLOY
chown root:root "$DEPLOY.new"
chmod 755 "$DEPLOY.new"
mv "$DEPLOY.new" "$DEPLOY"

echo "== the account"
id "$DOOR_USER" >/dev/null 2>&1 || useradd --system --create-home --home-dir "/var/lib/$DOOR_USER" --shell /bin/sh "$DOOR_USER"
usermod -p '*' "$DOOR_USER"

echo "== what it may run"
# A file in sudoers.d with a dot in its name is skipped, so the check runs on the .new copy before it moves in.
printf '%s ALL=(root) NOPASSWD: %s\n' "$DOOR_USER" "$DEPLOY" > /etc/sudoers.d/dfo-deploy.new
chmod 440 /etc/sudoers.d/dfo-deploy.new
visudo -cf /etc/sudoers.d/dfo-deploy.new >/dev/null
mv /etc/sudoers.d/dfo-deploy.new /etc/sudoers.d/dfo-deploy

echo "== the key"
# Root owns the key file, so the account cannot widen what its key opens.
home=$(getent passwd "$DOOR_USER" | cut -d: -f6)
install -d -m 755 -o root -g root "$home/.ssh"
printf 'restrict,command="sudo -n %s" %s\n' "$DEPLOY" "$DOOR_KEY" > "$home/.ssh/authorized_keys"
chown root:root "$home/.ssh/authorized_keys"
chmod 644 "$home/.ssh/authorized_keys"
sudo -l -U "$DOOR_USER" | tail -1
echo "== done: deploy.yml logs in as $DOOR_USER and runs $DEPLOY alone, for commits of $BRANCH"
