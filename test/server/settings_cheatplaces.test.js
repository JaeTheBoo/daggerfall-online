// The cheat bots against a game server in this process under GS_PLACES=on, the placement law the beta would switch
// on (game-server/src/placeCause.js). A bot placed for its scenario's setup is told to the server by the test's hand
// as a placement it ordered (tools/gsCheatBots.mjs runLocal), standing in for a page that walked there, so every
// scenario's setup stands; each cheat is refused for its own reason, and the honest bot meets nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';

// the law is read once, as the server's modules load: it is set before any of them is imported
process.env.GS_PLACES = 'on';
const { runLocal } = await import('../../tools/gsCheatBots.mjs');
const { SCENARIOS } = await import('../../tools/lib/gsCheatScenarios.mjs');
const { PLACE_LAW } = await import('../../game-server/src/placeCause.js');

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

test('settings, places: under GS_PLACES=on every cheat bot’s setup stands, each cheat is refused for its own reason, and the honest bot meets nothing', { skip, timeout: 180_000 }, async () => {
  assert.equal(PLACE_LAW, 'on');
  const { rows } = await runLocal({ arena2: ARENA2, seconds: 8, quick: true });
  assert.equal(rows.length, SCENARIOS.length, 'every scenario ran');
  const failed = rows.filter((r) => !r.pass).map((r) => `${r.id}: expected ${r.expect}, saw ${r.seen}`);
  assert.deepEqual(failed, [], 'every scenario got the server’s answer');
  const seen = Object.fromEntries(rows.map((r) => [r.id, r.seen]));
  assert.match(seen.honest, /nothing refused, flagged, cut or past the count$/);
  assert.match(seen['jump-take'], /placed/, 'the take right after the placement is refused as placed, not as far: the body stood by the pile');
  assert.match(seen['forged-claims'], /put/, 'the put refused as a put, the bot settled by the pile');
  for (const id of ['god', 'guard-claims']) assert.ok(!/not run|skipped/.test(seen[id] ?? ''), `${id} ran its setup`);
});
