#!/bin/bash
# Base setup for a Daggerfall Online box. Safe to run again.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
NODE_VERSION=v24.22.2

echo "== packages"
apt-get update -qq
apt-get -y -qq upgrade
apt-get -y -qq install git unzip curl ca-certificates gnupg build-essential ufw fail2ban sqlite3 jq htop debian-keyring debian-archive-keyring apt-transport-https

echo "== node $NODE_VERSION"
if [ "$(/usr/local/bin/node -v 2>/dev/null || true)" != "$NODE_VERSION" ]; then
  tmp=$(mktemp -d)
  cd "$tmp"
  curl -fsSLO "https://nodejs.org/dist/$NODE_VERSION/node-$NODE_VERSION-linux-x64.tar.xz"
  curl -fsSLO "https://nodejs.org/dist/$NODE_VERSION/SHASUMS256.txt"
  grep " node-$NODE_VERSION-linux-x64.tar.xz\$" SHASUMS256.txt | sha256sum -c -
  mkdir -p /opt/node
  tar -xJf "node-$NODE_VERSION-linux-x64.tar.xz" -C /opt/node --strip-components=1
  ln -sf /opt/node/bin/node /usr/local/bin/node
  ln -sf /opt/node/bin/npm /usr/local/bin/npm
  ln -sf /opt/node/bin/npx /usr/local/bin/npx
  cd /
  rm -rf "$tmp"
fi
node -v
npm -v

echo "== caddy"
if ! command -v caddy >/dev/null; then
  curl -1sLf 'https://dl.cloudsmith.io/public/caddy/stable/gpg.key' | gpg --batch --yes --dearmor -o /usr/share/keyrings/caddy-stable-archive-keyring.gpg
  curl -1sLf 'https://dl.cloudsmith.io/public/caddy/stable/debian.deb.txt' > /etc/apt/sources.list.d/caddy-stable.list
  chmod o+r /usr/share/keyrings/caddy-stable-archive-keyring.gpg /etc/apt/sources.list.d/caddy-stable.list
  apt-get update -qq
  apt-get -y -qq install caddy
fi
caddy version

echo "== user"
id dfo >/dev/null 2>&1 || useradd --create-home --home-dir /srv/dfo --shell /bin/bash dfo
chmod 750 /srv/dfo

echo "== firewall"
ufw default deny incoming >/dev/null
ufw default allow outgoing >/dev/null
ufw allow 22/tcp >/dev/null
ufw allow 80/tcp >/dev/null
ufw allow 443/tcp >/dev/null
ufw allow 443/udp >/dev/null
ufw --force enable >/dev/null
ufw status | head -14

echo "== fail2ban"
systemctl enable --now fail2ban >/dev/null 2>&1
systemctl is-active fail2ban

echo "== deploy key"
sudo -u dfo -H bash -c '
  mkdir -p ~/.ssh && chmod 700 ~/.ssh
  [ -f ~/.ssh/github_deploy ] || ssh-keygen -q -t ed25519 -N "" -C "dfo-'"$(hostname)"'-deploy" -f ~/.ssh/github_deploy
  cat > ~/.ssh/config <<EOF
Host github.com
  IdentityFile ~/.ssh/github_deploy
  IdentitiesOnly yes
  StrictHostKeyChecking accept-new
EOF
  chmod 600 ~/.ssh/config
  cat ~/.ssh/github_deploy.pub
'
echo "== done"
