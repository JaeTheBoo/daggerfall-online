// @ts-check
// A dungeon's ground as the game server's judge reads it (game-server/src/groundJudge.js dungeonGroundBody,
// judgePlaces.js dungeonGround), by the id the professions key the dungeon with. Before the game's files are read it
// answers that it cannot read the place. Once they are, a Bay dungeon's ground is its own record's, as the page reads
// it, and a place the port made stands on the maps' ground at its pixel.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { setJudgeDungeons } from '../../game-server/src/groundJudge.js';
import { judgePlaceFiles, composeMaps } from '../../game-server/src/judgePlaces.js';
import {
  DUNGEON_GROUND_KIND, DUNGEON_UNKNOWN, GROUND_UNREAD, dungeonGroundRequest, dungeonGroundIdOf, dungeonGroundAnswerOf, groundRequest,
} from '../../src/net/realm/groundLaw.js';
import { dungeonIdentity } from '../../src/scenes/dungeonIdentity.js';
import { REGION_NAMES } from '../../src/formats/mapsTables.js';
import { BAY_PIXEL_IDS } from '../../src/world/placeIds.js';
import { lairPlaceId, lairSite } from '../../src/world/tamrielDungeons.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const WOODLANDS = 231;
const DAGGERFALL = 17;
/** A Bay dungeon's id: its pixel's. */
const BAY_ID = 213 * 1000 + 207;
/** An id past the Bay's pixels: a place the port made. */
const MADE_ID = 0x80000 + 1234;
/** How many lairs past the Bay the sample reads. */
const LAIRS_READ = 400;
/** Every how many of a region's places the sample reads one: a fifth of the Bay's places reads in a few seconds. */
const SAMPLE_EVERY = 5;

/** The judge's answer to `request`, as the judge's door reads a body. @param {unknown} request */
const judged = (request) => judgeBody(new TextEncoder().encode(JSON.stringify(request)));
/** The judge's answer to a well-formed request for dungeon `id`. @param {number} id */
const groundOf = (id) => judged(dungeonGroundRequest(id));

test('the law: a request names a dungeon by its whole id, and an answer is read only when it names a climate and a region (mutants: any id; any region)', () => {
  assert.deepEqual(dungeonGroundRequest(BAY_ID), { k: DUNGEON_GROUND_KIND, id: BAY_ID });
  assert.equal(dungeonGroundIdOf(dungeonGroundRequest(MADE_ID)), MADE_ID);
  assert.equal(dungeonGroundIdOf(dungeonGroundRequest(0xffffffff)), 0xffffffff, 'a whole 32-bit id');
  for (const id of [-1, 2 ** 32, 1.5, '4321', null]) assert.equal(dungeonGroundIdOf({ k: DUNGEON_GROUND_KIND, id }), null, String(id));
  assert.equal(dungeonGroundIdOf({ k: 'ground', id: BAY_ID }), null, 'another kind');
  assert.deepEqual(dungeonGroundAnswerOf({ ok: true, climate: WOODLANDS, region: DAGGERFALL, extra: 1 }), { climate: WOODLANDS, region: DAGGERFALL });
  assert.equal(dungeonGroundAnswerOf({ ok: false, why: DUNGEON_UNKNOWN }), null);
  assert.equal(dungeonGroundAnswerOf({ ok: true, climate: 'Woodlands', region: DAGGERFALL }), null);
  assert.equal(dungeonGroundAnswerOf({ ok: true, climate: WOODLANDS, region: REGION_NAMES.length }), null, 'past the regions');
  assert.equal(dungeonGroundAnswerOf({ ok: true, climate: WOODLANDS }), null, 'no region');
  assert.equal(dungeonGroundAnswerOf(null), null);
});

