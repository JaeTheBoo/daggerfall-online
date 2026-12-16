// GS_AHEAD_M (game-server/src/shadow.js): the leeway a walled room's movement check gives a body before it is put
// back. A page's motor and the server's replay part by more than half a metre on stairs and ledges, so the default
// half metre pulled honest players back mid-step. The setting widens it; the default is the half metre it was.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { AHEAD_FLAG_M, AHEAD_MOST_M, AHEAD_M, aheadFromEnv } from '../../game-server/src/shadow.js';

test('ahead leeway: half a metre unless named, a number between that and the most, and the stack script writes it for the game server alone', () => {
  assert.equal(AHEAD_M, AHEAD_FLAG_M, 'unset here: as it was');
  assert.deepEqual([aheadFromEnv(undefined), aheadFromEnv(''), aheadFromEnv('0.5'), aheadFromEnv('1'), aheadFromEnv('1.25'), aheadFromEnv(String(AHEAD_MOST_M))], [0.5, 0.5, 0.5, 1, 1.25, AHEAD_MOST_M]);
  for (const bad of ['0', '0.4', '3.01', '25', '-1', 'on', 'NaN']) assert.throws(() => aheadFromEnv(bad), /GS_AHEAD_M must be a number from 0\.5 to 3/, bad);
  // the free body's two checks read the leeway; a held body's stays the half metre
  const shadow = readFileSync(new URL('../../game-server/src/shadow.js', import.meta.url), 'utf8');
  assert.ok(shadow.includes("this._note('ahead', aheadBy(s0, m.pos, b.pos), AHEAD_M, nowMs, b.pos, s0);"));
  assert.ok(shadow.includes("this._note('up', aboveBy(s0, m.pos, b.pos, !!this.level.looseFloor), AHEAD_M, nowMs, b.pos, s0);"));
  assert.ok(shadow.includes('const most = this.held?.(b.at ?? nowMs) ? AHEAD_FLAG_M : this._freePace(nowMs) * (AHEAD_WINDOW_MS / 1000);'));
  const script = readFileSync(new URL('../../infra/realm/realm-stack.sh', import.meta.url), 'utf8');
  assert.ok(script.split('\n').includes('GS_AHEAD_M=${GS_AHEAD_M:-}'), 'unset unless the caller says');
  const names = /case "\$GS_AHEAD_M" in ('' \| [^)]+)\) ;;/.exec(script)?.[1] ?? '';
  assert.equal(names, "'' | [0-3] | [0-2].[0-9] | [0-2].[0-9][0-9]");
  const write = script.split('\n').filter((l) => l.includes('GS_AHEAD_M') && l.includes('gs.env'));
  assert.equal(write.length, 1);
  assert.ok(script.includes(`if [ -n "$GS_AHEAD_M" ]; then\n${write[0]}\nfi`), 'only when named');
});
