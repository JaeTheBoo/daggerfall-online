// An Ocean Hole's abyss (src/world/oceanHoles.js) as the online world builds it: the pit an abyss's id names, and the
// one template every page in its room borrows.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { abyssPitOfId, getAbyssMapId, isAbyssMapId, onlineAbyssTemplate, tryFindTemplate, isSuitableTemplate } from '../../src/world/oceanHoles.js';
import { isMainStoryDungeon } from '../../src/world/dungeon/dungeonTextures.js';
import { loadGameFiles } from '../../game-server/src/levels.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
/** The game's own rows of `maps`, as the online template reads them. */
const rowsOf = (maps) => ({ regionCount: maps.regionCount, baseLocationCount: (r) => maps.baseLocationCount(r), location: (r, i) => maps.getLocation(r, i) });
/** Pits in the Bay and past it: the Bay's ids keep the mod's own, the others the world's abyss lane. */
const PITS = [[392, 338], [0, 0], [999, 499], [512, 120], [-40, 610], [1300, -200]];

test('abyss: an abyss\'s id names its pit, in the Bay and past it, and no other id names one', () => {
  for (const [x, y] of PITS) {
    const id = getAbyssMapId(x, y);
    assert.ok(isAbyssMapId(id), `${x},${y}`);
    assert.deepEqual(abyssPitOfId(id), [x, y], `${x},${y} from ${id}`);
  }
  assert.equal(getAbyssMapId(392, 338) >>> 20, 0x600, 'a Bay pit\'s id is the mod\'s own');
  for (const none of [0, 1, 5000, 0x60000000 + 500000, 0x5fffffff, 0x80100005, 0xf0000001, -1, 1.5, 'x', null])
    assert.equal(abyssPitOfId(none), null, String(none));
});

test('abyss: online the template is the world\'s, the game\'s own rows walked with no quest asked', { skip: !files }, () => {
  const maps = files.maps;
  for (const [x, y] of PITS) {
    const found = onlineAbyssTemplate(x, y, rowsOf(maps));
    assert.ok(found, `${x},${y}`);
    assert.ok(isSuitableTemplate(found.template, isMainStoryDungeon), `${x},${y}: ${found.template.name}`);
    // the same walk as the mod's own with no site linked, over the regions' own rows
    const mod = tryFindTemplate(x, y, { regionCount: maps.regionCount, locationCount: (r) => maps.baseLocationCount(r), location: (r, i) => maps.getLocation(r, i) }, () => 0, isMainStoryDungeon);
    assert.equal(found.template.mapTableData.mapId, mod.template.mapTableData.mapId);
    assert.deepEqual(found.savePosition, mod.savePosition);
  }
  // a quest's site at the world's template would turn the mod's walk; online it is borrowed all the same
  const [x, y] = PITS[0];
  const world = onlineAbyssTemplate(x, y, rowsOf(maps)).template.mapTableData.mapId;
  const quest = tryFindTemplate(x, y, { regionCount: maps.regionCount, locationCount: (r) => maps.baseLocationCount(r), location: (r, i) => maps.getLocation(r, i) }, (id) => (id === world ? 1 : 0), isMainStoryDungeon);
  assert.notEqual(quest.template.mapTableData.mapId, world, 'the mod passes over a quest\'s site');
});
