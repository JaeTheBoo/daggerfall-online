// ORE-MAP (FIELD BUGS 2026-10-11d #4, the Discord's "Arbitrary mining conditions to 'unlock' higher nodes.": "how are we
// supposed to tell if higher tier veins have been unlocked in an area?" and "If at all possible can you please add
// something to the overworld map like 'this area is known for X ore'"). The held map's bare ground answers with a card
// (ui/oreMapTip.js): the ground's veins (its climate's table), the rare ores its region is home to, its main source and
// its province's richness, then its dungeons' deep veins - every word read off the law that stands the veins, so the
// card cannot promise an ore the ground would not give. The world host hands the map the card off its own maps.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { oreMapTip, oreWord, ORE_TIP_TITLE } from '../../src/ui/oreMapTip.js';
import { readTip, ORE_TIP_LINES_MAX, TIP_TEXT_MAX } from '../../src/ui/eventMapMarks.js';
import { VEIN_TABLES, veins, UNCONFIRMED_VEIN_TIER } from '../../src/net/nodeLaw.js';
import { regionalDraws, mainSourceOres } from '../../src/net/regionalNodes.js';
import { minedMaterial } from '../../src/net/professionLaw.js';
import { CLIMATES } from '../../src/formats/mapsFile.js';
import { REGION_NAMES, CYRODIIL_REGION, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { richness } from '../../src/net/provinceNodes.js';
import { createGatherHost } from '../../src/scenes/gatherHost.js';
import { mineKind } from '../../src/scenes/mineHost.js';
import { TERRAIN_SIZE, HEIGHTMAP_DIMENSION } from '../../src/world/terrain/terrainSampler.js';
import { MINING_GROUND_LINE } from '../../src/ui/professions/profPages.js';
import { hostText } from '../hostText.mjs';

const GLENUMBRA = 59, SENTINEL = 20, WAYREST = 23, BETONY = 19, ALIKR = 0;
const MORROWIND = regionOfTheatre(4);
const DUNGEONS = 'Dungeons: Silver, Gold, Dwarven Scrap, Platinum, Adamantium';
const DUNGEON_RULE = 'Witnessed once 3 players with accounts at least a week old gather here';

test('ORE-MAP: the card says a pixel\'s veins, its rare veins, its main source, its richness and its dungeons\' - for the report\'s own case, a woodland of Glenumbra, and the lands that are homes (mutants: the rare line unsaid; the main source unsaid; the richness unsaid)', () => {
  assert.deepEqual(oreMapTip({ climate: CLIMATES.Woodlands, region: GLENUMBRA }), { title: ORE_TIP_TITLE, lines: [
    'Veins: Iron, Copper, Tin, Lodestone',
    'Rare veins: Mithril, Moonstone',
    DUNGEONS,
    'Moonstone only in witnessed dungeons',
    DUNGEON_RULE,
  ] });
  assert.deepEqual(oreMapTip({ climate: CLIMATES.Mountain, region: WAYREST }).lines, [
    'Veins: Iron, Silver, Gold', 'Rare veins: Orichalcum, Mithril, Platinum, Moonstone', 'Main source of Orichalcum', DUNGEONS,
  ], 'Wayrest, Orichalcum\'s main source');
  assert.deepEqual(oreMapTip({ climate: CLIMATES.Desert, region: SENTINEL }).lines.slice(0, 3), [
    'Veins: Iron, Lead, Sulphur, Gold', 'Rare veins: Dwarven Scrap, Moonstone', 'Main source of Dwarven Scrap',
  ], 'the Sentinel kingdom\'s desert');
  assert.deepEqual(oreMapTip({ climate: CLIMATES.Mountain, region: MORROWIND }).lines, [
    'Veins: Iron, Silver, Gold', 'Rare veins: Ebony, Adamantium, Platinum, Dwarven Scrap, Moonstone', 'Main source of Ebony, Dwarven Scrap',
    'Morrowind: 2x the veins', DUNGEONS,
  ], 'a province: its rare ores, its main sources and its richness');
  assert.deepEqual(oreMapTip({ climate: CLIMATES.Swamp, region: BETONY }).lines, ['Veins: Iron, Mercury, Sulphur', 'Rare veins: Moonstone', DUNGEONS], 'a Swamp - no deep ore of its own - waits on nothing');
  assert.deepEqual(oreMapTip({ climate: CLIMATES.Mountain, region: null }).lines, ['Veins: Iron, Silver, Gold', DUNGEONS], 'no region: no rare veins');
  assert.equal(oreMapTip({ climate: CLIMATES.Ocean, region: GLENUMBRA }), null, 'the sea stands no vein');
  assert.equal(oreWord('ore:mithril'), 'Mithril');
  assert.equal(oreWord('ore:dwarven'), 'Dwarven Scrap');
});

test('ORE-MAP: the card is the vein law\'s own - over every climate a vein stands in and every region, it names its climate\'s table, its region\'s rare ores and main sources and its richness, and fits the map\'s card unclipped; a read vein\'s rare ore is always on its card, an unread vein never rare (mutants: the rare line not the draws; the held tier not UNCONFIRMED_VEIN_TIER)', () => {
  for (const [climate, table] of Object.entries(VEIN_TABLES).map(([c, t]) => [Number(c), t])) {
    for (let region = 0; region < REGION_NAMES.length; region++) {
      const card = oreMapTip({ climate, region });
      assert.deepEqual(readTip(card, { linesMax: ORE_TIP_LINES_MAX }), card, `climate ${climate} region ${region}: the map's card shows it whole`);
      assert.ok(card.lines.every((l) => l.length <= TIP_TEXT_MAX));
      assert.equal(card.lines[0], `Veins: ${table.map(oreWord).join(', ')}`);
      const rare = regionalDraws('vein', climate, region).map((draw) => oreWord(draw.material));
      assert.equal(card.lines.find((l) => l.startsWith('Rare veins: ')), rare.length ? `Rare veins: ${rare.join(', ')}` : undefined, `region ${region}'s rare ores`);
      const main = mainSourceOres(region).map(oreWord).filter((ore) => rare.includes(ore));
      assert.equal(card.lines.find((l) => l.startsWith('Main source of ')), main.length ? `Main source of ${main.join(', ')}` : undefined, `region ${region}'s main sources`);
      const rich = richness(region, 'vein');
      assert.equal(card.lines.includes(`${REGION_NAMES[region]}: ${rich}x the veins`), rich > 1, `region ${region}'s richness`);
      if (region === CYRODIIL_REGION) assert.equal(rich, 1, 'Cyrodiil stands its climate\'s counts');
    }
    // the law: over thirty days, a read vein's rare ore is on its card, and an unread vein holds no rare ore
    for (const region of [ALIKR, WAYREST, MORROWIND]) {
      const said = oreMapTip({ climate, region }).lines.join('\n');
      for (let day = 20500; day < 20530; day++) {
        for (const v of veins({ x: 300, y: 200, day, climate, region, confirmed: true })) {
          if (v.regional) assert.ok(said.includes(oreWord(v.material)), `${v.material} stood in region ${region}, unsaid`);
        }
        for (const v of veins({ x: 300, y: 200, day, climate, region, confirmed: false })) {
          assert.ok(!v.regional && minedMaterial(v.material).tier <= UNCONFIRMED_VEIN_TIER, `${v.material} stood unread`);
        }
      }
    }
  }
});

test('ORE-MAP: the world host hands the held map the card online, off its own maps - and the gathering host stands every pixel\'s veins as read ground, whatever a witness said of it; the Mining page says where to look (mutants: the card offline; the stand on the witnesses\' word)', async () => {
  const w = hostText('src/scenes/world.js');
  assert.match(w, /      oreAt: profBook \? oreMapAt : null,/);
  assert.match(w, /const oreMapAt = \(px, py\) => oreMapTip\(\{ climate: maps\.getClimateIndex\(px, py\), region: maps\.getRegionIndexAt\(px, py\) \}\);/, 'the ground\'s own climate and region, as the gathering host reads them');
  assert.match(w, /pixelInfo: \(x, y\) => \{ try \{ return \{ climate: maps\.getClimateIndex\(x, y\), region: maps\.getRegionIndexAt\(x, y\) \}; \}/, 'the same reads the veins stand by');
  assert.match(MINING_GROUND_LINE, /Point at ground on the world map to see its ores\.$/);
  const WOODS = CLIMATES.Woodlands, PX = 405, PY = 150, DAY = 20500;
  const law = veins({ x: PX, y: PY, day: DAY, climate: WOODS, region: GLENUMBRA, confirmed: true });
  const rocks = law.map((v) => [v.u * TERRAIN_SIZE - 2, 0, v.v * TERRAIN_SIZE + 4, v.u * TERRAIN_SIZE + 2, 6, v.v * TERRAIN_SIZE + 8]);
  const entry = { px: PX, py: PY, samples: new Float32Array(HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION).fill(0.5), tilemap: new Uint8Array(128 * 128).fill(2), locationRect: null, batches: [], rocks };
  const book = {
    state: { open: true, today: {}, caps: { stores: 5000 } },
    stale: () => false, refresh: async () => ({ ok: true }), pixel: () => ({ state: 'disputed', climate: CLIMATES.Swamp, region: BETONY }), pump: () => {},
    askPixels: async () => [], dungeon: () => null, askDungeon: async () => false, held: () => 0, taken: () => false, counting: () => false,
    track: () => ({ rank: 100, specs: { 50: null, 100: null } }), harvest: () => new Promise(() => {}),
  };
  const built = new Map([[`${PX},${PY}`, entry]]);
  const host = createGatherHost({
    book, kinds: [mineKind({ book })], hud: { setPrompt: () => {}, setMeter: () => {}, toast: () => {}, banner: () => {}, setChip: () => {}, frame: () => {}, dispose: () => {} },
    renderer: { createBillboardBatch: () => ({}), destroyBatch: () => {} }, getTexture: async () => ({ recordCount: 999 }), uploadRecord: () => {}, billboardSize: () => ({ w: 0.3, h: 0.3 }), flatBatchAabb: () => [0, 0, 0, 0, 0, 0],
    built: () => built, pixelTranslation: (x, y, out) => { out[0] = 0; out[1] = 0; out[2] = 0; return out; },
    pixelInfo: () => ({ climate: WOODS, region: GLENUMBRA }), nowMs: () => DAY * 86_400_000 + 43_200_000,
    eye: () => ({ pos: [0, 1.6, 0], dir: [0, 0, 1] }), view: () => ({ yaw: 0, pitch: 0 }), feet: () => [0, 0, 0], entity: () => ({ items: [], stats: {} }),
    keyLabel: () => 'E', input: () => ({ held: false, attack: false, choice: false }), active: () => true, activeDungeon: () => false,
  });
  const tick = () => new Promise((r) => setImmediate(r));
  host.onBuilt(entry);
  for (let i = 0; i < 4; i++) await tick();
  const stood = host.nodesOf(PX, PY).filter((n) => n.what === 'vein').map((n) => n.material);
  assert.ok(stood.length > 0, 'veins stand');
  assert.deepEqual(stood, law.map((v) => v.material).slice(0, stood.length), 'the read draw, not the disputed witnesses\' Swamp');
  host.dispose?.();
});
