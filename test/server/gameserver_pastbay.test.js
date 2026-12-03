// A building past the Bay on the server (game-server/src/interiors.js openBuilding): a town with no MAPS.BSA row has
// no block to lay out, so its building is a room with no walls, as an open cell is. A Bay town's building that will
// not build is no such room. And a building is never the wilderness, whatever its page says (wilds.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles } from '../../game-server/src/levels.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { wildsTermsOf } from '../../game-server/src/wilds.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const ROOT = new URL('../../', import.meta.url);
/** A shop in a Bay town (tools/lib/playStage.mjs SHOP), and the same block with a record it does not hold. */
const BAY_SHOP = 'interior:m56939654.65792';
const BAY_NO_SUCH = 'interior:m56939654.66047';
const PAST_BAY = 'interior:m600001.65792';

test('past the Bay: a town with no MAPS.BSA row has buildings with no walls, held as a cell; a Bay building that will not build has none', { skip }, async () => {
  const files = loadGameFiles(ARENA2);
  const open = await interiorLevel(files, PAST_BAY, ROOT, undefined, { foes: true });
  assert.equal(open?.field, true, 'a room with no walls');
  assert.equal(open.collider.raycast([0, 10, 0], [0, -1, 0], 100), Infinity, 'no wall and no floor: the body is where its page says');
  assert.deepEqual([open.dungeon?.blocks, open.location?.building, open.maps, open.roomKey], [[], true, null, PAST_BAY], 'its foes stand on what its pages ask for');
  const bare = await interiorLevel(files, PAST_BAY, ROOT, undefined, { foes: false });
  assert.deepEqual([bare?.field, bare?.dungeon], [true, undefined], 'with no foes indoors, no foes there either');
  assert.ok((await interiorLevel(files, BAY_SHOP, ROOT, undefined, { foes: true }))?.interior, 'a Bay shop builds with its walls');
  assert.equal(await interiorLevel(files, BAY_NO_SUCH, ROOT, undefined, { foes: true }), null, 'a Bay key that names no building is no room');
});

test('a building is no wilderness: a page that says so is not heard', () => {
  const seat = { shadow: { anchored: true, motor: { pos: [0, 0, 0] } }, level: 5 };
  assert.equal(wildsTermsOf({ field: true, maps: null, location: { building: true } }, seat, { wild: true }, 0), null);
  assert.notEqual(wildsTermsOf({ field: true, maps: null, location: { field: true } }, seat, { wild: true }, 0), null, 'past the Bay a cell takes its page\'s word');
});
