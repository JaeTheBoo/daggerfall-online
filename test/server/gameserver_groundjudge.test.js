// The judge's reading of a map pixel's ground (game-server/src/groundJudge.js): before the game's files are read it
// answers that it cannot read the ground; once they are, it answers the climate and region of the maps composed as
// the page composes them, and the jungle's word of the continent's zones past the Bay.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { judgePlaceFiles, composeMaps } from '../../game-server/src/judgePlaces.js';
import { PIXEL_GROUND_KIND, GROUND_UNREAD, groundRequest } from '../../src/net/realm/groundLaw.js';
import { tamrielBiomeAt } from '../../src/world/tamriel/tamrielBiomes.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { regionOk } from '../../src/net/nodeLaw.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** How far apart the test's sampled pixels past the Bay stand, map pixels. */
const SAMPLE_STEP = 37;

/** The judge's answer to `request`, as the judge's door reads a body. @param {unknown} request */
const judged = (request) => judgeBody(new TextEncoder().encode(JSON.stringify(request)));

test('before the files are read the judge answers that it cannot read the ground, and a malformed request is refused', () => {
  assert.deepEqual(judged(groundRequest(300, 200)), { status: 200, body: { ok: false, why: GROUND_UNREAD }, k: PIXEL_GROUND_KIND, id: '-' });
  assert.equal(judged({ k: PIXEL_GROUND_KIND, px: 'here', py: 200 }).status, 400);
  assert.equal(judged({ k: PIXEL_GROUND_KIND, px: 300, py: 200, save: {} }).body.why, 'shape', 'a request that carries a save is no ground request');
});

test("once the files are read the judge answers the composed maps' climate and region, and the continent's jungle", { skip }, async () => {
  await judgeSetup({ arena2: ARENA2 });
  const composed = composeMaps(judgePlaceFiles(/** @type {string} */ (ARENA2)).maps);
  const expected = (/** @type {number} */ x, /** @type {number} */ y) => ({
    ok: true,
    climate: composed.getClimateIndex(x, y),
    region: regionOk(composed.getRegionIndexAt(x, y)) ? composed.getRegionIndexAt(x, y) : null,
    jungle: tamrielBiomeAt(x, y)?.jungle === true,
  });
  const bayPixels = [[300, 200], [420, 160], [700, 300], [150, 350]];
  for (const [x, y] of bayPixels) {
    assert.ok(inBay(x, y));
    assert.deepEqual(judged(groundRequest(x, y)).body, expected(x, y), `${x},${y}`);
  }
  let jungleFound = false, landFound = 0;
  for (let x = -2400; x < 3200 && !(jungleFound && landFound > 20); x += SAMPLE_STEP) {
    for (let y = -1800; y < 2600; y += SAMPLE_STEP) {
      if (inBay(x, y)) continue;
      const want = expected(x, y);
      if (want.region !== null) landFound++;
      jungleFound ||= want.jungle;
      assert.deepEqual(judged(groundRequest(x, y)).body, want, `${x},${y}`);
    }
  }
  assert.ok(landFound > 20, 'land past the Bay sampled');
  assert.ok(jungleFound, 'a jungle zone sampled');
});
