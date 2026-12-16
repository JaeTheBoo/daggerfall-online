#!/bin/bash
# Points a build of the page at the box's realm (realm.sh), puts it where the page is served, and serves it. It runs
# on the box that serves the page: the VPS, or the one box that runs a whole realm (realm-stack.sh with no VAULT_AT).
#   realm-page.sh <directory>   serves the build in that directory
#   realm-page.sh --build       builds this box's checkout first, unless no file the page is built from changed since
#                               the page it serves was built (realm_page_after): then it serves that page as it is
#   realm-page.sh               points the page already served at the realm again
# The page never points at Cloudflare, since the build is changed before it is served.
set -euo pipefail
APP=/srv/dfo/app
# shellcheck source=infra/realm/realm.sh
. "$APP/infra/realm/realm.sh"
# Sourced whole on purpose, so SITE_POLICY and SITE_ENV each have one home. Its tests source it the same way, so a
# site-pull.sh that does not load fails CI before any deploy runs it.
# shellcheck source=infra/realm/site-pull.sh
. "$APP/infra/realm/site-pull.sh"
WWW=$REALM_WWW
BUILD=/srv/dfo/page-build
CADDYFILE=/etc/caddy/Caddyfile
ASKED=${1:-}
NEW=${1:-$WWW}
PAGE_COMMIT=

# On one box the Caddyfile is realm-stack.sh's. One that does not gather sites/ yet is never replaced, since that
# would drop the realm's services, so the run stops before it changes anything.
if ! grep -qx 'import sites/\*.caddy' "$CADDYFILE" 2>/dev/null && grep -qxF "$RELAY_HOST {" "$CADDYFILE" 2>/dev/null; then
  echo "$CADDYFILE is realm-stack.sh's and gathers no sites yet: run realm-stack.sh again first"
  exit 1
fi

# A deploy that moved only the services builds no page. The stack named the same commit to the game server.
if [ "$NEW" = --build ]; then
  page_after=$(realm_page_after) || page_after=
  if [ -d "$WWW" ] && [ -n "$page_after" ] && [ "$page_after" = "$(cat "$REALM_PAGE_RECORD" 2>/dev/null || true)" ]; then
    echo "== the page, kept: built from $page_after, and no file it is built from changed since"
    NEW=$WWW
  fi
fi

if [ "$NEW" = --build ]; then
  echo "== the page, built"
  PAGE_COMMIT=$(sudo -u dfo -H git -C "$APP" rev-parse HEAD)
  # The build has a worktree and packages of its own, so the services' checkout and its packages stay as they are.
  # Its packages are installed again only when their lock changed.
  sudo -u dfo -H env APP="$APP" BUILD="$BUILD" WWW="$WWW" bash -euo pipefail <<'AS_DFO'
commit=$(git -C "$APP" rev-parse HEAD)
[ -e "$BUILD/.git" ] || git -C "$APP" worktree add --quiet --detach "$BUILD" "$commit"
cd "$BUILD"
git checkout -q --force --detach "$commit"
lock=$(sha256sum package-lock.json | cut -c1-16)
if [ "$(cat node_modules/.dfo-lock 2>/dev/null)" != "$lock" ]; then
  npm ci --no-audit --no-fund --loglevel=error
  echo "$lock" > node_modules/.dfo-lock
fi
rm -rf dist
npm run build 2>&1 | tail -n 15
# The patch notes beside the game's page, read from the pull requests. With no answer from GitHub the page served now
# keeps its notes, and a build never fails for them.
node scripts/patchNotesFeed.mjs dist/play/patch-notes.json --keep "$WWW/play/patch-notes.json" || echo "the patch notes: none this build"
echo "built $(git rev-parse --short=12 HEAD)"
AS_DFO
  NEW=$WWW.next
  mkdir -p /var/www
  rm -rf "$NEW"
  cp -a "$BUILD/dist" "$NEW"
fi

