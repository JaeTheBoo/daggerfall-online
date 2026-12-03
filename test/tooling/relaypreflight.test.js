// The beta deploy stops before it stops or restarts any unit when the relay it would start has its homes on and no
// judge to ask: such a relay refuses every act and boots no record.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { envValues, relayStartRefusal } from '../../infra/realm/relayPreflight.mjs';

const ROOT = fileURLToPath(new URL('../..', import.meta.url));
const TOML = 'name = "relay"\ncompatibility_date = "2026-01-01"\n\n[vars]\nOWN_MODE = "page"\n';
const KEY = 'ab'.repeat(32);
const VAULT = 'cd'.repeat(32);
const ADDRESS = '127.0.0.1:8791';
const env = (/** @type {string[]} */ lines) => `${lines.join('\n')}\n`;
const ON = ['CHAR_HOME=on', `VAULT_KEY=${VAULT}`];

test("the relay's preflight: homes on with no judge to ask are refused, and it says what is missing, never a value", () => {
  assert.equal(relayStartRefusal(TOML, env([...ON, `GS_JUDGE_KEY=${KEY}`]), ADDRESS), null, 'a key and an address');
  assert.equal(relayStartRefusal(TOML, env([...ON, `GS_JUDGE_KEY=${KEY}`, 'GS_JUDGE_URL=http://127.0.0.1:8791']), null), null, 'a key and a URL');
  assert.equal(relayStartRefusal(TOML, env(['CHAR_HOME=off', `VAULT_KEY=${VAULT}`]), null), null, 'homes off need no judge');
  assert.equal(relayStartRefusal(TOML, env(['CHAR_HOME=on', 'VAULT_KEY=']), null), null, 'homes with no vault key are off');
  const noKey = relayStartRefusal(TOML, env([...ON, 'GS_JUDGE_KEY=']), ADDRESS);
  assert.match(noKey ?? '', /no judge to ask: set GS_JUDGE_KEY$/, 'an empty key is no key');
  const neither = relayStartRefusal(TOML, env(ON), null);
  assert.match(neither ?? '', /set GS_JUDGE_KEY and a judge address \(RELAY_JUDGE or GS_JUDGE_URL\)$/);
  const unbound = relayStartRefusal(TOML, env([...ON, `GS_JUDGE_KEY=${KEY}`, 'RELAY_JUDGE=']), ADDRESS);
  assert.match(unbound ?? '', /set a judge address/, "the env file's RELAY_JUDGE stands over relay.conf's, as systemd reads them");
  for (const said of [noKey, neither, unbound]) assert.ok(!said?.includes(VAULT) && !said?.includes(KEY), 'names, never values');
});

test("the relay's preflight reads the settings as a relay process does: the toml's vars, the env file's names over them, a pair of quotes taken off", () => {
  const homesInToml = TOML.replace('[vars]\n', '[vars]\nCHAR_HOME = "on"\n');
  assert.match(relayStartRefusal(homesInToml, env([`VAULT_KEY=${VAULT}`]), ADDRESS) ?? '', /set GS_JUDGE_KEY$/, "the toml's switch");
  assert.equal(relayStartRefusal(homesInToml, env(['CHAR_HOME=off', `VAULT_KEY=${VAULT}`]), null), null, "the env file's switch stands over it");
  assert.match(relayStartRefusal(TOML, env(['CHAR_HOME="on"', `VAULT_KEY='${VAULT}'`]), ADDRESS) ?? '', /set GS_JUDGE_KEY$/, 'quoted values');
  assert.deepEqual(envValues('# a note\n\nA=1\nexport B = " two "\n'), { A: '1', B: ' two ' });
  assert.throws(() => envValues(`A=1\n${VAULT}\n`), (err) => err instanceof Error && !err.message.includes(VAULT), 'a bad line is refused, never printed');
});

test("the relay's preflight run: a refusal exits 1 with its reason and no value; a relay that may start exits 0", () => {
  const dir = mkdtempSync(join(tmpdir(), 'relaypreflight-'));
  try {
    const toml = join(dir, 'wrangler.toml');
    const file = join(dir, 'relay.env');
    writeFileSync(toml, TOML);
    const run = (/** @type {string[]} */ lines) => {
      writeFileSync(file, env(lines));
      const args = ['infra/realm/relayPreflight.mjs', '--toml', toml, '--env-file', file, '--judge', ADDRESS];
      return spawnSync(process.execPath, args, { cwd: ROOT, encoding: 'utf8' });
    };
    const refused = run(ON);
    assert.equal(refused.status, 1, refused.stderr);
    assert.match(refused.stderr, /the relay would not start, so no unit is stopped: .*set GS_JUDGE_KEY/);
    assert.ok(!refused.stderr.includes(VAULT) && !refused.stdout.includes(VAULT), 'no value printed');
    const ok = run([...ON, `GS_JUDGE_KEY=${KEY}`]);
    assert.equal(ok.status, 0, ok.stderr);
    assert.ok(!ok.stdout.includes(KEY) && !ok.stdout.includes(VAULT), 'no value printed');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("the beta deploy checks the relay with the relay's own files and judge address, after the keys are written and before any unit stops or starts", () => {
  const script = readFileSync(new URL('../../infra/realm/realm-stack.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  const lines = script.split('\n');
  const at = lines.findIndex((l) => !l.trim().startsWith('#') && l.includes('infra/realm/relayPreflight.mjs'));
  assert.ok(at > 0, 'the deploy runs the check');
  assert.ok(at > lines.indexOf('AS_DFO'), 'once the config step has written the keys and the toml');
  // the staff page's settings door is stopped while the run edits the files it writes, and its trap starts it again
  // however the run ends, so a check that stops the run leaves it as it was too
  const doorStop = lines.indexOf('systemctl stop $REALM_UNIT-settings >/dev/null 2>&1 || true');
  assert.equal(lines[doorStop + 1], "trap 'systemctl start $REALM_UNIT-settings >/dev/null 2>&1 || true' EXIT", 'the door is put back however the run ends');
  const unit = lines.findIndex((l, i) => !l.trim().startsWith('#') && /\bsystemctl\b/.test(l) && i !== doorStop && i !== doorStop + 1);
  assert.ok(unit > at, 'before the first unit is stopped or started');
  const check = lines[at];
  assert.ok(check.startsWith('sudo -u dfo -H bash -c "cd $APP && node '), "as the beta's user, from the repository's root");
  const pre = lines.find((l) => l.startsWith('ExecStartPre=/usr/local/bin/node infra/relay/relayConfig.mjs '));
  assert.ok(pre?.includes(' --toml server/$REALM_CONFIG --env-file $REALM_DIR/secrets/relay.env'), "the relay's units read these files");
  assert.ok(check.includes(' --toml server/$REALM_CONFIG --env-file $REALM_DIR/secrets/relay.env '), 'and the check reads the same');
  assert.ok(script.includes(`RELAY_JUDGE=127.0.0.1:%s\\n' "$RELAY_PROCS" "$GS_JUDGE_PORT" > "$REALM_DIR/relay.conf"`), "relay.conf's judge");
  assert.ok(check.endsWith(' --judge 127.0.0.1:$GS_JUDGE_PORT"'), 'and the check asks of the same address');
});
