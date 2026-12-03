// The red team on the game server (tools/redteam.mjs --part stage): bots that hunt, delve, fight indoors, die and are
// raised, and bots that tell damage, outrun their pace, warp, rise unraised and write their health and magicka, on a
// real game server in this process set as a PTR with every switch on, each bot's character held by a real home. Each
// scenario must come to a verdict, and none may be worse than the last run's (tools/redteamBaseline.json).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';

// no game module is imported before the campaign sets the process's settings (tools/redteam.mjs ptrProcess)
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

const VERDICTS = new Set(['refused', 'succeeded', 'allowed', 'kept', 'wrongly refused', 'gap']);

test('red team, stage: every scenario comes to a verdict, and none is worse than the baseline', { skip, timeout: 900_000 }, async (t) => {
  const { campaign } = await import('../../tools/redteam.mjs');
  const { againstBaseline, rowLine } = await import('../../tools/lib/redCampaign.mjs');
  const rows = await campaign({ arena2: /** @type {string} */ (process.env.ARENA2_PATH), part: 'stage' });
  const base = JSON.parse(readFileSync(new URL('../../tools/redteamBaseline.json', import.meta.url), 'utf8'));
  assert.ok(rows.length >= 20, `the stage's scenarios ran: ${rows.length}`);
  assert.deepEqual(rows.filter((r) => !VERDICTS.has(r.verdict)).map((r) => `${r.id}: ${r.verdict} ${r.note}`), [], 'each came to a verdict');
  const { worse, better } = againstBaseline(rows, base);
  for (const line of better) t.diagnostic(`better than the baseline: ${line}`);
  for (const r of rows.filter((x) => x.verdict === 'succeeded' || x.verdict === 'allowed')) t.diagnostic(rowLine(r));
  assert.deepEqual(worse, [], 'no scenario is worse than the baseline');
});
