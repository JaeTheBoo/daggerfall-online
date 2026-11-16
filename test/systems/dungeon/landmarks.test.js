// Landmarks: every interior block's name, the same on every client, said once a visit as the player first walks in.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { landmarkNames, landmarkLine, LANDMARK_WORDS, LANDMARK_PLACES, entranceName, LANDMARK_PREF } from '../../../src/systems/dungeon/landmarkLaw.js';
import { landmarksPart } from '../../../src/scenes/dungeon/landmarksPart.js';
import { RDB_SIDE, blockIndexAt } from '../../../src/world/rdbLayout.js';
import { DUNGEON_TYPES } from '../../../src/formats/mapsFile.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { FEATURES } from '../../../src/systems/features.js';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
/** A table's words as the player reads them. */
const said = (list) => list.map((w) => w());
const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};
const plan = (type = 0, mapId = 1234567) => ({ id: { mapId, locationId: 4321 }, type });
const laid = (names) => names.map(([name, x, z, start = false]) => ({ name, originX: x * RDB_SIDE, originZ: z * RDB_SIDE, isStartingBlock: start }));
const BLOCKS = laid([['N0000071.RDB', 0, 0, true], ['W0000012.RDB', 1, 0], ['N0000002.RDB', 2, 0], ['M0000003.RDB', 3, 0], ['S0000999.RDB', 4, 0], ['B0000001.RDB', 5, 0]]);

test('every dungeon type has its words, every block kind its places, and a name fits a sentence', () => {
  assert.equal(LANDMARK_WORDS.length, Object.values(DUNGEON_TYPES).filter((v) => v < 255).length);
  for (const words of LANDMARK_WORDS) assert.ok(words.length >= 6 && new Set(said(words)).size === words.length);
  assert.deepEqual(Object.keys(LANDMARK_PLACES).sort(), ['M', 'N', 'S', 'W']);
  for (const list of [...LANDMARK_WORDS, ...Object.values(LANDMARK_PLACES)]) assert.ok(said(list).every((w) => /^[A-Z][a-z]+$/.test(w)), 'one word each, so a name is the pattern\'s');
  assert.equal(landmarkLine('the Hall of Ash'), 'You enter the Hall of Ash.');
});

test('the names: none for a border block, the entrance for the start, a type\'s word and a kind\'s place for the rest, never twice', () => {
  const names = landmarkNames(plan(0), BLOCKS);
  assert.deepEqual(names, ['the Entrance', 'the Floodway of Shadows', 'the Cloister of Ash', 'the Ossuary of Shadows', 'the Chancel of Silence', null], 'pinned: each block its own lane of the dungeon\'s ids');
  assert.equal(names[0], entranceName());
  assert.equal(names[5], null, 'a border block is a wall');
  const place = (n) => n.split(' ')[1];
  assert.ok(said(LANDMARK_PLACES.W).includes(place(names[1])), names[1]);
  assert.ok(said(LANDMARK_PLACES.N).includes(place(names[2])), names[2]);
  assert.ok(said(LANDMARK_PLACES.M).includes(place(names[3])), names[3]);
  assert.ok(said(LANDMARK_PLACES.S).includes(place(names[4])), names[4]);
  for (const n of names.slice(1, 5)) assert.ok(said(LANDMARK_WORDS[0]).includes(n.split(' ')[3]), n);
  assert.equal(new Set(names.filter(Boolean)).size, 5, 'never one name twice');
  assert.deepEqual(landmarkNames(plan(0), BLOCKS), names, 'the same on every client');
  assert.notDeepEqual(landmarkNames(plan(0, 7654321), BLOCKS), names, 'another dungeon, other names');
  // a crowded dungeon: twenty flooded blocks of a cave share 36 names, and still no name is given twice
  const crowd = landmarkNames(plan(6), laid(Array.from({ length: 20 }, (_, i) => [`W00000${10 + i}.RDB`, i, 1])));
  assert.equal(new Set(crowd).size, 20);
  const volcanic = landmarkNames(plan(16), BLOCKS);
  for (const n of volcanic.slice(1, 5)) assert.ok(said(LANDMARK_WORDS[16]).includes(n.split(' ')[3]), n);
});

test('a forged block\'s name reads the kind it carries, its source\'s, as its own name says nothing', () => {
  const forged = laid([['NF00000000000A1.RDB', 0, 0, true], ['NF00000000000A2.RDB', 1, 0], ['NF00000000000A3.RDB', 2, 0], ['NF00000000000A4.RDB', 3, 0], ['NF00000000000A5.RDB', 4, 0]]);
  ['N', 'W', 'M', 'S', null].forEach((kind, i) => {
    if (kind) forged[i].kind = kind;
  });
  const names = landmarkNames(plan(0), forged);
  const place = (n) => n.split(' ')[1];
  assert.equal(names[0], entranceName());
  assert.ok(said(LANDMARK_PLACES.W).includes(place(names[1])), names[1]);
  assert.ok(said(LANDMARK_PLACES.M).includes(place(names[2])), names[2]);
  assert.ok(said(LANDMARK_PLACES.S).includes(place(names[3])), names[3]);
  assert.ok(said(LANDMARK_PLACES.N).includes(place(names[4])), `no kind: a normal block's (${names[4]})`);
  assert.equal(landmarkNames(plan(0), [{ ...BLOCKS[1], kind: 'Q' }])[0].split(' ')[1], landmarkNames(plan(0), [BLOCKS[1]])[0].split(' ')[1], 'a kind it does not know: its name\'s');
});

