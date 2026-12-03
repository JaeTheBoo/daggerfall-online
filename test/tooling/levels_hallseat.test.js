// A hall's session is asked where a hall stands (src/systems/skillActs.js trainRule): through the red team's realm
// (tools/redteam.mjs, every switch on as a PTR, claims on), an honest pupil pays for a session in Archery in
// Charing's temple and keeps its uses, and a cheat's session asked in a smithy a town pack lays out, which the
// judge's files give no type, or in a bank, trains nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';

// no game module is imported before the campaign sets the process's settings (tools/redteam.mjs ptrProcess)
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

test("levels, a hall's seat: a temple's session is kept; one asked in a pack-laid smithy or a bank trains nothing", { skip, timeout: 300_000 }, async (t) => {
  const { campaign } = await import('../../tools/redteam.mjs');
  const { rowLine } = await import('../../tools/lib/redCampaign.mjs');
  const rows = await campaign({ arena2: /** @type {string} */ (ARENA2), part: 'doors', only: /^(temple-lesson|train-in-smithy|train-in-bank)$/ });
  for (const r of rows) t.diagnostic(rowLine(r));
  const verdict = Object.fromEntries(rows.map((r) => [r.id, r.verdict]));
  assert.equal(verdict['temple-lesson'], 'kept', 'the honest session in a temple');
  assert.equal(verdict['train-in-smithy'], 'refused', 'a building of no type the judge reads is no hall');
  assert.equal(verdict['train-in-bank'], 'refused', 'a bank is no hall');
});
