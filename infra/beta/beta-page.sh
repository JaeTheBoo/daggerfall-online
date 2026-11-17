#!/bin/bash
# Runs on the VPS: points a new build at the beta, puts it where the page is served, and serves it.
# Its one argument is the new build's directory. With none, it points the page already served at the beta again.
# The page never points at live, since the build is changed before it is served.
set -euo pipefail
WWW=/var/www/dfo-beta
NEW=${1:-$WWW}

cat > /tmp/beta-inject.mjs <<'NODE'
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
const file = `${process.argv[2]}/play/index.html`;
// charhome=1 keeps the character in its home on the relay. A tester turns it off with charhome=0.
const tag = `<script data-beta>(function(){try{
localStorage.setItem('dagger.account.service','https://beta-accounts.daggerfalljs.dev');
var q=new URLSearchParams(location.search),c=false;
if(q.get('server')!=='wss://beta-relay.daggerfalljs.dev'){q.set('server','wss://beta-relay.daggerfalljs.dev');c=true}
if(!q.get('gs')){q.set('gs','wss://beta-gs.daggerfalljs.dev');c=true}
if(!q.get('charhome')){q.set('charhome','1');c=true}
if(c)history.replaceState(null,'',location.pathname+'?'+q+location.hash);
}catch(e){}})();</script>`;
const put = (to, what) => {
  let html = readFileSync(to, 'utf8');
  html = html.replace(/<script data-beta>[\s\S]*?<\/script>/, '');
  if (!/<head[^>]*>/i.test(html)) throw new Error('no head in the page');
  writeFileSync(to, html.replace(/<head[^>]*>/i, (h) => `${h}\n${what}`));
};
put(file, tag);
// The staff page reads the same account service. It is opened without the game's page first, so it is told too;
// a build from before the page has none.
const staff = `${process.argv[2]}/staff/index.html`;
const staffTag = `<script data-beta>(function(){try{
localStorage.setItem('dagger.account.service','https://beta-accounts.daggerfalljs.dev');
}catch(e){}})();</script>`;
if (existsSync(staff)) put(staff, staffTag);
NODE
node /tmp/beta-inject.mjs "$NEW"
rm -f /tmp/beta-inject.mjs
chown -R root:root "$NEW"
chmod -R a+rX "$NEW"
if [ "$NEW" != "$WWW" ]; then
  rm -rf "$WWW.old"
  [ ! -d "$WWW" ] || mv "$WWW" "$WWW.old"
  mv "$NEW" "$WWW"
  rm -rf "$WWW.old"
fi

# The desktop app's own files (its installer and the update word its copies read, app/ptr.builder.json) are kept
# beside the page, in a folder no new build replaces. The update word is never served stale.
CLIENT=/var/www/dfo-beta-client
mkdir -p "$CLIENT"

# Each part of the VPS writes its own site; the Caddyfile only gathers them.
mkdir -p /etc/caddy/sites
cat > /etc/caddy/sites/page.caddy <<EOF
beta.daggerfalljs.dev {
	handle_path /client/* {
		root * $CLIENT
		header /latest.yml Cache-Control no-cache
		file_server
	}
	handle {
		root * $WWW
		encode zstd gzip
		file_server
	}
}
EOF
grep -qx 'import sites/\*.caddy' /etc/caddy/Caddyfile 2>/dev/null || echo 'import sites/*.caddy' > /etc/caddy/Caddyfile
caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile 2>&1 | tail -1
systemctl reload caddy
systemctl is-active caddy
