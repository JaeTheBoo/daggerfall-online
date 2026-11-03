#!/bin/bash
# Runs on the VPS after the build lands in /var/www/dfo-beta: points the page at the beta, and serves it.
set -euo pipefail
WWW=/var/www/dfo-beta

cat > /tmp/beta-inject.mjs <<'NODE'
import { readFileSync, writeFileSync } from 'node:fs';
const file = '/var/www/dfo-beta/play/index.html';
const tag = `<script data-beta>(function(){try{
localStorage.setItem('dagger.account.service','https://beta-accounts.daggerfalljs.dev');
var q=new URLSearchParams(location.search),c=false;
if(q.get('server')!=='wss://beta-relay.daggerfalljs.dev'){q.set('server','wss://beta-relay.daggerfalljs.dev');c=true}
if(!q.get('gs')){q.set('gs','wss://beta-gs.daggerfalljs.dev');c=true}
if(c)history.replaceState(null,'',location.pathname+'?'+q+location.hash);
}catch(e){}})();</script>`;
let html = readFileSync(file, 'utf8');
html = html.replace(/<script data-beta>[\s\S]*?<\/script>/, '');
if (!/<head[^>]*>/i.test(html)) throw new Error('no head in the page');
writeFileSync(file, html.replace(/<head[^>]*>/i, (h) => `${h}\n${tag}`));
NODE
node /tmp/beta-inject.mjs
rm -f /tmp/beta-inject.mjs
chown -R root:root "$WWW"
chmod -R a+rX "$WWW"

cat > /etc/caddy/Caddyfile <<'EOF'
beta.daggerfalljs.dev {
	root * /var/www/dfo-beta
	encode zstd gzip
	file_server
}
EOF
caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile 2>&1 | tail -1
systemctl reload caddy
systemctl is-active caddy