test('a point is over the block whose footprint holds it', () => {
  assert.equal(blockIndexAt(BLOCKS, 1, 1), 0);
  assert.equal(blockIndexAt(BLOCKS, RDB_SIDE + 0.5, 3), 1);
  assert.equal(blockIndexAt(BLOCKS, -1, 0), -1);
  assert.equal(blockIndexAt(BLOCKS, 6 * RDB_SIDE, 0), -1);
});

test('the landmarks part says a block\'s name once a visit as the player first walks in, never the entrance\'s, and keeps it in the save', () => {
  setPref(LANDMARK_PREF, true);
  const said = [];
  const engine = { plan: plan(0), ctx: { blocks: BLOCKS, hud: { add: (t) => said.push(t) } } };
  const part = landmarksPart(engine);
  const names = part.names();
  const walk = (x) => part.frame(0.1, [x * RDB_SIDE + 3, 0, 3]);
  walk(0);
  assert.deepEqual(said, [], 'the way in is not announced');
  walk(1);
  walk(1);
  walk(2);
  walk(1);
  assert.deepEqual(said, [landmarkLine(names[1]), landmarkLine(names[2])], 'each once, in the order walked');
  assert.equal(part.nameAt(1.5 * RDB_SIDE, 2), names[1]);
  const snap = part.snapshot();
  const again = landmarksPart({ plan: plan(0), ctx: { blocks: BLOCKS, hud: { add: (t) => said.push(t) } } });
  again.restore(snap);
  again.frame(0.1, [1 * RDB_SIDE + 3, 0, 3]);
  assert.equal(said.length, 2, 'a loaded visit does not say it again');
  part.restore(null);
  walk(1);
  assert.equal(said.length, 3, 'a load with no record for this dungeon forgets the visit: the block is said again');
  part.restore({ told: [2, 'x', 99] });
  walk(2);
  walk(1);
  assert.deepEqual(said.slice(3), [landmarkLine(names[1])], 'a record lays back only what it holds');
  assert.deepEqual(part.snapshot().told.sort(), [0, 1, 2], 'the way in, told from the start');
  setPref(LANDMARK_PREF, false);
  const off = landmarksPart({ plan: plan(0), ctx: { blocks: BLOCKS, hud: { add: (t) => said.push(t) } } });
  off.frame(0.1, [3 * RDB_SIDE + 3, 0, 3]);
  assert.equal(said.length, 4, 'switched off: silent');
  setPref(LANDMARK_PREF, true);
  assert.equal(landmarksPart({ plan: plan(0), ctx: { blocks: laid([['B0000001.RDB', 0, 0]]) } }), null, 'nothing to name, no part');
});

test('dungeon landmarks: the Features row and its Settings place', () => {
  const f = FEATURES.find((x) => x.id === 'dungeon-landmarks');
  assert.deepEqual({ ...f.control }, { store: 'prefs', key: LANDMARK_PREF, initial: true, online: 'player' });
  assert.match(rd('src/ui/settings/settingsMap.js'), /'feat:dungeon-traps',\s*'feat:dungeon-landmarks',?\s*\]/);
  assert.match(rd('src/scenes/dungeon/dungeonParts.js'), /\blandmarksPart\b/);
});

test('every Bay dungeon names its interior blocks, each once, at full size (ARENA2)', needsData, async () => {
  const { loadData } = await import('../../../tools/climbDungeonProbe.mjs');
  const { everyDungeon } = await import('../../../tools/delveSiteProbe.mjs');
  const { dungeonPlanOf } = await import('../../../src/world/dungeon/plan/dungeonPlan.js');
  const data = loadData(ARENA2);
  let named = 0;
  for (const [r, l] of everyDungeon(data.maps)) {
    const loc = data.maps.getLocation(r, l);
    const blocks = loc.dungeon.blocks.map((b) => ({ name: b.blockName, originX: b.x * RDB_SIDE, originZ: b.z * RDB_SIDE, isStartingBlock: b.isStartingBlock }));
    const names = landmarkNames(dungeonPlanOf(loc), blocks);
    const interior = blocks.filter((b) => !/^B/i.test(b.name) && !b.isStartingBlock).length;
    assert.equal(names.filter((n) => n && n !== entranceName()).length, interior, loc.name);
    assert.equal(new Set(names.filter(Boolean)).size, names.filter(Boolean).length, `${loc.name}: each name once`);
    named += interior;
  }
  assert.ok(named > 4000);
});
