// The beta stack's config step runs as dfo in a shell of its own, which hears only what its env line hands it. A name
// the step reads but neither sets nor is handed stops the run there under `set -u`, after part of the keys are written.
// The VPS stack's config step hands the homes' door on the same way, to the config it writes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { betaAccountToml } from '../../infra/beta/betaConfigs.mjs';

const NAME = '[A-Za-z_][A-Za-z0-9_]*';
const script = readFileSync(new URL('../../infra/beta/beta-stack.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');

test('beta stack: the config step run as dfo is handed every name it reads from the caller', () => {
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
  for (const v of ['CHAR_HOME', 'OWN_MODE', 'GS_FOES']) assert.ok(handed.has(v), `the step hears ${v}`);
});

test("the VPS stack: its config step is handed the homes' door, measure unless the caller says refuse, and the config writes it", () => {
  const vs = readFileSync(new URL('../../infra/beta/vault-stack.sh', import.meta.url), 'utf8').replace(/\r\n/g, '\n');
  assert.ok(vs.split('\n').includes('HOME_DOOR=${HOME_DOOR:-measure}'), 'measure unless said');
  const at = vs.indexOf("sudo -u dfo -H env HOME_DOOR=\"$HOME_DOOR\" bash -euo pipefail <<'AS_DFO'");
  assert.ok(at > 0, 'the step is handed HOME_DOOR');
  const step = vs.slice(at);
  assert.ok(step.slice(0, step.indexOf('\nAS_DFO\n')).includes('node infra/beta/betaConfigs.mjs'), 'and writes the config with it');
  const toml = '[vars]\nX = "1"\n';
  assert.ok(betaAccountToml(toml).split('\n').includes('HOME_DOOR = "measure"'));
  assert.ok(betaAccountToml(toml, { door: 'refuse' }).split('\n').includes('HOME_DOOR = "refuse"'));
  assert.throws(() => betaAccountToml(toml, { door: 'on' }), /HOME_DOOR is measure or refuse, not on/);
});
