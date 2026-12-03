// The settings the staff page only shows (server-account/src/shownSettings.js): every name the three servers read from
// their environment, their Worker configs hold or the beta's stack sets is described by some list on the Settings tab
// or named as no setting, so a name added later shows up here until it is described. Each shown setting says what it
// controls and what it does unset, in the page's plain words; every name that looks like a secret is shown as one.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { SHOWN_SETTINGS, NOT_SETTINGS, SHOWN_GROUPS } from '../../server-account/src/shownSettings.js';
import { RESTART_SETTINGS } from '../../server-account/src/restartSettings.js';
import { RELAY_CFG_VARS } from '../../src/net/relayCfg.js';
import { wranglerConfig } from '../../infra/relay/relayConfig.mjs';
import { stringBreach } from '../../tools/plainText.mjs';

const ROOT = join(import.meta.dirname, '..', '..');
const SERVERS = ['accounts', 'relay', 'gs'];
/** Names that end in _KEY yet hold a public half or a public id: these are shown whole. */
const PUBLIC_KEYS = Object.freeze(['IDENTITY_PUBLIC_KEY', 'GATE_PUBLIC_KEY', 'GS_GRANT_PUBLIC_KEY', 'GS_SPAWN_KEY', 'DISCORD_PUBLIC_KEY']);
const LOOKS_SECRET = /SECRET|TOKEN|WEBHOOK|PRIVATE|_KEY$/;

const read = (path) => readFileSync(join(ROOT, path), 'utf8');
const sourceFiles = (dir) =>
  readdirSync(join(ROOT, dir)).flatMap((name) => {
    const path = `${dir}/${name}`;
    return statSync(join(ROOT, path)).isDirectory() ? sourceFiles(path) : /\.m?js$/.test(name) ? [path] : [];
  });