# The step's script lives in a folder only root can open, so no other user can write it before node runs it as root.
INJECT=$(mktemp -d)
cat > "$INJECT/realm-inject.mjs" <<'NODE'
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
const file = `${process.argv[2]}/play/index.html`;
const accounts = `https://${process.env.ACCOUNTS_HOST}`;
const relay = `wss://${process.env.RELAY_HOST}`;
const gameServer = `wss://${process.env.GAME_SERVER_HOST}`;
// charhome=1 keeps the character in its home on the relay. A tester turns it off with charhome=0.
const tag = `<script data-realm>(function(){try{
localStorage.setItem('dagger.account.service','${accounts}');
var q=new URLSearchParams(location.search),c=false;
if(q.get('server')!=='${relay}'){q.set('server','${relay}');c=true}
if(!q.get('gs')){q.set('gs','${gameServer}');c=true}
if(!q.get('charhome')){q.set('charhome','1');c=true}
if(c)history.replaceState(null,'',location.pathname+'?'+q+location.hash);
}catch(e){}})();</script>`;
const put = (to, what) => {
  let html = readFileSync(to, 'utf8');
  html = html.replace(/<script data-realm[^>]*>[\s\S]*?<\/script>\n?/, '');
  if (!/<head[^>]*>/i.test(html)) throw new Error('no head in the page');
  writeFileSync(to, html.replace(/<head[^>]*>/i, (h) => `${h}\n${what}`));
};
put(file, tag);
// The staff page reads the same account service. It stands on its own site, where no game page tells it, so it is
// told too; a build from before the page has none. Its word is a file, since the page's policy runs no inline script,
// served at the staff site's /realm.js.
const staff = `${process.argv[2]}/staff/index.html`;
if (existsSync(staff)) {
  writeFileSync(`${process.argv[2]}/staff/realm.js`, `try{localStorage.setItem('dagger.account.service','${accounts}')}catch(e){}\n`);
  put(staff, '<script data-realm src="/realm.js"></script>');
}
// The Discord sign-in's return page collects a sign-in from the same service, so it is told too.
const discord = `${process.argv[2]}/discord/index.html`;
if (existsSync(discord)) put(discord, `<script data-realm>(function(){try{localStorage.setItem('dagger.account.service','${accounts}');}catch(e){}})();</script>`);
NODE
ACCOUNTS_HOST=$ACCOUNTS_HOST RELAY_HOST=$RELAY_HOST GAME_SERVER_HOST=$GAME_SERVER_HOST node "$INJECT/realm-inject.mjs" "$NEW"
rm -rf "$INJECT"
chown -R root:root "$NEW"
chmod -R a+rX "$NEW"
if [ "$NEW" != "$WWW" ]; then
  rm -rf "$WWW.old"
  [ ! -d "$WWW" ] || mv "$WWW" "$WWW.old"
  mv "$NEW" "$WWW"
  rm -rf "$WWW.old"
fi
# What the served page is built from: the checkout's commit after a build, and nothing known after a build handed in.
if [ -n "$PAGE_COMMIT" ]; then
  mkdir -p "${REALM_PAGE_RECORD%/*}"
  printf '%s\n' "$PAGE_COMMIT" > "$REALM_PAGE_RECORD"
elif [ -n "$ASKED" ] && [ "$ASKED" != --build ] && [ "$ASKED" != "$WWW" ]; then
  rm -f "$REALM_PAGE_RECORD"
fi

# The desktop app's own files (its installer and the update word its copies read, app/ptr.builder.json) are kept
# beside the page, in a folder no new build replaces. The update word is never served stale.
CLIENT=$REALM_CLIENT
mkdir -p "$CLIENT"

