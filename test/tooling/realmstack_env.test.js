// The realm stack's config step runs as dfo in a shell of its own, which hears only what its env line hands it. A name
// the step reads but neither sets nor is handed stops the run there under `set -u`, after part of the keys are written.
// The VPS stack's config step hands the homes' door on the same way, to the config it writes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { gatePublicKeyOf } from '../../tools/gatePublicKey.mjs';
import { spawnGrantsFromEnv } from '../../game-server/src/spawnGrant.js';
import { CELL_PACE_LAWS, cellPaceFromEnv } from '../../game-server/src/cellPace.js';
import { EVENT_ASK_LAWS } from '../../game-server/src/eventAsks.js';
import { BANK_MODES } from '../../game-server/src/seatVitals.js';
import { ARENA_PVP_MODES } from '../../server/src/arenaPvp.js';
import { STOCK_LAW_WORDS } from '../../src/net/realm/stockBook.js';
import { handOverModeOf, unprovedKeptOf } from '../../src/net/realm/handOverLaw.js';
import { lostByHome } from '../../server-account/src/lostSpoils.js';
import { metricsOn } from '../../server-account/src/staffMetrics.js';
import { METRICS_MODES, metricsFromEnv } from '../../src/net/metricsLaw.js';
import { realmAccountToml, realmRelayToml, betaDevelopersOf, BETA_DEVELOPERS_MAX, BETA_TITLE_LISTS, servedRoomsWrong, tideEnv, BETA_GS, TIDE_VARS } from '../../infra/realm/realmConfigs.mjs';
import { TIER_LISTS, TIER_GLYPH } from '../../server-account/src/titles.js';
import { STAFF_GLYPHS } from '../../src/net/staffCommands.js';
import { RESTART_UNITS } from '../../server-account/src/restartSettings.js';

