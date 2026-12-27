// A building of a town the port made past the Bay, as a game server's room source builds it: in a thread that has
// not stood the continent yet, its level is still typed as its page stands the town (game-server/src/madeBuildings.js),
// so a temple's heal and a tavern's drink there are its own (placeUses.js). Its own file, so no other test has
// installed the continent in this process first.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { createLevelSource, loadGameFiles } from '../../game-server/src/levels.js';
import { madeTownRoom, madeTown, madeBuildingType } from '../../game-server/src/madeBuildings.js';
import { tamrielInstalled } from '../../game-server/src/serverTamriel.js';
import { buildingTypeOf } from '../../game-server/src/placeUses.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { makeBuildingKey } from '../../src/systems/talk/talkTopics.js';
import { countryPlaceId } from '../../src/world/tamrielCountry.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** An Arena town past the Bay. */
const TOWN = 175612192;

test('made buildings: a room source types a made town’s building past the Bay, standing the continent first', { skip, timeout: 300_000 }, async () => {
  assert.deepEqual([madeTownRoom(`interior:m${TOWN}.${makeBuildingKey(0, 0, 0)}`), madeTownRoom(`interior:m${countryPlaceId(7)}.11`), madeTownRoom('interior:m56939654.65792'), madeTownRoom('dungeon:m175612192')], [true, true, false, false]);
  assert.equal(tamrielInstalled(), false, 'nothing stood the continent in this process');
  const source = createLevelSource(ARENA2, new URL('../../', import.meta.url), { reach: 'indoors' });
  assert.equal((await source(`interior:m${TOWN}.${makeBuildingKey(0, 0, 0)}`))?.field, true);
  assert.equal(tamrielInstalled(), true, 'the room source stood it');
  // the town's temple and tavern as the room's build reads them, then each built by the source
  assert.equal(madeTown({}, TOWN), null, 'a reader with no game files reads nothing');
  const files = loadGameFiles(ARENA2);
  const grid = madeTown(files, TOWN)?.exterior?.exteriorData;
  for (const type of [BUILDING_TYPES.Temple, BUILDING_TYPES.Tavern]) {
    const keys = [];
    for (let x = 0; x < grid.width; x++) for (let y = 0; y < grid.height; y++) for (let r = 0; r < 32; r++) keys.push(`interior:m${TOWN}.${makeBuildingKey(x, y, r)}`);
    const key = keys.find((k) => madeBuildingType(files, k) === type);
    assert.ok(key, `the town holds a ${type}`);
    const level = await source(key);
    assert.deepEqual([level?.field, buildingTypeOf(level)], [true, type], key);
  }
});
