// The beta stack's config step runs as dfo in a shell of its own, which hears only what its env line hands it. A name
// the step reads but neither sets nor is handed stops the run there under `set -u`, after part of the keys are written.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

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
