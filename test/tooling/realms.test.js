// A box serves one realm, the beta or live, and the same stack scripts stand up either. realms.mjs is the one table of
// their names, realm.sh reads and guards the box's record of its realm, and every script that runs from a copy
// outside the checkout reads the same record. Live keeps every setting of Cloudflare's configs, at live's addresses,
// and lets any member of the server in.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { REALMS, REALM_HOSTS, DEFAULT_REALM, realmOf, realmShellLines } from '../../infra/realm/realms.mjs';
import { realmAccountToml, realmRelayToml, discordAddressesOf, gameServerUrlOf, signInOf, REALM_DISCORD, LIVE_RELAY_SETTINGS } from '../../infra/realm/realmConfigs.mjs';
import { RELAY_CFG_VARS, relayCfgValue } from '../../src/net/relayCfg.js';
import { grantModeOf } from '../../src/net/grantLaw.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const read = (path) => readFileSync(join(root, path), 'utf8').replace(/\r\n/g, '\n');
const posix = (path) => path.replace(/\\/g, '/');
const RECORD_READ = '$(cat /srv/dfo/realm 2>/dev/null || echo beta)';
/** A script's or config's text with its comment lines left out. */
const uncommented = (text) => text.split('\n').filter((line) => !/^\s*#/.test(line)).join('\n');
/** A config's value for one name, or null for a name it does not set. */
const valueOf = (toml, name) => new RegExp(`^${name} = "([^"\\n]*)"$`, 'm').exec(toml)?.[1] ?? null;

test('the realms are the beta and live, the beta when none is named, and a word that is no realm starts nothing', () => {
  assert.deepEqual([...REALMS], ['beta', 'live']);
  assert.equal(DEFAULT_REALM, 'beta');
  assert.deepEqual([realmOf(undefined), realmOf(''), realmOf(' live ')], ['beta', 'beta', 'live']);
  for (const bad of ['prod', 'Live', 'beta2']) assert.throws(() => realmOf(bad), /REALM is beta or live/);
});

test("each realm has its own folders, units and names, and no name is two realms'", () => {
  for (const realm of REALMS) {
    const lines = Object.fromEntries(realmShellLines(realm).map((line) => [line.slice(0, line.indexOf('=')), line.slice(line.indexOf('=') + 1)]));
    assert.equal(lines.REALM_DIR, `/srv/dfo/${realm}`);
    assert.equal(lines.REALM_UNIT, `dfo-${realm}`);
    assert.equal(lines.REALM_CONFIG, `wrangler.${realm}.toml`);
    assert.equal(lines.REALM_GRANT_AUDIENCE, realm, 'a grant signed for one realm opens in no other');
    assert.equal(lines.ACCOUNTS_HOST, REALM_HOSTS[realm].accounts);
    assert.equal(lines.GAME_SERVER_HOST, REALM_HOSTS[realm].gameServer);
  }
  const names = REALMS.flatMap((realm) => {
    const hosts = REALM_HOSTS[realm];
    return [hosts.page, ...hosts.pageAliases, hosts.accounts, hosts.relay, hosts.gameServer, hosts.staff];
  });
  assert.equal(new Set(names).size, names.length);
  assert.deepEqual(REALM_HOSTS.live, { page: 'daggerfalljs.dev', pageAliases: ['www.daggerfalljs.dev'], accounts: 'accounts.daggerfalljs.dev', relay: 'relay.daggerfalljs.dev', gameServer: 'gs.daggerfalljs.dev', staff: 'staff.daggerfalljs.dev' });
});

test("realm.sh takes the box's recorded realm, the beta with none, and stops a run that names the other one", () => {
  const dir = posix(mkdtempSync(join(tmpdir(), 'realm-')));
  const record = `${dir}/realm`;
  const sourced = read('infra/realm/realm.sh');
  assert.ok(sourced.includes('REALM_RECORD=/srv/dfo/realm\n'), 'the record the stack writes');
  writeFileSync(`${dir}/realm.sh`, sourced.replace('REALM_RECORD=/srv/dfo/realm\n', `REALM_RECORD=${record}\n`));
  const run = (named, held) => {
    rmSync(record, { force: true });
    if (held) writeFileSync(record, `${held}\n`);
    const env = { ...process.env, APP: posix(root) };
    delete env.REALM;
    if (named !== undefined) env.REALM = named;
    const r = spawnSync('bash', ['-c', `set -euo pipefail\n. "$1"\nprintf '%s %s %s' "$REALM" "$REALM_DIR" "$ACCOUNTS_HOST"`, 'bash', `${dir}/realm.sh`], { encoding: 'utf8', env });
    return { status: r.status, out: r.stdout.trim() };
  };
  try {
    assert.deepEqual(run(undefined, null), { status: 0, out: 'beta /srv/dfo/beta beta-accounts.daggerfalljs.dev' }, 'no record, none named: the beta');
    assert.deepEqual(run(undefined, 'live'), { status: 0, out: 'live /srv/dfo/live accounts.daggerfalljs.dev' }, 'none named: the recorded one');
    assert.deepEqual(run('live', null), { status: 0, out: 'live /srv/dfo/live accounts.daggerfalljs.dev' }, 'a new box takes the one named');
    assert.deepEqual(run('live', 'live'), { status: 0, out: 'live /srv/dfo/live accounts.daggerfalljs.dev' });
    const other = run('live', 'beta');
    assert.equal(other.status, 1, 'the other realm: stopped');
    assert.match(other.out, /this box serves the beta realm, not live: take it off with realm-retire\.sh first/);
    assert.equal(run('prod', null).status, 1, 'no such realm');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('the stacks record their realm once their checks pass and before they write a key, and every script run from a copy reads that record', () => {
  const stack = read('infra/realm/realm-stack.sh');
  const lines = stack.split('\n');
  const sourced = lines.indexOf('. "$APP/infra/realm/realm.sh"');
  const recorded = lines.indexOf('printf \'%s\\n\' "$REALM" > "$REALM_RECORD"');
  assert.ok(sourced > 0 && sourced < lines.findIndex((line) => line.startsWith('RELAY_PROCS=')), 'the realm is read first');
  assert.ok(recorded > lines.findIndex((line) => line.includes('the account service runs across the line')), 'after the checks that can stop the run');
  assert.ok(recorded < lines.indexOf('echo "== keys and configs"'), 'before any key is written');
  assert.ok(read('infra/realm/vault-stack.sh').includes('printf \'%s\\n\' "$REALM" > "$REALM_RECORD"'), 'the VPS records its realm too');
  for (const copy of ['infra/backup/backup-client.sh', 'infra/live-move/live-swap.sh', 'infra/realm/secret-door.sh', 'infra/realm/grant-key.sh', 'infra/ops/ops-box.sh']) {
    assert.ok(read(copy).includes(RECORD_READ), `${copy} reads the record`);
    assert.doesNotMatch(uncommented(read(copy)), /\/srv\/dfo\/beta\/(state|secrets)|dfo-beta-(gs|accounts|relay)/, `${copy} names no realm's folder or unit of its own`);
  }
});

/** Every `NAME = value` line a config sets, in order, comments left out. */
const settingsOf = (toml) => [...uncommented(toml).matchAll(/^([A-Z][A-Z_0-9]*) = (.*)$/gm)].map((m) => [m[1], m[2]]);
/**
 * The repository's account config with every name list filled, as the box's secrets file fills them, so a realm's
 * handling of the lists is read. @param {string} toml
 */
const withListsFilled = (toml) => toml.replace(/^([A-Z_0-9]*_HANDLES|DISCORD_MODERATORS|OWNER_KEYS) = ""$/gm, '$1 = "Somebody"');

/**
 * That live's config holds every setting the repository's does, at the same value, and sets no name twice. `own`
 * names the settings the box sets for itself.
 */
function holdsEverySetting(cloudflare, live, own = []) {
  const ours = settingsOf(live);
  const names = ours.map(([name]) => name);
  assert.deepEqual(names.filter((name, at) => names.indexOf(name) !== at), [], 'no setting is named twice');
  const kept = new Map(ours);
  let compared = 0;
  for (const [name, value] of settingsOf(cloudflare)) {
    if (own.includes(name)) continue;
    assert.equal(kept.get(name), value, `live keeps ${name}`);
    compared++;
  }
  assert.ok(compared > 15, `the comparison read the settings (${compared})`);
  assert.equal(uncommented(live).includes('workers.dev'), false, "no Cloudflare address is left in live's");
}

test("live's account config keeps every setting Cloudflare's holds, the staff lists too, and puts Discord beside the password at live's own addresses", () => {
  const cloudflare = withListsFilled(read('server-account/wrangler.toml'));
  const live = realmAccountToml(cloudflare, { realm: 'live' });
  const beta = realmAccountToml(cloudflare);
  holdsEverySetting(cloudflare, live);
  assert.equal(valueOf(live, 'GS_GRANT_AUDIENCE'), 'live');
  assert.equal(valueOf(beta, 'GS_GRANT_AUDIENCE'), 'beta');
  assert.equal(valueOf(cloudflare, 'MODERATOR_HANDLES'), 'Somebody', 'the lists are filled, so keeping them is read');
  for (const name of ['DISCORD_MOD_CHANNEL', 'DISCORD_PUBLIC_KEY', 'DISCORD_MODERATORS', 'PATREON_CLIENT_ID', 'PATREON_TIERS', 'MODERATOR_HANDLES', 'OWNER_KEYS', 'DUNGEON_MASTER_HANDLES']) {
    assert.equal(valueOf(beta, name), '', `the beta blanks ${name}`);
  }
  assert.equal(valueOf(beta, 'DISCORD_INVITE_URL'), valueOf(cloudflare, 'DISCORD_INVITE_URL'), 'the beta keeps the invite');
  assert.equal(valueOf(beta, 'FOUNDER_HANDLES'), valueOf(cloudflare, 'FOUNDER_HANDLES'), 'the beta keeps the title lists');
  assert.deepEqual([valueOf(live, 'DISCORD_LOGIN'), valueOf(live, 'DISCORD_LOGIN_ROLES'), valueOf(live, 'DISCORD_LOGIN_ANY_MEMBER')], ['on', '', 'on'], 'Discord beside the password; any member, were it the only way in');
  assert.deepEqual([valueOf(beta, 'DISCORD_LOGIN'), valueOf(beta, 'DISCORD_LOGIN_ROLES'), valueOf(beta, 'DISCORD_LOGIN_ANY_MEMBER')], ['only', REALM_DISCORD.betaEntryRoles.join(','), null], 'the beta keeps Discord alone, and its roles');
  assert.equal(valueOf(realmAccountToml(cloudflare, { realm: 'live', signIn: 'only' }), 'DISCORD_LOGIN'), 'only', 'a run that names a way in is taken at its word');
  assert.deepEqual([signInOf('live'), signInOf('beta')], ['on', 'only']);
  assert.equal(valueOf(live, 'DISCORD_ADMIN_ROLES'), REALM_DISCORD.admins.join(','), 'the same admins');
  const addresses = discordAddressesOf('live');
  assert.deepEqual([valueOf(live, 'DISCORD_LOGIN_REDIRECT'), valueOf(live, 'DISCORD_LOGIN_PAGE'), valueOf(live, 'STAFF_DISCORD_PAGE')], [addresses.redirect, addresses.page, addresses.staffPage]);
  assert.equal(addresses.redirect, 'https://accounts.daggerfalljs.dev/v1/auth/discord/callback');
  assert.throws(() => realmAccountToml(cloudflare, { realm: 'live', developers: ['someone'] }), /live keeps Cloudflare's DEVELOPER_HANDLES/);
});

test("live's relay config keeps every setting Cloudflare's holds, the boss count's line too, and sends the dungeons to live's own game server", () => {
  const cloudflare = read('server/wrangler.toml');
  const live = realmRelayToml(cloudflare, 'PUBKEY', { realm: 'live' });
  const beta = realmRelayToml(cloudflare, 'PUBKEY');
  holdsEverySetting(cloudflare, live, ['IDENTITY_PUBLIC_KEY']);
  assert.equal(valueOf(live, 'IDENTITY_PUBLIC_KEY'), 'PUBKEY', "the box's own key");
  assert.equal(valueOf(beta, 'GATE_DISCORD_ROLE'), '', 'the beta pings no live role');
  assert.match(beta, /^BOSS_BODY = ".*enforce.*"$/m, 'the beta counts bodies');
  assert.equal(valueOf(live, 'GAME_SERVER_FOES'), gameServerUrlOf('live'));
  assert.equal(valueOf(live, 'MOD_FEED_URL'), `https://${REALM_HOSTS.live.accounts}/v1/mod/feed`);
  assert.equal(valueOf(beta, 'MOD_FEED_URL'), `https://${REALM_HOSTS.beta.accounts}/v1/mod/feed`, "the beta feeds the beta's own service");
  const betaAccounts = realmAccountToml(read('server-account/wrangler.toml'));
  assert.equal(valueOf(betaAccounts, 'RELAY_LAW_URL'), `https://${REALM_HOSTS.beta.relay}/v1/law`, "the beta's orders go to the beta's own relay");
});

test("live's relay starts with the run-time settings live's hub held: the lease door on, and every other one at its default, as on Cloudflare", () => {
  const cloudflare = read('server/wrangler.toml');
  const live = realmRelayToml(cloudflare, 'PUBKEY', { realm: 'live' });
  const beta = realmRelayToml(cloudflare, 'PUBKEY');
  const relayVars = Object.values(RELAY_CFG_VARS);
  for (const name of Object.keys(LIVE_RELAY_SETTINGS)) assert.ok(relayVars.includes(name), `${name} is a relay setting's var`);
  // as the relay reads them: the hub's storage empty on the box, each setting the var's
  const env = Object.fromEntries(relayVars.map((name) => [name, valueOf(live, name)]).filter(([, value]) => value !== null));
  const inForce = (/** @type {string} */ key) => relayCfgValue({}, env, key);
  assert.deepEqual(
    ['leaseDoor', 'grantMode', 'grantDoor', 'lootDoor', 'groundGate', 'grantRoll', 'grantStrip', 'sdCollapse'].map(inForce),
    ['on', undefined, undefined, undefined, undefined, undefined, undefined, undefined],
  );
  assert.equal(grantModeOf(inForce('grantMode')), 'measure', 'the spawn grants are measured, as on Cloudflare');
  const names = settingsOf(live).map(([name]) => name);
  assert.deepEqual(names.filter((name, at) => names.indexOf(name) !== at), [], 'no setting is named twice');
  // the beta's own hub keeps its own: its config gains none of live's
  for (const name of Object.keys(LIVE_RELAY_SETTINGS)) assert.equal(valueOf(beta, name), valueOf(cloudflare, name), `the beta's ${name} is Cloudflare's`);
});

test('realm-retire.sh takes off only the realm it is named, and only the one the box serves, before it touches anything', () => {
  const retire = read('infra/realm/realm-retire.sh');
  const dir = posix(mkdtempSync(join(tmpdir(), 'retire-')));
  const record = `${dir}/realm`;
  // the checks alone: everything from the backup on is cut, so a check that lets a slip through reaches the marker
  const checks = retire.slice(0, retire.indexOf('echo "== a backup')).replace('REALM_RECORD=/srv/dfo/realm\n', `REALM_RECORD=${record}\n`).replaceAll('/srv/dfo/$said', `${dir}/$said`);
  writeFileSync(`${dir}/checks.sh`, `${checks}\necho passed\n`);
  const run = (named, held) => {
    rmSync(record, { force: true });
    if (held) writeFileSync(record, `${held}\n`);
    const r = spawnSync('bash', [`${dir}/checks.sh`, ...(named ? [named] : [])], { encoding: 'utf8' });
    return { status: r.status, out: r.stdout.trim() };
  };
  try {
    mkdirSync(`${dir}/beta`);
    assert.deepEqual(run(undefined, 'beta'), { status: 1, out: 'name the realm to take off: beta or live' });
    assert.deepEqual(run('live', 'beta'), { status: 1, out: 'this box serves the beta realm, not live: nothing changed' });
    assert.deepEqual(run('live', null), { status: 1, out: 'this box serves the beta realm, not live: nothing changed' }, 'no record: the beta');
    assert.deepEqual(run('beta', 'live'), { status: 1, out: 'this box serves the live realm, not beta: nothing changed' });
    assert.equal(run('beta', 'beta').out, 'passed');
    assert.equal(run('beta', null).out, 'passed', 'no record: the beta, which it may take off');
    rmSync(`${dir}/beta`, { recursive: true });
    assert.equal(run('beta', 'beta').status, 1, 'a realm with no folder here: nothing changed');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  const lines = retire.split('\n');
  const backup = lines.findIndex((line) => line.includes('infra/backup/backup-client.sh" keep "retire-$said"'));
  assert.ok(backup > 0 && backup < lines.findIndex((line) => line.startsWith('systemctl disable')), 'the snapshot comes before any unit stops');
  assert.equal(lines.at(-3), 'rm -f "$REALM_RECORD"', 'the record goes last, so a run that stops halfway still names the realm');
  assert.doesNotMatch(retire, /rm -rf "?\/srv\/dfo\/\$said"?/, "the realm's folder stays");
});