# Each part writes its own site, and the Caddyfile gathers them: on the VPS it does nothing else.
CADDY_BEFORE=$(caddy_said)
mkdir -p /etc/caddy/sites
# The staff tools stand on a site of their own, so no script of the game's pages runs beside them or reads what they
# keep. The staff site runs only its own scripts, talks to itself and the realm's account service alone, and is never
# shown inside another page. The staff page is its root; it serves that, the build's shared files and the Enemy
# Expansion art its Bestiary draws (public/art), nothing else.
STAFF_SITE=$STAFF_HOST
STAFF_POLICY="default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self' https://$ACCOUNTS_HOST; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'"
# A name that only sends a browser on to the page, such as live's www, keeps the path it was asked.
ALIAS_SITES=""
for alias in $PAGE_ALIASES; do ALIAS_SITES+=$(printf '%s {\n\tredir https://%s{uri} 308\n}\n' "$alias" "$PAGE_HOST"); done
# The Discord link to hand out is the page's /discord. It sends the browser to the account service's link, so the
# invite stays one setting (DISCORD_INVITE_URL). A 302, since a browser keeps a 301 after the invite changes. Only the
# bare path: /discord/ is the Discord sign-in's return page.
DISCORD_LINK=https://$ACCOUNTS_HOST/v1/discord
# dfo-website's page, which site-pull.sh puts in $REALM_SITE/served, answers /, /index.html and /site/* only where
# its file is there, so a box without it serves the game's page. Its answers carry the website's own policy
# (SITE_POLICY), which bounds whatever its page allows.
# The build names every file under /assets/ by its content, so a browser may keep those a year and never ask again.
# A returning player's load then skips a round trip for each of them. Only a file that is there is kept: a page that
# asks for one before its build is in place gets a miss that it asks again for.
cat > /etc/caddy/sites/page.caddy <<EOF
$ALIAS_SITES
$PAGE_HOST {
	@staff path /staff /staff/*
	redir @staff https://$STAFF_SITE/ 308
	redir /discord $DISCORD_LINK 302
	handle_path /client/* {
		root * $CLIENT
		header /latest.yml Cache-Control no-cache
		file_server
	}
	@sitepage {
		path / /index.html
		file {
			root $REALM_SITE/served
			try_files /index.html
		}
	}
	@siteasset {
		path /site/*
		file {
			root $REALM_SITE/served
			try_files {path}
		}
	}
	handle @sitepage {
		root * $REALM_SITE/served
		header {
			Content-Security-Policy "$SITE_POLICY"
			X-Content-Type-Options nosniff
			Referrer-Policy strict-origin-when-cross-origin
			Strict-Transport-Security max-age=31536000
			Cache-Control no-cache
		}
		file_server
	}
	handle @siteasset {
		root * $REALM_SITE/served
		header {
			Content-Security-Policy "$SITE_POLICY"
			X-Content-Type-Options nosniff
			Referrer-Policy strict-origin-when-cross-origin
			Strict-Transport-Security max-age=31536000
		}
		encode zstd gzip
		file_server
	}
	handle {
		root * $WWW
		encode zstd gzip
		@built {
			path /assets/*
			file
		}
		header @built Cache-Control "public, max-age=31536000, immutable"
		file_server
	}
}
$STAFF_SITE {
	header {
		Content-Security-Policy "$STAFF_POLICY"
		X-Frame-Options DENY
		X-Content-Type-Options nosniff
		Referrer-Policy no-referrer
		Strict-Transport-Security max-age=31536000
	}
	@old path /staff /staff/*
	redir @old / 308
	@page path / /realm.js
	header @page Cache-Control no-cache
	rewrite / /staff/index.html
	rewrite /realm.js /staff/realm.js
	@served path /staff/index.html /staff/realm.js /assets/* /art/daggerfall-enemy-expansion/* /art/daggerfall-enemy-expansion-repainted/*
	handle @served {
		root * $WWW
		encode zstd gzip
		file_server
	}
	handle {
		respond 404
	}
}
EOF
grep -qx 'import sites/\*.caddy' "$CADDYFILE" 2>/dev/null || echo 'import sites/*.caddy' > "$CADDYFILE"
caddy validate --config "$CADDYFILE" --adapter caddyfile 2>&1 | tail -1
caddy_reload_if_changed "$CADDY_BEFORE"
systemctl is-active caddy
# Once the owner has installed the website pull, each deploy writes its command and units again from this checkout.
# A refresh that fails never blocks a game deploy: it is said here, and the deploy goes on.
if [ -f "$SITE_ENV" ]; then
  bash "$APP/infra/realm/site-pull.sh" refresh || echo "== the website pull was not refreshed: run site-pull.sh refresh by hand"
fi
