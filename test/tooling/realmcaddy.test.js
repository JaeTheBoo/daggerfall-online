// The box's Caddy carries every player's sockets, and it closes them all when its config reloads. So the stack and the
// page reload it only when its config changed, the relay's and the game server's proxies keep a socket open through a
// reload, and the internal site the relay and the game server call the account service on names no address, as
// Cloudflare's bindings named none. These read the scripts as text and run the reload's check on a made-up config.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import { STORE_LOAD_PATH, STORE_SAVE_PATH } from '../../infra/accounts/node/storeDoor.mjs';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
const realm = read('infra/realm/realm.sh');
const stack = read('infra/realm/realm-stack.sh');
const vault = read('infra/realm/vault-stack.sh');
const page = read('infra/realm/realm-page.sh');
/** The account service's internal site in the stack's Caddyfile. */
const internalSite = /\nhttp:\/\/:8787 \{\n[\s\S]*?\n\}\n/.exec(stack)?.[0] ?? '';

test("the stack and the page reload Caddy only when its config changed, read before they write it", () => {
  for (const [name, script] of [['realm-stack.sh', stack], ['realm-page.sh', page]]) {
    assert.doesNotMatch(script, /^systemctl reload caddy$/m, `${name} never reloads unasked`);
    const before = script.indexOf('CADDY_BEFORE=$(caddy_said)');
    assert.ok(before > 0, `${name} reads the config first`);
    assert.ok(before < script.indexOf('/etc/caddy/sites'), `${name} reads it before it writes`);
    assert.match(script, /^caddy_reload_if_changed "\$CADDY_BEFORE"$/m, name);
  }
});

test("the relay's and the game server's proxies keep a socket open through a reload; the internal site names no address", () => {
  assert.match(stack, /^STREAM_CLOSE_DELAY=\d+[hm]$/m);
  const relaySite = /\n\$RELAY_HOST \{\n[\s\S]*?\n\}\n/.exec(stack)?.[0] ?? '';
  const gameServerSite = /\n\$GAME_SERVER_HOST \{\n[\s\S]*?\n\}\n/.exec(stack)?.[0] ?? '';
  for (const [name, site] of [['relay', relaySite], ['game server', gameServerSite]]) {
    assert.match(site, /\n\t\tstream_close_delay \$STREAM_CLOSE_DELAY\n/, name);
  }
  assert.match(stack, /stream_close_delay %s\\n\\t\}\\n\}' "\$LINK_SELF" "\$RELAYS" "\$STREAM_CLOSE_DELAY"/, "the relay's link across the line too");
  assert.match(internalSite, /\n\tbind 127\.0\.0\.1\n/, 'only this box reaches it');
  assert.match(internalSite, /\n\t\theader_up -CF-Connecting-IP\n/, 'it names no address');
  assert.doesNotMatch(internalSite, /CF-Connecting-IP \{/, 'and sets none');
});

test("a stranger cannot reach the characters' store, and one service that runs away is stopped alone", () => {
  const accountsSite = /\n\$ACCOUNTS_HOST \{\n[\s\S]*?\n\}\n/.exec(stack)?.[0] ?? '';
  assert.match(accountsSite, /\n\t@store path \/v1\/store\/\*\n\trespond @store 404\n/, 'the public site answers for it');
  assert.doesNotMatch(internalSite, /@store/, 'the game server still reaches it inside the box');
  for (const path of [STORE_LOAD_PATH, STORE_SAVE_PATH]) assert.ok(path.startsWith('/v1/store/'), path);
  /** The unit a script writes under `name`. @param {string} script @param {string} name */
  const unit = (script, name) => new RegExp(`> /etc/systemd/system/\\$REALM_UNIT-${name}\\.service <<EOF\\n[\\s\\S]*?\\nEOF\\n`).exec(script)?.[0] ?? '';
  assert.match(unit(stack, 'accounts'), /\nMemoryMax=\$ACCOUNTS_MEMORY_MAX\n/);
  assert.match(unit(vault, 'accounts'), /\nMemoryMax=\$ACCOUNTS_MEMORY_MAX\n/);
  assert.match(unit(stack, 'relay@'), /\nMemoryMax=\$RELAY_MEMORY_MAX\n/);
  assert.match(unit(stack, 'gs'), /\nExecStart=/, 'the game server has a unit');
  assert.doesNotMatch(unit(stack, 'gs'), /MemoryMax/, 'and holds every room, so it is never stopped for its size');
  for (const name of ['ACCOUNTS_MEMORY_MAX', 'RELAY_MEMORY_MAX']) assert.match(realm, new RegExp(`^${name}=\\d+G$`, 'm'), `${name} is set where both stacks read it`);
});

const bashMissing = spawnSync('bash', ['--version']).status !== 0 && 'no bash here';

test('the reload check: the same config is left alone while Caddy runs; a changed one, or Caddy down, is reloaded', { skip: bashMissing }, () => {
  const box = mkdtempSync(join(tmpdir(), 'realm-caddy-')).replace(/\\/g, '/');
  try {
    mkdirSync(`${box}/etc/caddy/sites`, { recursive: true });
    writeFileSync(`${box}/etc/caddy/Caddyfile`, 'import sites/*.caddy\n');
    writeFileSync(`${box}/etc/caddy/sites/page.caddy`, 'page.example {\n}\n');
    const functions = realm.slice(realm.indexOf('caddy_said() {')).replaceAll('/etc/caddy', `${box}/etc/caddy`);
    const run = (/** @type {string} */ middle, /** @type {boolean} */ running) => {
      const standIn = `systemctl() { if [ "$1" = is-active ]; then ${running ? 'return 0' : 'return 3'}; fi; echo "$*" >> '${box}/calls'; }\n`;
      writeFileSync(`${box}/calls`, '');
      const script = `set -euo pipefail\n${standIn}${functions}\nBEFORE=$(caddy_said)\n${middle}\ncaddy_reload_if_changed "$BEFORE"\n`;
      const r = spawnSync('bash', ['-c', script], { encoding: 'utf8' });
      assert.equal(r.status, 0, r.stderr);
      return readFileSync(`${box}/calls`, 'utf8').trim();
    };
    assert.equal(run(`printf 'page.example {\\n}\\n' > '${box}/etc/caddy/sites/page.caddy'`, true), '', 'the same config, written again');
    assert.equal(run(`printf 'page.example {\\n\\tfile_server\\n}\\n' > '${box}/etc/caddy/sites/page.caddy'`, true), 'reload caddy');
    assert.equal(run(`printf 'staff.example {\\n}\\n' > '${box}/etc/caddy/sites/staff.caddy'`, true), 'reload caddy', 'a new site');
    assert.equal(run(':', false), 'reload caddy', 'Caddy down');
  } finally {
    rmSync(box, { recursive: true, force: true });
  }
});