test('before the files are read the judge answers that it cannot read the place, and a malformed request is refused', () => {
  assert.deepEqual(groundOf(BAY_ID), { status: 200, body: { ok: false, why: GROUND_UNREAD }, k: DUNGEON_GROUND_KIND, id: '-' });
  assert.equal(judged({ k: DUNGEON_GROUND_KIND, id: -1 }).status, 400);
  assert.equal(judged({ k: DUNGEON_GROUND_KIND, id: BAY_ID, save: {} }).body.why, 'shape', 'a request that carries a save is no ground request');
});

test('with a reader, the judge answers its place, an id that names none as unknown, a reader that throws as unread, and a place past the Bay as unread until the continent is installed (mutants: unknown as unread; the continent unasked)', () => {
  const asked = [];
  setJudgeDungeons((id) => {
    asked.push(id);
    if (id === MADE_ID - 1) throw new Error('a broken read');
    return id === BAY_ID || id === MADE_ID ? { climate: WOODLANDS, region: DAGGERFALL } : null;
  });
  try {
    assert.deepEqual(groundOf(BAY_ID).body, { ok: true, climate: WOODLANDS, region: DAGGERFALL });
    assert.deepEqual(groundOf(BAY_ID + 1).body, { ok: false, why: DUNGEON_UNKNOWN });
    assert.ok(MADE_ID >= BAY_PIXEL_IDS);
    assert.deepEqual(groundOf(MADE_ID).body, { ok: false, why: GROUND_UNREAD }, 'the continent not installed');
    assert.deepEqual(asked, [BAY_ID, BAY_ID + 1], 'past the Bay the reader is not asked');
  } finally {
    setJudgeDungeons(null);
  }
  setJudgeDungeons(() => {
    throw new Error('a broken read');
  });
  try {
    assert.deepEqual(groundOf(BAY_ID).body, { ok: false, why: GROUND_UNREAD });
  } finally {
    setJudgeDungeons(null);
  }
});

test("once the files are read a Bay dungeon's ground is its own record's, as the page reads it, and a lair's past the Bay is the ground at its site (mutants: the climate's place; the made place unread)", { skip }, async () => {
  await judgeSetup({ arena2: ARENA2 });
  // the maps as the page composes them: a place's climate is read off its coast dilated, as the page's is
  const maps = composeMaps(judgePlaceFiles(/** @type {string} */ (ARENA2)).maps);
  /** @type {Map<number, number>} */
  const placesAtId = new Map();
  /** @type {Array<{ id: number, climate: number, region: number }>} */
  const sample = [];
  for (let region = 0; region < maps.regionCount; region++) {
    const table = maps.getRegion(region)?.mapTable ?? [];
    for (let index = 0; index < table.length; index++) {
      const id = dungeonIdentity({ mapTableData: { mapId: table[index].mapId } }, () => null).id;
      placesAtId.set(id, (placesAtId.get(id) ?? 0) + 1);
      if (index % SAMPLE_EVERY !== 0) continue;
      const location = maps.getLocation(region, index);
      sample.push({ id, climate: location.climate.worldClimate, region });
    }
  }
  const alone = sample.filter(({ id }) => placesAtId.get(id) === 1);
  assert.ok(alone.length > 500, `${alone.length} places sampled`);
  for (const { id, climate, region } of alone) {
    assert.deepEqual(groundOf(id).body, { ok: true, climate, region }, `place ${id}`);
  }
  let free = 0;
  while (placesAtId.has(free)) free++;
  assert.deepEqual(groundOf(free).body, { ok: false, why: DUNGEON_UNKNOWN }, 'a pixel no place stands on');
  let lairsOnLand = 0;
  for (let cell = 0; cell < LAIRS_READ; cell++) {
    const { px, py } = lairSite(cell);
    const pixel = judged(groundRequest(px, py)).body;
    if (!pixel.ok || pixel.region === null) continue;
    lairsOnLand++;
    assert.deepEqual(groundOf(lairPlaceId(cell)).body, { ok: true, climate: pixel.climate, region: pixel.region }, `lair ${cell} at ${px},${py}`);
  }
  assert.ok(lairsOnLand > LAIRS_READ / 2, `${lairsOnLand} lairs on land`);
});