/** A read of a name from an environment: `env.NAME`, `env?.NAME`, `process.env.NAME`, `env['NAME']`, `env?.['NAME']`. */
const ENV_READ = /\benv\??\.([A-Z][A-Z0-9_]{2,})\b|\benv(?:\?\.)?\[\s*['"]([A-Z][A-Z0-9_]{2,})['"]\s*\]/g;
/** The names each file's code reads from an environment. @param {string[]} files */
const namesRead = (files) => new Set(files.flatMap((file) => [...read(file).matchAll(ENV_READ)].map((match) => match[1] ?? match[2])));

/** The names a Worker config's [vars] table sets, a multi-line string's lines aside. @param {string} toml */
function tomlVarNames(toml) {
  const names = [];
  let table = '';
  let inLongString = false;
  for (const line of toml.split(/\r?\n/)) {
    if (inLongString) {
      inLongString = !line.includes('"""');
      continue;
    }
    const heading = /^\s*\[+([^\]]+)\]+\s*$/.exec(line);
    if (heading) table = heading[1].trim();
    const pair = /^([A-Z][A-Z0-9_]*)\s*=\s*(.*)$/.exec(line);
    if (table === 'vars' && pair) {
      names.push(pair[1]);
      inLongString = pair[2].startsWith('"""') && !pair[2].slice(3).includes('"""');
    }
  }
  return names;
}

/** The names a unit block of realm-stack.sh sets on its Environment lines. @param {string} stack @param {string} unit */
function unitNames(stack, unit) {
  const start = stack.indexOf(`cat > /etc/systemd/system/${unit} <<EOF`);
  assert.ok(start >= 0, `realm-stack.sh writes ${unit}`);
  const block = stack.slice(start, stack.indexOf('\nEOF', start));
  return [...block.matchAll(/^Environment=([A-Z][A-Z0-9_]+)=/gm)].map((match) => match[1]);
}

/** Every name the servers read, their Worker configs hold, or the beta's stack writes for them to read. */
function namesTheServersRead() {
  const serverCode = ['game-server/src', 'server/src', 'src/net', 'server-account/src'].flatMap(sourceFiles);
  const names = namesRead(serverCode);
  for (const toml of ['server/wrangler.toml', 'server-account/wrangler.toml']) for (const name of tomlVarNames(read(toml))) names.add(name);
  assert.deepEqual(tomlVarNames(read('server/wrangler.toml')), Object.keys(wranglerConfig(read('server/wrangler.toml')).vars), "the names the relay's own reader finds");
  // names read by a name held in a table: the handle lists and the cell tree's thresholds
  for (const file of serverCode) for (const match of read(file).matchAll(/['"]([A-Z][A-Z0-9_]*_HANDLES)['"]/g)) names.add(match[1]);
  for (const match of read('server/src/cellMoves.js').matchAll(/['"](CELL_[A-Z0-9_]+)['"]/g)) names.add(match[1]);
  const stack = read('infra/realm/realm-stack.sh');
  for (const unit of ['$REALM_UNIT-gs.service', '$REALM_UNIT-accounts.service']) for (const name of unitNames(stack, unit)) names.add(name);
  // the env files' and relay.conf's lines the stack prints, and the laws it writes into them
  for (const line of stack.split('\n').filter((each) => /printf '/.test(each) && /secrets\/|relay\.conf/.test(each))) {
    for (const match of line.matchAll(/(?:printf '|\\n)([A-Z][A-Z0-9_]+)=/g)) names.add(match[1]);
  }
  for (const match of stack.matchAll(/^([A-Z][A-Z0-9_]+) (?:relay|gs|account)\.env /gm)) names.add(match[1]);
  return names;
}

const DESCRIBED = new Set([...RESTART_SETTINGS.map((setting) => setting.name), ...SHOWN_SETTINGS.map((setting) => setting.name), ...Object.values(RELAY_CFG_VARS), ...NOT_SETTINGS]);

test('every name the servers read, their configs hold or the stack sets is described on the Settings tab, or named as no setting', () => {
  const missing = [...namesTheServersRead()].filter((name) => !DESCRIBED.has(name)).sort();
  assert.deepEqual(missing, [], 'describe each in a shown list (server-account/src/shown*.js), or name it in NOT_SETTINGS');
});

test('every shown setting is one some server or its supervisor reads, and no name is in two lists', () => {
  const readAnywhere = new Set([...namesTheServersRead(), ...namesRead(['infra/accounts/run.mjs', 'infra/relay/relayConfig.mjs'])]);
  assert.deepEqual(SHOWN_SETTINGS.map((setting) => setting.name).filter((name) => !readAnywhere.has(name)), [], 'a shown setting nothing reads');
  const names = SHOWN_SETTINGS.map((setting) => setting.name);
  assert.equal(new Set(names).size, names.length, 'each shown once');
  const elsewhere = new Set([...RESTART_SETTINGS.map((setting) => setting.name), ...Object.values(RELAY_CFG_VARS), ...NOT_SETTINGS]);
  assert.deepEqual(names.filter((name) => elsewhere.has(name)), [], 'a shown setting is no restart setting, no relay setting and no binding');
});

test('each shown setting says which servers read it, what it controls, what each value does and what it does unset, in plain words', () => {
  for (const setting of SHOWN_SETTINGS) {
    assert.ok(setting.servers.length && setting.servers.every((server) => SERVERS.includes(server)) && new Set(setting.servers).size === setting.servers.length, setting.name);
    assert.ok(['choice', 'text'].includes(setting.kind), setting.name);
    assert.ok(setting.words && setting.unset && typeof setting.values === 'string', `${setting.name}: its words`);
    if (setting.kind === 'choice') assert.deepEqual(setting.options.map((option) => option.value), setting.choices, `${setting.name}: what each value does`);
    if (setting.secret) assert.deepEqual(setting.options, [], `${setting.name}: a secret lists no value`);
    if (setting.supervisor) assert.equal(setting.servers[0], 'accounts', `${setting.name}: only the account service has a supervisor`);
    for (const words of [setting.words, setting.unset, setting.values, ...setting.options.map((option) => option.words)]) {
      assert.equal(stringBreach(words), null, `${setting.name}: "${words}" is past the plain-text limits`);
    }
  }
  assert.deepEqual(SHOWN_GROUPS.map((group) => group.server), SERVERS, 'a group for each server');
});

test('every name that looks like a secret is shown as one, its value never on the page', () => {
  const looksSecret = SHOWN_SETTINGS.filter((setting) => LOOKS_SECRET.test(setting.name) && !PUBLIC_KEYS.includes(setting.name));
  assert.deepEqual(looksSecret.filter((setting) => !setting.secret).map((setting) => setting.name), []);
  assert.ok(looksSecret.length >= 10, 'the keys, tokens and webhooks are listed');
});