const NAME = '[A-Za-z_][A-Za-z0-9_]*';
const script = readFileSync(new URL('../../infra/realm/realm-stack.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');

test('realm stack: the config step run as dfo is handed every name it reads from the caller', () => {
  const step = /^sudo -u dfo -H env ((?:[A-Z_][A-Z0-9_]*="\$[A-Z_][A-Z0-9_]*" )+)bash -euo pipefail <<'AS_DFO'\n([\s\S]*?)\nAS_DFO$/m.exec(
    script,
  );
  assert.ok(step, 'the config step is a heredoc run as dfo, its names handed on the env line');
  const handed = new Set([...step[1].matchAll(/([A-Z_][A-Z0-9_]*)="\$\1"/g)].map((m) => m[1]));
  const body = step[2].replace(/^\s*#.*$/gm, '');
  const own = new Set([
    ...[...body.matchAll(new RegExp(`^\\s*(${NAME})=`, 'gm'))].map((m) => m[1]),
    ...[...body.matchAll(new RegExp(`mapfile -t (${NAME})`, 'g'))].map((m) => m[1]),
  ]);
  const read = new Set([...body.matchAll(new RegExp(`\\$\\{?(${NAME})`, 'g'))].map((m) => m[1]));
  assert.deepEqual(
    [...read].filter((v) => !own.has(v) && !handed.has(v)),
    [],
    'names the step reads but neither sets nor is handed',
  );
  for (const v of ['CHAR_HOME', 'OWN_MODE', 'GS_FOES', 'CLAIMS', 'MOVES', 'GS_REACH', 'GS_FOE_SPELLS', 'GS_HELD_SWINGS', 'GS_RISE']) assert.ok(handed.has(v), `the step hears ${v}`);
  // the sign-in reaches the config this box's account service runs with: the realm's own unless named, and never kept
  assert.ok(handed.has('DISCORD_LOGIN'), 'the step hears DISCORD_LOGIN');
  assert.ok(script.split('\n').includes('DISCORD_LOGIN=${DISCORD_LOGIN:-}'), "the realm's own unless the caller says");
  assert.ok(script.split('\n').includes("case \"$DISCORD_LOGIN\" in '' | only | on) ;; *) echo \"DISCORD_LOGIN is only or on, not $DISCORD_LOGIN\"; exit 1 ;; esac"));
  assert.equal(/DISCORD_LOGIN.*>|>.*DISCORD_LOGIN/.test(script.split('\n').filter((l) => !l.trim().startsWith('#')).join('\n')), false, 'never kept for the next run');
  // what a rise with no reason meets is the game server's alone to read: unset unless said, written only when named
  assert.ok(script.split('\n').includes('GS_RISE=${GS_RISE:-}'));
  assert.ok(script.split('\n').includes("case \"$GS_RISE\" in '' | log | refuse) ;; *) echo \"GS_RISE is log or refuse, not $GS_RISE\"; exit 1 ;; esac"));
  assert.match(body, /if \[ -n "\$GS_RISE" \]; then\n\s*sed -i '\/\^GS_RISE=\/d' "\$REALM_DIR\/secrets\/gs\.env"\n\s*printf 'GS_RISE=%s\\n' "\$GS_RISE" >> "\$REALM_DIR\/secrets\/gs\.env"\nfi/);
  assert.ok(script.split('\n').includes("case \"$GS_HELD_SWINGS\" in '' | page | log | server) ;; *) echo \"GS_HELD_SWINGS is page, log or server, not $GS_HELD_SWINGS\"; exit 1 ;; esac"));
  assert.match(body, /if \[ -n "\$GS_HELD_SWINGS" \]; then\n\s*sed -i '\/\^GS_HELD_SWINGS=\/d' "\$REALM_DIR\/secrets\/gs\.env"\n\s*printf 'GS_HELD_SWINGS=%s\\n' "\$GS_HELD_SWINGS" >> "\$REALM_DIR\/secrets\/gs\.env"\nfi/);
  // who lands a foe's spell is the game server's alone to read, written only when the caller names it
  assert.ok(script.split('\n').includes("case \"$GS_FOE_SPELLS\" in '' | page | server) ;; *) echo \"GS_FOE_SPELLS is page or server, not $GS_FOE_SPELLS\"; exit 1 ;; esac"));
  assert.match(body, /if \[ -n "\$GS_FOE_SPELLS" \]; then\n\s*sed -i '\/\^GS_FOE_SPELLS=\/d' "\$REALM_DIR\/secrets\/gs\.env"\n\s*printf 'GS_FOE_SPELLS=%s\\n' "\$GS_FOE_SPELLS" >> "\$REALM_DIR\/secrets\/gs\.env"\nfi/);
  // the reach is one word the relay and the game server both read, so a named one is written for both
  assert.ok(script.split('\n').includes("case \"$GS_REACH\" in '' | bay | dungeons | indoors | all) ;; *) echo \"GS_REACH is bay, dungeons, indoors or all, not $GS_REACH\"; exit 1 ;; esac"));
  assert.match(body, /if \[ -n "\$GS_REACH" \]; then\n\s*sed -i '\/\^GS_REACH=\/d' "\$REALM_DIR\/secrets\/relay\.env" "\$REALM_DIR\/secrets\/gs\.env"\n\s*printf 'GS_REACH=%s\\n' "\$GS_REACH" >> "\$REALM_DIR\/secrets\/relay\.env"\n\s*printf 'GS_REACH=%s\\n' "\$GS_REACH" >> "\$REALM_DIR\/secrets\/gs\.env"\nfi/);
  assert.ok(script.split('\n').includes("case \"$MOVES\" in '' | log | on | off) ;; *) echo \"MOVES is log, on or off, not $MOVES\"; exit 1 ;; esac"));
  assert.match(body, /if \[ -n "\$MOVES" \]; then\n\s*sed -i '\/\^MOVES=\/d' "\$REALM_DIR\/secrets\/relay\.env"\n\s*printf 'MOVES=%s\\n' "\$MOVES" >> "\$REALM_DIR\/secrets\/relay\.env"\nfi/);
  // who credits a world event's kills is the relay's to read, written only when the caller names a mode
  assert.ok(handed.has('EVENT_KILLS'), 'the step hears EVENT_KILLS');
  assert.ok(script.split('\n').includes('EVENT_KILLS=${EVENT_KILLS:-}'), 'unset unless the caller says');
  assert.ok(script.split('\n').includes("case \"$EVENT_KILLS\" in '' | page | log | server) ;; *) echo \"EVENT_KILLS is page, log or server, not $EVENT_KILLS\"; exit 1 ;; esac"));
  assert.match(body, /if \[ -n "\$EVENT_KILLS" \]; then\n\s*sed -i '\/\^EVENT_KILLS=\/d' "\$REALM_DIR\/secrets\/relay\.env"\n\s*printf 'EVENT_KILLS=%s\\n' "\$EVENT_KILLS" >> "\$REALM_DIR\/secrets\/relay\.env"\nfi/);
  // the claims setting is written only when the caller names one of its three values, so a later run keeps it
  assert.ok(script.split('\n').includes("case \"$CLAIMS\" in '' | log | on | off) ;; *) echo \"CLAIMS is log, on or off, not $CLAIMS\"; exit 1 ;; esac"));
  assert.match(body, /if \[ -n "\$CLAIMS" \]; then\n\s*sed -i '\/\^CLAIMS=\/d' "\$REALM_DIR\/secrets\/relay\.env"\n\s*printf 'CLAIMS=%s\\n' "\$CLAIMS" >> "\$REALM_DIR\/secrets\/relay\.env"\nfi/);
});

test('realm stack: whether a marked foe must show the relay’s spawn grant is written only when the caller names it, and the key to read one by is worked out from the relay’s own on every run', () => {
  const step = /^sudo -u dfo -H env ((?:[A-Z_][A-Z0-9_]*="\$[A-Z_][A-Z0-9_]*" )+)bash -euo pipefail <<'AS_DFO'\n([\s\S]*?)\nAS_DFO$/m.exec(script);
  assert.ok(step?.[1].includes('GS_GRANTS="$GS_GRANTS" '), 'the step hears GS_GRANTS');
  const body = step[2].replace(/^\s*#.*$/gm, '');
  assert.ok(script.split('\n').includes('GS_GRANTS=${GS_GRANTS:-}'), 'unset unless the caller says');
  assert.ok(script.split('\n').includes("case \"$GS_GRANTS\" in '' | off | log | on) ;; *) echo \"GS_GRANTS is off, log or on, not $GS_GRANTS\"; exit 1 ;; esac"));
  assert.match(body, /if \[ -n "\$GS_GRANTS" \]; then\n\s*sed -i '\/\^GS_GRANTS=\/d' "\$REALM_DIR\/secrets\/gs\.env"\n\s*printf 'GS_GRANTS=%s\\n' "\$GS_GRANTS" >> "\$REALM_DIR\/secrets\/gs\.env"\nfi/);
  // the key: the last run's line goes, and the new one is the public half of the relay's receipt key, piped and never printed
  const lines = step[2].split('\n');
  const write = lines.findIndex((l) => l.startsWith("printf 'GS_SPAWN_KEY=%s\\n' "));
  assert.ok(write > 0, 'the config step writes the key');
  assert.equal(lines[write], `printf 'GS_SPAWN_KEY=%s\\n' "$(grep '^GATE_SIGNING_KEY=' "$REALM_DIR/secrets/relay.env" | cut -d= -f2- | node tools/gatePublicKey.mjs)" >> "$REALM_DIR/secrets/gs.env"`);
  assert.equal(lines[write - 1], `sed -i '/^GS_SPAWN_KEY=/d' "$REALM_DIR/secrets/gs.env"`, 'in place of the last run’s');
  assert.ok(write > lines.findIndex((l) => l.includes('> "$REALM_DIR/secrets/gs.env"')), 'after the file is made');
  assert.equal(script.split('\n').filter((l) => l.includes('GS_SPAWN_KEY') && !l.trim().startsWith('#')).length, 2, 'the key is named nowhere else');

  // the tool gives the public half the mint printed beside the private one, and nothing for text that is no key
  const root = fileURLToPath(new URL('../../', import.meta.url));
  const minted = spawnSync(process.execPath, ['tools/mintGateKeys.mjs', '--pipe'], { cwd: root, encoding: 'utf8' });
  assert.equal(minted.status, 0, minted.stderr);
  const [priv, pub] = minted.stdout.trim().split('\n');
  assert.equal(gatePublicKeyOf(priv), pub);
  assert.equal(gatePublicKeyOf(`${priv}\n`), pub, 'a line’s end is no part of the key');
  for (const bad of [undefined, null, '', 'not a key', priv.slice(0, -8), pub, 7]) assert.equal(gatePublicKeyOf(bad), '', String(bad));
  const piped = (input) => spawnSync(process.execPath, ['tools/gatePublicKey.mjs'], { cwd: root, encoding: 'utf8', input });
  assert.deepEqual([piped(`${priv}\n`).stdout, piped(`${priv}\n`).status], [pub, 0]);
  assert.deepEqual([piped('').stdout, piped('').status, piped('junk==\n').stdout, piped('junk==\n').status], ['', 0, '', 0], 'no key: nothing printed, and the run goes on');
  // and the game server takes that half as its key, and an empty one as none
  assert.deepEqual(spawnGrantsFromEnv('log', pub), { mode: 'log', key: pub });
  assert.deepEqual(spawnGrantsFromEnv('on', ''), { mode: 'off', key: null });
});

test('realm stack: the placement law is the game server’s alone to read, unset unless said and written as dfo only when the caller names log or on', () => {
  assert.ok(script.split('\n').includes('GS_PLACES=${GS_PLACES:-}'), 'unset unless the caller says');
  assert.ok(script.split('\n').includes("case \"$GS_PLACES\" in '' | log | on) ;; *) echo \"GS_PLACES is log or on, not $GS_PLACES\"; exit 1 ;; esac"));
  const write = script.split('\n').filter((l) => l.includes('GS_PLACES') && l.includes('gs.env'));
  assert.deepEqual(write, [`  sudo -u dfo -H env F="$REALM_DIR/secrets/gs.env" GS_PLACES="$GS_PLACES" bash -euo pipefail -c 'sed -i "/^GS_PLACES=/d" "$F"; printf "GS_PLACES=%s\\n" "$GS_PLACES" >> "$F"'`]);
  assert.ok(script.includes(`if [ -n "$GS_PLACES" ]; then\n${write[0]}\nfi`), 'only when named');
  // the game server reads the law by that name alone: its folder of place files is GS_PLACE_FILES
  const gs = readFileSync(new URL('../../game-server/src/gameServer.js', import.meta.url), 'utf8');
  assert.ok(gs.includes('places: process.env.GS_PLACE_FILES || null'));
  assert.equal(/process\.env\.GS_PLACES\b/.test(gs), false, 'the law is never read as a folder');
});

test('realm stack: the cell pace law is the game server’s alone to read, unset unless said and written as dfo only when the caller names journey, log or own', () => {
  assert.ok(script.split('\n').includes('GS_CELL_PACE=${GS_CELL_PACE:-}'), 'unset unless the caller says');
  assert.ok(script.split('\n').includes("case \"$GS_CELL_PACE\" in '' | journey | log | own) ;; *) echo \"GS_CELL_PACE is journey, log or own, not $GS_CELL_PACE\"; exit 1 ;; esac"));
  const write = script.split('\n').filter((l) => l.includes('GS_CELL_PACE') && l.includes('gs.env'));
  assert.deepEqual(write, [`  sudo -u dfo -H env F="$REALM_DIR/secrets/gs.env" GS_CELL_PACE="$GS_CELL_PACE" bash -euo pipefail -c 'sed -i "/^GS_CELL_PACE=/d" "$F"; printf "GS_CELL_PACE=%s\\n" "$GS_CELL_PACE" >> "$F"'`]);
  assert.ok(script.includes(`if [ -n "$GS_CELL_PACE" ]; then\n${write[0]}\nfi`), 'only when named');
  // the script names the game server's own laws, and the default stays journey
  assert.deepEqual([...CELL_PACE_LAWS], ['journey', 'log', 'own']);
  assert.deepEqual([cellPaceFromEnv(undefined), cellPaceFromEnv(''), cellPaceFromEnv('own')], ['journey', 'journey', 'own']);
  assert.throws(() => cellPaceFromEnv('fast'), /GS_CELL_PACE must be one of journey, log, own/);
});

const lawRun = (text, from, sets, dir) => {
  const END = 'done <<< "$LAWS"';
  const block = from.map((at) => text.slice(text.indexOf(at), text.indexOf(END, text.indexOf(at)) + END.length)).join('\n');
  const head = `set -euo pipefail\nsudo() { shift 3; "$@"; }\nREALM_DIR="$1"\n${sets.map(([k, v]) => `${k}='${v}'`).join('\n')}\n`;
  return spawnSync('bash', ['-c', `${head}${block}\n`, 'bash', dir], { encoding: 'utf8' });
};

test("realm stack: a stricter law the caller names is checked against its own words, written as dfo into the file of the side that reads it, and kept when a later run names none; the account service's laws go into its file only while it runs on the box (mutants: the service's laws dropped; written across the line)", () => {
  const dir = mkdtempSync(join(tmpdir(), 'laws-')).replace(/\\/g, '/');
  const held = (f) => readFileSync(join(dir, 'secrets', f), 'utf8');
  try {
    spawnSync('bash', ['-c', 'mkdir -p "$1/secrets"; printf "KEPT=1\\nARENA_PVP=closed\\n" > "$1/secrets/relay.env"; printf "KEPT=2\\n" > "$1/secrets/gs.env"; printf "KEPT=3\\n" > "$1/secrets/account.env"', 'bash', dir]);
    const run = (sets) => lawRun(script, ["STOCK_WORD='", '# Each law the caller names'], sets, dir);
    assert.equal(run([]).status, 0, 'no law named: nothing refused');
    assert.equal(held('relay.env'), 'KEPT=1\nARENA_PVP=closed\n', 'and each file keeps what it held');
    const all = [['ARENA_PVP', 'queue'], ['BOSS_BLOWS', 'server'], ['STOCK_LAW', 'takes,sea,prizes'], ['HANDOVER', 'on'], ['GS_EVENT_ASKS', 'server'], ['GS_VIT_BANK', 'off'], ['LOST_SPOILS', 'home']];
    assert.equal(run(all).status, 0);
    assert.equal(held('relay.env'), 'KEPT=1\nARENA_PVP=queue\nBOSS_BLOWS=server\nSTOCK_LAW=takes,sea,prizes\nHANDOVER=on\n', "the relay's four, the old line gone");
    assert.equal(held('gs.env'), 'KEPT=2\nGS_EVENT_ASKS=server\nGS_VIT_BANK=off\n', "the game server's two");
    assert.equal(held('account.env'), 'KEPT=3\nHANDOVER=on\nLOST_SPOILS=home\n', "the account service's two, as the relay's homes hold the hand-over");
    assert.equal(run([['STOCK_LAW', 'all']]).status, 0);
    assert.equal(held('relay.env'), 'KEPT=1\nARENA_PVP=queue\nBOSS_BLOWS=server\nHANDOVER=on\nSTOCK_LAW=all\n', 'a run that names one leaves the others');
    for (const [k, v] of [['ARENA_PVP', 'on'], ['BOSS_BLOWS', 'all'], ['STOCK_LAW', 'takes,gold'], ['STOCK_LAW', 'takes,'], ['HANDOVER', 'refuse'], ['UNPROVED', 'log'], ['GS_EVENT_ASKS', 'on'], ['GS_VIT_BANK', 'log'], ['LOST_SPOILS', 'on']]) {
      const r = run([[k, v]]);
      assert.equal(r.status, 1, `${k}=${v} stops the run`);
      assert.match(r.stdout, new RegExp(`^${k} is .*, not ${v}$`, 'm'));
    }
    assert.equal(held('relay.env'), 'KEPT=1\nARENA_PVP=queue\nBOSS_BLOWS=server\nHANDOVER=on\nSTOCK_LAW=all\n', 'a refused word writes nothing');
    assert.equal(held('account.env'), 'KEPT=3\nHANDOVER=on\nLOST_SPOILS=home\n');
    // with the account service across the line its file is the VPS's, and the VPS's stack names its laws there
    assert.equal(run([['VAULT_AT', '10.66.0.2:8787'], ['HANDOVER', 'log'], ['LOST_SPOILS', 'page']]).status, 0);
    assert.equal(held('relay.env'), 'KEPT=1\nARENA_PVP=queue\nBOSS_BLOWS=server\nSTOCK_LAW=all\nHANDOVER=log\n', "the relay's still");
    assert.equal(held('account.env'), 'KEPT=3\nHANDOVER=on\nLOST_SPOILS=home\n', "the service's file untouched");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  // the words are the code's own: each side reads what the script lets through
  assert.deepEqual([...ARENA_PVP_MODES], ['queue', 'closed']);
  assert.deepEqual([...STOCK_LAW_WORDS], ['takes', 'sales', 'buys', 'wagers', 'sea', 'prizes']);
  assert.deepEqual([...EVENT_ASK_LAWS], ['page', 'log', 'server']);
  assert.deepEqual([...BANK_MODES], ['on', 'off']);
  assert.deepEqual(['off', 'log', 'on', 'refuse'].map((m) => handOverModeOf({ HANDOVER: m })), ['off', 'log', 'on', 'off']);
  assert.deepEqual(['keep', 'refuse', 'log'].map((m) => unprovedKeptOf({ UNPROVED: m })), [true, false, false]);
  assert.match(script, /^UNPROVED relay\.env refuse\|keep$/m, 'the setting for what nothing proves, in the file the relay reads');
  // the check comes before the first key is written, and the write before the relay's judge is asked
  assert.ok(script.indexOf("STOCK_WORD='") < script.indexOf('echo "== keys and configs"'));
  assert.ok(script.indexOf('sudo -u dfo -H env N="$name"') < script.indexOf('echo "== the relay\'s judge"'));
});

test("realm stack: the account service holds the judge's key, written again from the relay's on every run, and is told the judge's address", () => {
  const from = "# The relay's homes ask the game server's judge of the realm acts";
  const block = script.slice(script.indexOf(from), script.indexOf('# The judge prices a voyage'));
  assert.ok(block.includes('secrets/account.env'), "the block writes the service's file");
  const dir = mkdtempSync(join(tmpdir(), 'judgekey-')).replace(/\\/g, '/');
  const held = (f) => readFileSync(join(dir, 'secrets', f), 'utf8');
  const run = () => spawnSync('bash', ['-c', `set -euo pipefail\nREALM_DIR="$1"\n${block}`, 'bash', dir], { encoding: 'utf8' });
  try {
    spawnSync('bash', ['-c', 'mkdir -p "$1/secrets"; printf "GS_JUDGE_KEY=new-key\\n" > "$1/secrets/relay.env"; : > "$1/secrets/gs.env"; printf "KEPT=3\\nGS_JUDGE_KEY=old-key\\n" > "$1/secrets/account.env"', 'bash', dir]);
    assert.equal(run().status, 0);
    assert.equal(held('account.env'), 'KEPT=3\nGS_JUDGE_KEY=new-key\n', "the relay's key, the old line gone");
    assert.equal(held('gs.env'), 'GS_JUDGE_KEY=new-key\n');
    // with the account service across the line its file is not on this box, and none is made
    rmSync(join(dir, 'secrets', 'account.env'));
    assert.equal(run().status, 0);
    assert.throws(() => held('account.env'), /ENOENT/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  assert.ok(script.split('\n').includes('Environment=ACCOUNT_JUDGE_URL=http://127.0.0.1:$GS_JUDGE_PORT'), 'the account service is told where');
});

test("the VPS stack: the hand-over law and the lost spoils' sender reach the service's own file when the deploy names them, before the files are given back to dfo", () => {
  const vs = readFileSync(new URL('../../infra/realm/vault-stack.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  const dir = mkdtempSync(join(tmpdir(), 'vlaws-')).replace(/\\/g, '/');
  const held = () => readFileSync(join(dir, 'secrets', 'account.env'), 'utf8');
  try {
    spawnSync('bash', ['-c', 'mkdir -p "$1/secrets"; printf "KEPT=1\\nHANDOVER=log\\n" > "$1/secrets/account.env"', 'bash', dir]);
    const run = (sets) => lawRun(vs, ['LAWS="HANDOVER'], sets, dir);
    assert.equal(run([]).status, 0);
    assert.equal(held(), 'KEPT=1\nHANDOVER=log\n', 'none named: kept');
    assert.equal(run([['HANDOVER', 'on'], ['LOST_SPOILS', 'home']]).status, 0);
    assert.equal(held(), 'KEPT=1\nHANDOVER=on\nLOST_SPOILS=home\n');
    for (const [k, v] of [['HANDOVER', 'all'], ['LOST_SPOILS', 'on']]) assert.equal(run([[k, v]]).status, 1, `${k}=${v} stops the run`);
    assert.equal(held(), 'KEPT=1\nHANDOVER=on\nLOST_SPOILS=home\n');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  assert.deepEqual([lostByHome({ LOST_SPOILS: 'home' }), lostByHome({ LOST_SPOILS: 'page' }), lostByHome({})], [true, false, false]);
  assert.ok(vs.indexOf('LAWS="HANDOVER') < vs.indexOf('chown -R dfo:dfo "$APP" "$REALM_DIR"'), 'written before the files are owned and shut again');
});

test("the stacks: the staff's measure is one word for the three sides, off or on: the box's stack writes it into the relay's and the game server's files, and the service's while the service runs on the box; across the line the VPS's stack writes the service's; a run that names none keeps each (mutant: one box's service never hears it)", () => {
  const vs = readFileSync(new URL('../../infra/realm/vault-stack.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  const dir = mkdtempSync(join(tmpdir(), 'mlaws-')).replace(/\\/g, '/');
  const held = (f) => readFileSync(join(dir, 'secrets', f), 'utf8');
  const files = ['relay.env', 'gs.env', 'account.env'];
  try {
    spawnSync('bash', ['-c', 'mkdir -p "$1/secrets"; for f in relay gs account; do printf "KEPT=1\\n" > "$1/secrets/$f.env"; done', 'bash', dir]);
    const box = (sets) => lawRun(script, ["STOCK_WORD='", '# Each law the caller names'], sets, dir);
    const vps = (sets) => lawRun(vs, ['LAWS="HANDOVER'], sets, dir);
    assert.deepEqual([box([]).status, vps([]).status], [0, 0]);
    assert.deepEqual(files.map(held), ['KEPT=1\n', 'KEPT=1\n', 'KEPT=1\n'], 'never named: no line, so each side is off');
    assert.equal(box([['STAFF_METRICS', 'on']]).status, 0);
    assert.deepEqual(files.map(held), ['KEPT=1\nSTAFF_METRICS=on\n', 'KEPT=1\nSTAFF_METRICS=on\n', 'KEPT=1\nSTAFF_METRICS=on\n'], 'one box: one run turns on the tellers and the keeper');
    assert.equal(box([['VAULT_AT', '10.66.0.2:8787'], ['STAFF_METRICS', 'off']]).status, 0);
    assert.deepEqual(files.map(held), ['KEPT=1\nSTAFF_METRICS=off\n', 'KEPT=1\nSTAFF_METRICS=off\n', 'KEPT=1\nSTAFF_METRICS=on\n'], "across the line the box's stack leaves the service's file");
    assert.equal(vps([['STAFF_METRICS', 'off']]).status, 0);
    assert.equal(held('account.env'), 'KEPT=1\nSTAFF_METRICS=off\n', "and the VPS's stack writes it");
    assert.deepEqual([box([]).status, vps([['HANDOVER', 'log']]).status], [0, 0]);
    assert.deepEqual(files.map(held), ['KEPT=1\nSTAFF_METRICS=off\n', 'KEPT=1\nSTAFF_METRICS=off\n', 'KEPT=1\nSTAFF_METRICS=off\nHANDOVER=log\n'], 'unnamed: kept');
    for (const run of [box, vps]) {
      const r = run([['STAFF_METRICS', 'log']]);
      assert.equal(r.status, 1);
      assert.match(r.stdout, /^STAFF_METRICS is off\|on, not log$/m);
    }
    assert.equal(held('account.env'), 'KEPT=1\nSTAFF_METRICS=off\nHANDOVER=log\n', 'a refused word writes nothing');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  // the words are the law's own, and each side reads the file's word as the law reads it
  assert.deepEqual([...METRICS_MODES], ['off', 'on']);
  assert.deepEqual(['on', 'off', undefined].map((w) => [metricsFromEnv(w), metricsOn({ STAFF_METRICS: w })]), [['on', true], ['off', false], ['off', false]]);
  // the relay's and the service's own METRICS is their request counter's binding: no stack writes the switch under it
  for (const text of [script, vs]) assert.equal(/^METRICS\b/m.test(text), false);
});

test("realm stack: the judge's key is minted into the relay's file where it has none, copied to the game server's on every run and never printed; the relay asks the judge at the port the game server listens on", () => {
  const step = script.slice(script.indexOf("<<'AS_DFO'\n"), script.indexOf('\nAS_DFO\n'));
  const lines = step.split('\n');
  const mint = lines.find((l) => l.includes("printf 'GS_JUDGE_KEY=%s\\n'"));
  assert.ok(mint, 'the config step mints the key');
  assert.ok(mint.startsWith(`grep -q '^GS_JUDGE_KEY=.' "$REALM_DIR/secrets/relay.env" || {`), 'only where the relay has none');
  assert.ok(mint.endsWith(`printf 'GS_JUDGE_KEY=%s\\n' "$(openssl rand -hex 32)" >> "$REALM_DIR/secrets/relay.env"; }`), 'from 32 random bytes, into the file');
  const copy = lines.indexOf(`grep '^GS_JUDGE_KEY=.' "$REALM_DIR/secrets/relay.env" >> "$REALM_DIR/secrets/gs.env"`);
  assert.ok(copy > lines.indexOf(mint), "the game server's copy is the relay's");
  assert.equal(lines[copy - 1], `sed -i '/^GS_JUDGE_KEY=/d' "$REALM_DIR/secrets/gs.env"`, 'and written again on every run');
  const named = script.split('\n').filter((l) => l.includes('GS_JUDGE_KEY') && !l.trim().startsWith('#'));
  assert.equal(named.length, 5, "the key is named nowhere else: the relay's, and the game server's and account service's copies");
  for (const l of named)
    for (const cmd of l.split(/;|\|\||\{|\}/).map((c) => c.trim()).filter(Boolean))
      if (!/^(grep -q|sed -i) /.test(cmd)) assert.match(cmd, />> "\$REALM_DIR\/secrets\/(relay|gs|account)\.env"$/, `never printed: ${cmd}`);

  assert.ok(script.split('\n').includes('GS_JUDGE_PORT=${GS_JUDGE_PORT:-$(kept GS_JUDGE_PORT "$UNITS/$REALM_UNIT-gs.service" 8791)}'), 'the port the box runs with, 8791 on a new one');
  assert.ok(script.includes(`printf 'RELAY_PROCS=%s\\nRELAY_ACCOUNTS=127.0.0.1:8787\\nRELAY_JUDGE=127.0.0.1:%s\\n' "$RELAY_PROCS" "$GS_JUDGE_PORT" > "$REALM_DIR/relay.conf"`));
  assert.match(script, /EnvironmentFile=\$REALM_DIR\/relay\.conf\n[^\n]*\nExecStartPre=\/usr\/local\/bin\/node infra\/relay\/relayConfig\.mjs /, 'the relay writes its config hearing RELAY_JUDGE');
  const gs = script.slice(script.indexOf('cat > /etc/systemd/system/$REALM_UNIT-gs.service <<EOF'));
  const unit = gs.slice(0, gs.indexOf('\nEOF\n')).split('\n');
  assert.ok(unit.includes('Environment=GS_JUDGE_PORT=$GS_JUDGE_PORT') && unit.includes('EnvironmentFile=$REALM_DIR/secrets/gs.env'), 'the game server judges on that port, with the key from its file');
});

test("the VPS stack: its config step is handed the homes' door, refuse unless the caller says measure, and the config writes it", () => {
  const vs = readFileSync(new URL('../../infra/realm/vault-stack.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  assert.ok(vs.split('\n').includes('HOME_DOOR=${HOME_DOOR:-refuse}'), 'refuse unless said');
  const at = vs.indexOf("sudo -u dfo -H env REALM=\"$REALM\" REALM_DIR=\"$REALM_DIR\" HOME_DOOR=\"$HOME_DOOR\" BETA_DEVELOPERS=\"$BETA_DEVELOPERS\" DISCORD_LOGIN=\"$DISCORD_LOGIN\" OWN_MODE=\"$OWN_MODE\" EVENT_KILLS=\"$EVENT_KILLS\" bash -euo pipefail <<'AS_DFO'");
  assert.ok(at > 0, 'the step is handed HOME_DOOR, the beta\'s own developers, how its players sign in, the own mode and the events\' kills');
  // the own mode the box's relay reads reaches the service too, page unless the deploy names it
  assert.ok(vs.split('\n').includes('OWN_MODE=${OWN_MODE:-page}'), 'page unless said');
  // the sign-in is the realm's own unless a run says otherwise (live's beside the password, the beta's Discord alone),
  // and no file keeps what a run said
  assert.ok(vs.split('\n').includes('DISCORD_LOGIN=${DISCORD_LOGIN:-$([ "$REALM" = live ] && echo on || echo only)}'), "the realm's own unless said");
  assert.equal(/DISCORD_LOGIN.*>|>.*DISCORD_LOGIN|KEPT.*DISCORD_LOGIN/.test(vs.split('\n').filter((l) => !l.startsWith('#')).join('\n')), false, 'never kept for the next run');
  const step = vs.slice(at);
  assert.ok(step.slice(0, step.indexOf('\nAS_DFO\n')).includes('node infra/realm/realmConfigs.mjs'), 'and writes the config with it');
  const toml = '[vars]\nX = "1"\n';
  assert.ok(realmAccountToml(toml).split('\n').includes('HOME_DOOR = "refuse"'));
  assert.ok(realmAccountToml(toml, { door: 'measure' }).split('\n').includes('HOME_DOOR = "measure"'));
  assert.throws(() => realmAccountToml(toml, { door: 'on' }), /HOME_DOOR is refuse or measure, not on/);
  assert.ok(realmAccountToml(toml).split('\n').includes('OWN_MODE = "page"'));
  assert.ok(realmAccountToml(toml, { ownMode: 'skills:server' }).split('\n').includes('OWN_MODE = "skills:server"'));
  assert.throws(() => realmAccountToml(toml, { ownMode: 'skills:server"\nX = "2' }), /OWN_MODE is/);
});

test("the VPS stack: the world events' kills reach the service as the relay keeps them, named once for both and kept", () => {
  const vs = readFileSync(new URL('../../infra/realm/vault-stack.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  const lines = vs.split('\n');
  assert.ok(lines.includes('EVENT_KILLS=${EVENT_KILLS:-}'), 'unset unless the deploy names it');
  assert.ok(lines.includes(`case "$EVENT_KILLS" in '' | page | log | server) ;; *) echo "EVENT_KILLS is page, log or server, not $EVENT_KILLS"; exit 1 ;; esac`));
  // the box's stack keeps its own the same way: written when named, left as it was when not
  assert.match(script, /if \[ -n "\$EVENT_KILLS" \]; then\n\s*sed -i '\/\^EVENT_KILLS=\/d'/);
  const toml = '[vars]\nX = "1"\n';
  assert.ok(realmAccountToml(toml).split('\n').includes('EVENT_KILLS = "page"'));
  for (const m of ['log', 'server']) assert.ok(realmAccountToml(toml, { eventKills: m }).split('\n').includes(`EVENT_KILLS = "${m}"`), m);
  assert.throws(() => realmAccountToml(toml, { eventKills: 'on' }), /EVENT_KILLS is page, log, server, not on/);
  // run as the stack runs it: a kept mode stands when a later deploy names none
  const from = vs.indexOf('EVENT_KILLS=${EVENT_KILLS:-}');
  const last = 'EVENT_KILLS=${EVENT_KILLS:-page}';
  const block = vs.slice(from, vs.indexOf(last) + last.length);
  const dir = mkdtempSync(join(tmpdir(), 'ek-')).replace(/\\/g, '/');
  const run = (named) => spawnSync('bash', ['-c', `REALM_DIR="$1"; EVENT_KILLS="$2"\n${block}\nprintf '%s' "$EVENT_KILLS"`, 'bash', dir, named], { encoding: 'utf8' }).stdout;
  try {
    assert.equal(run(''), 'page', 'never named: page');
    assert.equal(run('server'), 'server');
    assert.equal(run(''), 'server', 'kept for the next run');
    assert.equal(run('log'), 'log');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("realm stack: a seat's counted uses stand on served rooms, so the relay names the beta's game server exactly under GS_FOES=1, and the live relay none", () => {
  const live = readFileSync(new URL('../../server/wrangler.toml', import.meta.url), 'utf8');
  const served = realmRelayToml(live, 'PUB');
  const unserved = realmRelayToml(live, 'PUB', { gsFoes: false });
  assert.deepEqual(servedRoomsWrong(served, live, { gsFoes: true }), []);
  assert.deepEqual(servedRoomsWrong(unserved, live, { gsFoes: false }), []);
  assert.deepEqual(servedRoomsWrong(unserved, live, { gsFoes: true }), ['GS_FOES=1, but the relay sends the dungeons to no game server']);
  assert.deepEqual(servedRoomsWrong(served, live, { gsFoes: false }), [`GS_FOES is not 1, but the relay sends the dungeons to ${BETA_GS}`]);
  const elsewhere = served.replace(BETA_GS, 'wss://elsewhere.invalid');
  assert.deepEqual(servedRoomsWrong(elsewhere, live, { gsFoes: true }), ['GS_FOES=1, but the relay sends the dungeons to wss://elsewhere.invalid']);
  const liveServed = live.replace(/^\[vars\]\r?$/m, '[vars]\nGAME_SERVER_FOES = "wss://x.invalid"');
  assert.deepEqual(servedRoomsWrong(served, liveServed, { gsFoes: true }), ["Cloudflare's relay sends the dungeons to a game server"]);
  assert.match(script, /^GS_FOES=\$\{GS_FOES:-\$\(kept GS_FOES "\$UNITS\/\$REALM_UNIT-gs\.service" 1\)\}$/m, 'the stack serves the rooms unless the caller or the box says otherwise');
  assert.match(script, /^set -e/m, 'and stops where the config step throws');
});

test("realm stack: the judge's Tide reads the Season and the seats as the account service's config holds them, written again into the game server's file on every run (mutants: the game server unheard; the old lines kept; the seats unread; a commented line read; the lines run together)", () => {
  assert.deepEqual(tideEnv('[vars]\nSEATS_OPEN = "on"\nX = "1"\nSEASON_ZERO_WEEK = "2"\n'), ['SEASON_ZERO_WEEK=2', 'SEATS_OPEN=on']);
  assert.deepEqual(tideEnv('[vars]\n# SEATS_OPEN = "on"\nSEASON_ZERO_WEEK = ""\n'), ['SEASON_ZERO_WEEK='], 'a name the config does not set is left out, and an empty one stays empty');
  const account = readFileSync(new URL('../../server-account/wrangler.toml', import.meta.url), 'utf8');
  assert.equal(tideEnv(account).length, TIDE_VARS.length, 'the live config sets both');
  assert.deepEqual(tideEnv(realmAccountToml(account)), tideEnv(account), "the beta's account service hears the same");
  const judge = readFileSync(new URL('../../game-server/src/judgePlaces.js', import.meta.url), 'utf8');
  for (const v of TIDE_VARS) assert.ok(judge.includes(`env?.${v}`), `the judge reads ${v}`);

  // the tool's own run prints those lines and nothing else, from the repository's root
  const ran = spawnSync(process.execPath, ['infra/realm/realmConfigs.mjs', '--tide'], { cwd: fileURLToPath(new URL('../../', import.meta.url)), encoding: 'utf8' });
  assert.equal(ran.status, 0, ran.stderr);
  assert.equal(ran.stdout, tideEnv(account).map((l) => `${l}\n`).join(''));

  const lines = script.slice(script.indexOf("<<'AS_DFO'\n"), script.indexOf('\nAS_DFO\n')).split('\n');
  const write = lines.indexOf('node infra/realm/realmConfigs.mjs --tide >> "$REALM_DIR/secrets/gs.env"');
  assert.ok(write > 0, "the config step writes them into the game server's file");
  assert.equal(lines[write - 1], `sed -i '/^SEASON_ZERO_WEEK=/d; /^SEATS_OPEN=/d' "$REALM_DIR/secrets/gs.env"`, 'in place of the last run\'s');
  assert.ok(write > lines.findIndex((l) => l.includes("> \"$REALM_DIR/secrets/gs.env\"")), 'after the file is made');
  const unit = script.slice(script.indexOf('cat > /etc/systemd/system/$REALM_UNIT-gs.service <<EOF'));
  assert.ok(unit.slice(0, unit.indexOf('\nEOF\n')).split('\n').includes('EnvironmentFile=$REALM_DIR/secrets/gs.env'), 'which the game server starts with');
});

test("the beta's own developers: no live name is staff on the beta, and the beta names its own in one list, by the stack's word", () => {
  const live = '[vars]\nDEVELOPER_HANDLES = "Alpha,Bravo"\nOWNER_HANDLES = "Alpha"\nMODERATOR_HANDLES = "Charlie"\n';
  // said nothing: every staff list is blank, as it was
  const blank = realmAccountToml(live);
  for (const line of ['DEVELOPER_HANDLES = ""', 'OWNER_HANDLES = ""', 'MODERATOR_HANDLES = ""']) assert.ok(blank.split('\n').includes(line), line);
  // named: the developers' list alone holds the beta's names, and no live name comes back with them
  const named = realmAccountToml(live, { developers: ['delta', 'echo_2'] });
  assert.ok(named.split('\n').includes('DEVELOPER_HANDLES = "delta,echo_2"'));
  assert.ok(named.split('\n').includes('OWNER_HANDLES = ""') && named.split('\n').includes('MODERATOR_HANDLES = ""'));
  assert.equal(/Alpha|Bravo|Charlie/.test(named), false, 'no live name is left');
  assert.throws(() => realmAccountToml('[vars]\nX = "1"\n', { developers: ['delta'] }), /no DEVELOPER_HANDLES line/);
  // the stack's word: lower-case handles, comma-separated, a few at most, or none
  assert.deepEqual(betaDevelopersOf('delta'), ['delta']);
  assert.deepEqual(betaDevelopersOf('delta,echo_2,fox-trot,g.h'), ['delta', 'echo_2', 'fox-trot', 'g.h']);
  for (const none of [undefined, '', '  ', 'none']) assert.deepEqual(betaDevelopersOf(none), [], String(none));
  for (const bad of ['Delta', 'de', 'delta,delta', 'delta, echo', '1delta', 'delta;rm', 'a"b', `${'a,'.repeat(BETA_DEVELOPERS_MAX)}abc`.replace(/a,/g, (m, i) => `ab${i},`), 'x'.repeat(30)])
    assert.throws(() => betaDevelopersOf(bad), /BETA_DEVELOPERS is up to/, bad);
  // the VPS stack keeps a named list for its later runs, and hands it to the config step
  const vs = readFileSync(new URL('../../infra/realm/vault-stack.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  assert.ok(vs.split('\n').includes('BETA_DEVELOPERS=${BETA_DEVELOPERS:-}'));
  for (const line of ['if [ -n "$BETA_DEVELOPERS" ]; then', 'elif [ -f "$DEVELOPERS_KEPT" ]; then', '  BETA_DEVELOPERS=$(head -n 1 "$DEVELOPERS_KEPT")'])
    assert.ok(vs.includes(line), line);
  assert.ok(vs.includes('"$BETA_DEVELOPERS" > "$DEVELOPERS_KEPT"'), 'a named list is written down');
});

test("the beta keeps live's title lists, so live's players wear them there, and every other name list is blank", () => {
  const live = readFileSync(new URL('../../server-account/wrangler.toml', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  const beta = realmAccountToml(live).split('\n');
  const lists = [...live.matchAll(/^([A-Z_0-9]*(?:HANDLES|OWNER_KEYS)) = ".*"$/gm)].map(([line, name]) => ({ line, name }));
  for (const name of BETA_TITLE_LISTS) assert.ok(lists.some((list) => list.name === name), `${name} is a list live's config names`);
  for (const { line, name } of lists) {
    const kept = BETA_TITLE_LISTS.includes(name);
    assert.ok(beta.includes(kept ? line : `${name} = ""`), kept ? `${name} keeps live's names` : `${name} is blank`);
  }
  // a kept list's glyph opens no staff command
  const glyphOfList = Object.fromEntries(Object.entries(TIER_LISTS).map(([title, list]) => [list, TIER_GLYPH[title]]));
  for (const name of BETA_TITLE_LISTS) assert.equal(STAFF_GLYPHS.includes(glyphOfList[name]), false, `${name} carries no staff glyph`);
  for (const name of ['DUNGEON_MASTER_HANDLES', 'SHADOW_FANG_HANDLES', 'DEVELOPER_HANDLES', 'MODERATOR_HANDLES', 'OWNER_KEYS']) assert.ok(beta.includes(`${name} = ""`), name);
  // a list live's config gains later is blank on the beta until it is named a title list
  assert.ok(realmAccountToml('[vars]\nNEWCOMER_HANDLES = "Alpha"\n').split('\n').includes('NEWCOMER_HANDLES = ""'));
});

test("realm stack: the front believes a bot's own address from each load box the caller names, commas between them", () => {
  const line = script.split('\n').find((l) => l.includes('OWN_ADDRESS=$(printf'));
  assert.ok(line?.includes('"${LOAD_FROM//,/ }"'), 'the list goes to remote_ip with spaces between');
  const front = (from) => spawnSync('bash', ['-c', `LOAD_FROM="$1"; ${line.trim()}; printf '%s' "$OWN_ADDRESS"`, 'bash', from], { encoding: 'utf8' });
  const two = front('192.0.2.1,192.0.2.2');
  // a machine with no bash keeps the source line's word above
  if (two.error) return;
  assert.match(two.stdout, /remote_ip 192\.0\.2\.1 192\.0\.2\.2\n/);
  assert.match(two.stdout, /header X-DFO-Load-Key \{\$DFO_LOAD_KEY\}/, 'and the key is still asked of each');
  assert.match(front('192.0.2.1').stdout, /remote_ip 192\.0\.2\.1\n/, 'one box as it always was');
});

test('realm stack: whether a restart of the game server forgets nothing is written into its file only when the caller names it, and the game server keeps it under the feeds\' folder', () => {
  assert.ok(script.split('\n').includes('GS_MEMORY=${GS_MEMORY:-}'), 'unset unless the caller says');
  assert.ok(script.split('\n').includes("case \"$GS_MEMORY\" in '' | off | on) ;; *) echo \"GS_MEMORY is off or on, not $GS_MEMORY\"; exit 1 ;; esac"));
  assert.match(script, /\nif \[ -n "\$GS_MEMORY" \]; then\n {2}sudo -u dfo -H env F="\$REALM_DIR\/secrets\/gs\.env" GS_MEMORY="\$GS_MEMORY" bash -euo pipefail -c 'sed -i "\/\^GS_MEMORY=\/d" "\$F"; printf "GS_MEMORY=%s\\n" "\$GS_MEMORY" >> "\$F"'\nfi\n/);
  // the game server's unit names the folder its memory goes under, and reads its file for the word
  assert.ok(script.split('\n').includes('Environment=GS_FEED_DIR=$REALM_DIR/state/gs-feed'));
  assert.ok(script.split('\n').includes('EnvironmentFile=$REALM_DIR/secrets/gs.env'));
});

test("realm stack: the build a game server seats pages of is the commit of the page the realm serves after the deploy, said again on every run while the gate is on, and kept as the file holds it when the caller names nothing", () => {
  assert.ok(script.split('\n').includes('PAGE_GATE=${PAGE_GATE:-}'), 'unset unless the caller says');
  assert.ok(script.split('\n').includes("case \"$PAGE_GATE\" in '' | off | on) ;; *) echo \"PAGE_GATE is off or on, not $PAGE_GATE\"; exit 1 ;; esac"));
  const line = script.split('\n').filter((l) => l.includes('GS_BUILD') && l.includes('gs.env'));
  assert.equal(line.length, 1);
  assert.ok(line[0].startsWith(`sudo -u dfo -H env F="$REALM_DIR/secrets/gs.env" PAGE_GATE="$PAGE_GATE" PAGE_COMMIT="$PAGE_COMMIT" bash -euo pipefail -c '`), 'run as dfo on every run, handed the caller’s word and the page’s commit');
  // the page's script keeps the served page by the same answer, so the game server seats the page that is served
  const pageCommitLine = 'PAGE_COMMIT=$(realm_page_after) || PAGE_COMMIT=$(sudo -u dfo git -C "$APP" rev-parse HEAD)';
  assert.ok(script.split('\n').includes(pageCommitLine), "realm.sh's answer, or the checkout's commit when there is none");
  assert.ok(script.indexOf(pageCommitLine) < script.indexOf(line[0]));
  const pageCommit = 'a'.repeat(40);
  const dir = mkdtempSync(join(tmpdir(), 'gsbuild-'));
  try {
    const file = join(dir, 'gs.env').replace(/\\/g, '/');
    const body = line[0].slice(line[0].indexOf(" -c '") + 5, -1);
    const run = (named, held) => {
      writeFileSync(file, held);
      const r = spawnSync('bash', ['-euo', 'pipefail', '-c', body], { encoding: 'utf8', env: { ...process.env, F: file, PAGE_GATE: named, PAGE_COMMIT: pageCommit } });
      assert.equal(r.status, 0, r.stderr);
      return readFileSync(file, 'utf8').replace(/\r\n/g, '\n');
    };
    assert.equal(run('on', 'GS_PORT=8790\n'), `GS_PORT=8790\nGS_BUILD=${pageCommit}\n`, "named on: the page's commit");
    assert.equal(run('', 'GS_BUILD=3737574395aa\nGS_PORT=8790\n'), `GS_PORT=8790\nGS_BUILD=${pageCommit}\n`, 'unnamed while on: the page this run serves, not the last one’s');
    assert.equal(run('', 'GS_PORT=8790\n'), 'GS_PORT=8790\n', 'unnamed while off: still off');
    assert.equal(run('off', 'GS_BUILD=3737574395aa\nGS_PORT=8790\n'), 'GS_PORT=8790\n', 'named off: a page of any build');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("realm stack: the homes' switch keeps what the relay's file holds, which the staff page may have saved, unless the caller names it; a new file is on", () => {
  const lines = script.split('\n');
  assert.ok(lines.includes('CHAR_HOME=${CHAR_HOME:-}'));
  assert.ok(lines.includes("case \"$CHAR_HOME\" in '' | on | off) ;; *) echo \"CHAR_HOME is on or off, not $CHAR_HOME\"; exit 1 ;; esac"));
  const block = /# the homes' switch moves only when the caller names it[^\n]*\n(if [^\n]*\n[\s\S]*?\nfi)\n/.exec(script)?.[1];
  assert.ok(block, "the switch's block");
  const dir = mkdtempSync(join(tmpdir(), 'charhome-')).replace(/\\/g, '/');
  try {
    const file = join(dir, 'secrets', 'relay.env');
    const run = (named, held) => {
      spawnSync('mkdir', ['-p', `${dir}/secrets`]);
      writeFileSync(file, held);
      const r = spawnSync('bash', ['-euo', 'pipefail', '-c', block], { encoding: 'utf8', env: { ...process.env, REALM_DIR: dir, CHAR_HOME: named } });
      assert.equal(r.status, 0, r.stderr);
      return readFileSync(file, 'utf8').replace(/\r\n/g, '\n');
    };
    assert.equal(run('', 'CHAR_HOME=off\nX=1\n'), 'CHAR_HOME=off\nX=1\n', 'unnamed: what the page saved stays');
    assert.equal(run('', 'X=1\n'), 'X=1\nCHAR_HOME=on\n', 'a file with none: on');
    assert.equal(run('off', 'CHAR_HOME=on\nX=1\n'), 'X=1\nCHAR_HOME=off\n', "named: the deploy's word");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("realm stack: a named GS_VITALS, OWN_MODE or EVENT_KILLS is written into the file a staff page's save stands in, so the deploy's word is the one that runs", () => {
  const lines = script.split('\n');
  assert.ok(lines.includes('GS_VITALS_SAID=${GS_VITALS:-}'));
  assert.ok(lines.includes("case \"$GS_VITALS_SAID\" in '' | measure | enforce | all) ;; *) echo \"GS_VITALS is measure, enforce or all, not $GS_VITALS_SAID\"; exit 1 ;; esac"));
  assert.ok(lines.indexOf('OWN_MODE_SAID=${OWN_MODE:-}') < lines.indexOf('OWN_MODE=${OWN_MODE:-page}'), "said before the default fills it");
  assert.match(script, /if \[ -n "\$GS_VITALS_SAID" \]; then\n\s*sudo -u dfo -H env F="\$REALM_DIR\/secrets\/gs\.env" V="\$GS_VITALS_SAID" bash -euo pipefail -c 'sed -i "\/\^GS_VITALS=\/d" "\$F"; printf "GS_VITALS=%s\\n" "\$V" >> "\$F"'\nfi/);
  assert.match(script, /if \[ -z "\$VAULT_AT" \]; then\n\s*for said in "OWN_MODE=\$OWN_MODE_SAID" "EVENT_KILLS=\$EVENT_KILLS"; do\n\s*\[ -n "\$\{said#\*=\}" \] \|\| continue\n\s*sudo -u dfo -H env N="\$\{said%%=\*\}" V="\$\{said#\*=\}" F="\$REALM_DIR\/secrets\/account\.env"/);
});

test("realm stack: the staff page's settings door runs as dfo beside the account service, which reaches it by a key in its own file, and dfo may restart the three units it names and nothing else", () => {
  const rule = /printf '(dfo ALL=\(root\) NOPASSWD: [^\n]*)\\n' "\$REALM_UNIT" "\$REALM_UNIT" "\$REALM_UNIT" > "\$door_rule"\nvisudo -cqf "\$door_rule"\ninstall -m 440 -o root -g root "\$door_rule" \/etc\/sudoers\.d\/\$REALM_UNIT-settings\n/.exec(script)?.[1];
  assert.ok(rule, 'the rule is checked by visudo before it is laid');
  assert.deepEqual(rule.slice(rule.indexOf(':') + 2).split(', '), Object.values(RESTART_UNITS).map((unit) => `/usr/bin/systemctl restart %s-${unit}`), "the door's units, each restarted, nothing else");
  const unit = /cat > \/etc\/systemd\/system\/\$REALM_UNIT-settings\.service <<EOF\n([\s\S]*?)\nEOF\n/.exec(script)?.[1] ?? '';
  for (const line of ['User=dfo', 'Environment=SETTINGS_DOOR_PORT=$SETTINGS_DOOR_PORT', 'Environment=SETTINGS_DOOR_DIR=$REALM_DIR/secrets', 'ExecStart=/usr/local/bin/node infra/realm/settingsDoor.mjs']) assert.ok(unit.split('\n').includes(line), line);
  assert.ok(script.split('\n').includes('Environment=ACCOUNT_SETTINGS_DOOR_URL=http://127.0.0.1:$SETTINGS_DOOR_PORT'), 'the account service is told where');
  assert.ok(script.split('\n').includes('LOCAL_ACCOUNTS=$([ -n "$VAULT_AT" ] || echo $REALM_UNIT-accounts $REALM_UNIT-settings)'), 'started beside it, and only where it runs');
  const stop = script.indexOf('systemctl stop $REALM_UNIT-settings >/dev/null 2>&1 || true');
  assert.ok(stop > 0 && stop < script.indexOf("bash -euo pipefail <<'AS_DFO'"), 'stopped before the run edits the files it writes');
  assert.match(script, /systemctl disable --now \$REALM_UNIT-accounts \$REALM_UNIT-settings [^\n]*\n\s*rm -f [^\n]*\$REALM_UNIT-settings\.service \/etc\/sudoers\.d\/\$REALM_UNIT-settings\n/, 'across the line, the door and its rule go');
  assert.match(script, /if \[ -f "\$REALM_DIR\/secrets\/account\.env" \] && ! grep -q '\^SETTINGS_DOOR_KEY=\.' "\$REALM_DIR\/secrets\/account\.env"; then\n\s*printf 'SETTINGS_DOOR_KEY=%s\\n' "\$\(openssl rand -hex 32\)" >> "\$REALM_DIR\/secrets\/account\.env"\nfi/, 'the key minted once, into the service\'s file');
});

test("realm stack: a deploy keeps /srv/dfo at 750, as box-base.sh sets it (mutant: another mode each deploy)", () => {
  const base = readFileSync(new URL('../../infra/realm/box-base.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  assert.equal(/^chmod (\d+) \/srv\/dfo$/m.exec(base)?.[1], '750', 'box-base.sh: the mode a new box gets');
  assert.equal(/^install -d -m (\d+) \/srv\/dfo$/m.exec(script)?.[1], '750', 'realm-stack.sh: the mode a deploy keeps');
});
