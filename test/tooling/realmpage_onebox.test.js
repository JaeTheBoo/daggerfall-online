// One box can run a whole realm: realm-stack.sh with no VAULT_AT runs the account service beside the relay and the
// game server, and realm-page.sh serves the page there too. The stack's Caddyfile gathers the sites the other parts
// write, and the page's script never replaces it, which would drop the realm's services. The page is built from the
// box's own checkout in a worktree of its own, so the services' checkout and its packages stay as they are.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, mkdtempSync, rmSync, existsSync, mkdirSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import { discordAddressesOf } from '../../infra/realm/realmConfigs.mjs';
import { REALMS, REALM_HOSTS } from '../../infra/realm/realms.mjs';

const read = (file) => readFileSync(new URL(`../../infra/realm/${file}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const stack = read('realm-stack.sh');
const page = read('realm-page.sh');
const GATHER = 'import sites/*.caddy';
const posix = (path) => path.replace(/\\/g, '/');

test("one box: the stack's Caddyfile gathers sites/, made before Caddy reads it, where the page's script writes the page's site (mutant: the sites never gathered)", () => {
  const start = stack.indexOf('cat > /etc/caddy/Caddyfile <<EOF\n');
  assert.ok(start > 0, 'the stack writes the Caddyfile whole');
  const caddyfile = stack.slice(start, stack.indexOf('\nEOF\n', start)).split('\n');
  assert.equal(caddyfile.at(-1), GATHER, 'its last line gathers the sites');
  const made = stack.indexOf('mkdir -p /etc/caddy/sites');
  assert.ok(made > start && made < stack.indexOf('caddy validate --config /etc/caddy/Caddyfile', start), 'the folder is made before the file is checked');
  assert.ok(page.includes('cat > /etc/caddy/sites/page.caddy <<EOF\n'), "and the page's site is written there");
});

test("one box: the page's script stops before it changes anything while the Caddyfile is the stack's and gathers no sites, and otherwise ends with one that does (mutant: the stack's Caddyfile replaced)", () => {
  const from = page.indexOf('if ! grep -qx');
  const guard = page.slice(from, page.indexOf('\nfi\n', from) + 3);
  const gather = page.split('\n').find((l) => l.startsWith(`grep -qx 'import sites/\\*.caddy' "$CADDYFILE"`));
  assert.ok(gather, 'the script writes the gathering line where it is missing');
  assert.ok(from < page.indexOf('if [ "$NEW" = --build ]') && from < page.indexOf('mv "$NEW" "$WWW"'), 'the check comes before the build and the swap');
  const dir = mkdtempSync(join(tmpdir(), 'caddy-'));
  const file = posix(join(dir, 'Caddyfile'));
  try {
    for (const realm of REALMS) {
      const hosts = REALM_HOSTS[realm];
      const run = (held) => {
        if (held === null) rmSync(file, { force: true });
        else writeFileSync(file, held);
        const r = spawnSync('bash', ['-c', `set -euo pipefail\nCADDYFILE="$1"; RELAY_HOST="$2"\n${guard}\n${gather}\n`, 'bash', file, hosts.relay], { encoding: 'utf8' });
        return { status: r.status, out: r.stdout, held: existsSync(file) ? readFileSync(file, 'utf8') : null };
      };
      const stackFile = `${hosts.accounts} {\n}\n\n${hosts.relay} {\n}\n`;
      const refused = run(stackFile);
      assert.equal(refused.status, 1, `the ${realm} stack's, gathering nothing yet: stopped`);
      assert.match(refused.out, /run realm-stack\.sh again first/);
      assert.equal(refused.held, stackFile, 'and left as it was');
      assert.deepEqual(run(`${stackFile}\n${GATHER}\n`), { status: 0, out: '', held: `${stackFile}\n${GATHER}\n` }, "the stack's, gathering them: kept");
      assert.deepEqual(run(`${GATHER}\n`), { status: 0, out: '', held: `${GATHER}\n` }, "the VPS's: kept");
      assert.deepEqual(run(`${hosts.page} {\n}\n`), { status: 0, out: '', held: `${GATHER}\n` }, "the page's own from before sites/: replaced");
      assert.deepEqual(run(null), { status: 0, out: '', held: `${GATHER}\n` }, 'none yet: made');
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("one box: --build builds the checkout's own commit as dfo in a worktree of its own, installs its packages only when their lock changed, and serves that build (mutants: built in the services' checkout; the packages installed every run; a stamp left by a build stops the next)", () => {
  const start = page.indexOf('  sudo -u dfo -H env APP="$APP" BUILD="$BUILD" WWW="$WWW" bash -euo pipefail <<\'AS_DFO\'\n');
  assert.ok(start > 0, 'the build runs as dfo, which owns the checkout');
  const step = page.slice(start, page.indexOf('\nAS_DFO\n', start) + '\nAS_DFO\n'.length);
  assert.ok(page.split('\n').includes('APP=/srv/dfo/app') && page.split('\n').includes('BUILD=/srv/dfo/page-build'));
  assert.ok(page.includes('  cp -a "$BUILD/dist" "$NEW"\n'), 'what it serves is that build');

  const dir = posix(mkdtempSync(join(tmpdir(), 'pagebuild-')));
  const app = `${dir}/app`;
  const build = `${dir}/page-build`;
  const log = `${dir}/npm.log`;
  // npm stands in: it notes each call, and makes what the real one would
  mkdirSync(`${dir}/bin`);
  writeFileSync(`${dir}/bin/npm`, '#!/bin/bash\necho "$1" >> "$NPM_LOG"\ncase "$1" in ci) mkdir -p node_modules ;; run) mkdir -p dist && echo page > dist/index.html ;; esac\n', { mode: 0o755 });
  const git = (...args) => spawnSync('git', ['-C', app, '-c', 'user.name=t', '-c', 'user.email=t@t', ...args], { encoding: 'utf8' });
  const commit = (lock, stamp) => {
    writeFileSync(`${app}/package-lock.json`, lock);
    writeFileSync(`${app}/stamp.js`, stamp);
    git('add', '-A');
    git('commit', '-q', '-m', 'c');
  };
  const run = () => {
    const r = spawnSync('bash', ['-c', `set -euo pipefail\nsudo() { shift 3; "$@"; }\nAPP="$1"; BUILD="$2"; WWW="$3"\n${step}`, 'bash', app, build, `${dir}/www`], {
      encoding: 'utf8',
      env: { ...process.env, PATH: `${dir}/bin:${process.env.PATH}`, NPM_LOG: log },
    });
    assert.equal(r.status, 0, r.stderr);
    return readFileSync(log, 'utf8').trim().split('\n');
  };
  try {
    mkdirSync(app);
    if (spawnSync('git', ['-C', app, 'init', '-q']).error) return;
    git('config', 'core.autocrlf', 'false');
    commit('lock 1\n', 'stamp 1\n');
    assert.deepEqual(run(), ['ci', 'run'], 'the first build installs its packages');
    assert.equal(readFileSync(`${build}/dist/index.html`, 'utf8'), 'page\n');
    assert.equal(existsSync(`${app}/node_modules`) || existsSync(`${app}/dist`), false, "the services' checkout is untouched");
    assert.deepEqual(run(), ['ci', 'run', 'run'], 'the same lock: built again, nothing installed');
    // a build that stopped leaves its stamp; the next commit is checked out over it
    writeFileSync(`${build}/stamp.js`, 'stamped\n');
    commit('lock 2\n', 'stamp 2\n');
    assert.deepEqual(run(), ['ci', 'run', 'run', 'ci', 'run'], 'a new lock: installed again');
    assert.equal(readFileSync(`${build}/stamp.js`, 'utf8'), 'stamp 2\n', "the checkout's own commit");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("the page's step writes its script into a folder only root opens, never a fixed /tmp path another user could make first, and serves the staff page's realm word as a file, once however often it runs", () => {
  assert.ok(!/\/tmp\//.test(page), 'no fixed path under /tmp');
  assert.ok(page.split('\n').includes('INJECT=$(mktemp -d)'), 'a folder made for the run');
  assert.ok(page.includes('node "$INJECT/realm-inject.mjs" "$NEW"\nrm -rf "$INJECT"\n'));
  const start = page.indexOf(`cat > "$INJECT/realm-inject.mjs" <<'NODE'\n`);
  const script = page.slice(page.indexOf('\n', start) + 1, page.indexOf('\nNODE\n', start));
  const dir = mkdtempSync(join(tmpdir(), 'inject-'));
  try {
    mkdirSync(join(dir, 'play'));
    mkdirSync(join(dir, 'staff'));
    mkdirSync(join(dir, 'discord'));
    writeFileSync(join(dir, 'discord', 'index.html'), '<html><head><title>back</title></head></html>');
    writeFileSync(join(dir, 'play', 'index.html'), '<html><head><title>play</title></head></html>');
    writeFileSync(join(dir, 'staff', 'index.html'), '<html><head><title>staff</title></head></html>');
    writeFileSync(join(dir, 'inject.mjs'), script);
    assert.ok(page.includes('ACCOUNTS_HOST=$ACCOUNTS_HOST RELAY_HOST=$RELAY_HOST GAME_SERVER_HOST=$GAME_SERVER_HOST node "$INJECT/realm-inject.mjs" "$NEW"\n'), "the script hears the realm's names");
    for (const realm of REALMS) {
      const hosts = REALM_HOSTS[realm];
      const env = { ...process.env, ACCOUNTS_HOST: hosts.accounts, RELAY_HOST: hosts.relay, GAME_SERVER_HOST: hosts.gameServer };
      for (let run = 0; run < 2; run++) assert.equal(spawnSync(process.execPath, [join(dir, 'inject.mjs'), dir], { encoding: 'utf8', env }).status, 0);
      const staff = readFileSync(join(dir, 'staff', 'index.html'), 'utf8');
      assert.equal(staff.split('<script data-realm').length - 1, 1, 'one tag after two runs');
      assert.match(staff, /<script data-realm src="\/realm\.js"><\/script>/, 'a file, so the policy runs no inline script, at the staff site\'s root');
      assert.equal(readFileSync(join(dir, 'staff', 'realm.js'), 'utf8'), `try{localStorage.setItem('dagger.account.service','https://${hosts.accounts}')}catch(e){}\n`, `the ${realm} service`);
      const play = readFileSync(join(dir, 'play', 'index.html'), 'utf8');
      assert.equal(play.split('<script data-realm>').length - 1, 1, "the game's tag once too");
      assert.ok(play.includes(`q.set('server','wss://${hosts.relay}')`) && play.includes(`q.set('gs','wss://${hosts.gameServer}')`), `the ${realm} relay and game server`);
      assert.ok(readFileSync(join(dir, 'discord', 'index.html'), 'utf8').includes(`localStorage.setItem('dagger.account.service','https://${hosts.accounts}')`), "the sign-in's return page is told the realm's service");
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("the staff page stands on its own site, with a policy that runs only its own scripts, talks only to itself and the realm's account service, and is never framed", () => {
  const policy = /^STAFF_POLICY="([^"]+)"$/m.exec(page)?.[1] ?? '';
  const parts = Object.fromEntries(policy.split(';').map((part) => part.trim().split(/\s+/)).map(([name, ...values]) => [name, values]));
  assert.deepEqual(parts['script-src'], ["'self'"], 'no inline or outside script');
  assert.deepEqual(parts['connect-src'], ["'self'", 'https://$ACCOUNTS_HOST'], "the realm's own account service");
  assert.deepEqual(parts['frame-ancestors'], ["'none'"]);
  assert.deepEqual([parts['object-src'], parts['base-uri']], [["'none'"], ["'none'"]]);
  const site = page.slice(page.indexOf('cat > /etc/caddy/sites/page.caddy <<EOF\n'), page.indexOf('\nEOF\n', page.indexOf('cat > /etc/caddy/sites/page.caddy')));
  assert.ok(page.split('\n').includes('STAFF_SITE=$STAFF_HOST'), "the realm's staff site");
  for (const realm of REALMS) assert.equal(`https://${REALM_HOSTS[realm].staff}/`, discordAddressesOf(realm).staffPage, `the ${realm} site's root is the page the service's sign-in sends a browser back to`);
  assert.ok(site.includes('\t@staff path /staff /staff/*\n\tredir @staff https://$STAFF_SITE/ 308\n'), "the game's site sends the staff page on");
  const staffSite = site.slice(site.indexOf('$STAFF_SITE {\n'));
  assert.ok(staffSite.startsWith('$STAFF_SITE {\n\theader {\n\t\tContent-Security-Policy "$STAFF_POLICY"\n\t\tX-Frame-Options DENY\n'), 'on every answer of the staff site');
  assert.ok(staffSite.includes('\trewrite / /staff/index.html\n\trewrite /realm.js /staff/realm.js\n'), 'the page and its realm word at the root');
  assert.ok(staffSite.includes('\t@old path /staff /staff/*\n\tredir @old / 308\n'), 'its old address goes to the root');
  assert.ok(staffSite.includes('\t@served path /staff/index.html /staff/realm.js /assets/* /art/daggerfall-enemy-expansion/* /art/daggerfall-enemy-expansion-repainted/*\n\thandle @served {\n'),
    "the staff page, the build's shared files and the Enemy Expansion art its Bestiary draws");
  assert.ok(staffSite.includes('\thandle {\n\t\trespond 404\n'), 'and nothing else of the game');
  assert.equal(site.slice(0, site.indexOf('$STAFF_SITE {\n')).includes('Content-Security-Policy'), false, "the game's own site is untouched");
});

test("a name that only sends a browser on to the realm's page keeps the path it was asked, and the beta has none", () => {
  const loop = page.split('\n').find((line) => line.startsWith('for alias in $PAGE_ALIASES; do'));
  assert.ok(loop, 'each alias gets a site of its own');
  assert.ok(page.includes('cat > /etc/caddy/sites/page.caddy <<EOF\n$ALIAS_SITES\n$PAGE_HOST {\n'), 'written beside the page');
  const sites = (realm) => {
    const hosts = REALM_HOSTS[realm];
    const r = spawnSync('bash', ['-c', `set -euo pipefail\nPAGE_HOST="$1"; PAGE_ALIASES="$2"; ALIAS_SITES=""\n${loop}\nprintf '%s' "$ALIAS_SITES"`, 'bash', hosts.page, hosts.pageAliases.join(' ')], { encoding: 'utf8' });
    assert.equal(r.status, 0, r.stderr);
    return r.stdout;
  };
  assert.equal(sites('live'), 'www.daggerfalljs.dev {\n\tredir https://daggerfalljs.dev{uri} 308\n}', "live's www goes to the page");
  assert.equal(sites('beta'), '', 'the beta has no other name');
});
