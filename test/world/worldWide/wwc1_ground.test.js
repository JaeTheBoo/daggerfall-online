// WW-C1 (bible/03-World/World-Wide.md WW-C) - THE PROVINCES' GROUND: each province past the Bay rich in its own kinds
// and ore (net/provinceNodes.js), on ground the witnesses confirmed; Cyrodiil, with no row of its own, its climate's
// nodes alone, as a Bay region; the nodes' law's ground the world's whole grid (net/nodeLaw.js pixelOk), and a province
// never claimed on the Bay's own map (regionOnPixel). One slot law both ends read (nodeSlots).
import '../../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { standService, T0 } from '../../accountDb.mjs';
import { harvestNode } from '../../../server-account/src/professions.js';
import {
  nodeSlots, veinSlots, treeSlots, veins, trees, herbPatches, boulders, vein, tree, regionSignature, pixelOk,
  regionOnPixel, nodeKey, NODE_COUNTS, VEIN_TABLES, WOOD_TABLES, HERB_TABLES, RARE_WOODS, UNCONFIRMED_VEIN_TIER, JUNGLE_TREE_SLOTS,
  pixelKey, pixelReport, WITNESS,
} from '../../../src/net/nodeLaw.js';
import { PROVINCE_GROUND, PROVINCE_ORE_SLOTS, RICH_KINDS, richness, provinceOres } from '../../../src/net/provinceNodes.js';
import { CLIMATES, CYRODIIL_REGION, regionOfTheatre, PROVINCE_REGION_NAMES, BAY_REGION_COUNT } from '../../../src/formats/mapsTables.js';
import { PROVINCES } from '../../../src/world/tamriel/tamrielGeography.js';
import { THEATRE_KEYS, theatreAt } from '../../../src/world/worldWide/worldGrid.js';
import { minedMaterial } from '../../../src/net/professionLaw.js';
import { utcDay } from '../../../src/net/marksLaw.js';
import { BANTHA_AREA_ROWS } from '../../../src/world/jungle/banthaArea.js';

const NOW = T0;
const TODAY = utcDay(NOW);
const C = CLIMATES;
const PROVINCE_REGIONS = PROVINCE_REGION_NAMES.map((_, i) => regionOfTheatre(i + 1));
/** A pixel of Cyrodiil's (the Imperial Province's - theatre 9), well inside it. */
const CX = 2400, CY = 900;
/** A pixel of High Rock's past the Bay (theatre 1), north of the Bay's map: Woodlands, rich in trees and herbs, Mithril. */
const HX = 500, HY = -100;
const HIGH_ROCK = regionOfTheatre(1);
const days = (n, from = 20500) => Array.from({ length: n }, (_, i) => from + i);
const tierOf = (k) => minedMaterial(k)?.tier ?? 0;

test('WW-C1 the provinces\' ground: each province\'s climate is the map\'s, its richness its own kinds\', its own ore - Cyrodiil no row of its own, so its climate\'s alone and no ore (mutants: a climate not the map\'s; Cyrodiil rich again)', () => {
  assert.equal(theatreAt(CX, CY), 9, 'the Cyrodiil pixel is Cyrodiil\'s');
  assert.equal(theatreAt(HX, HY), 1, 'the High Rock pixel is High Rock\'s');
  // the climates the table names are the provinces' own (world/tamriel/tamrielGeography.js PROVINCES)
  for (const r of PROVINCE_REGIONS) {
    if (r === CYRODIIL_REGION) continue;
    const key = THEATRE_KEYS[r - BAY_REGION_COUNT + 1];
    const climate = PROVINCES.find((p) => p.key === key)?.climate;
    assert.equal(PROVINCE_GROUND[r].climate, climate, `${key}: the map's climate`);
  }
  assert.equal(Object.keys(PROVINCE_GROUND).length, 8, 'every province but Cyrodiil');
  assert.equal(PROVINCE_GROUND[CYRODIIL_REGION], undefined, 'Cyrodiil has no ground of its own');
  for (const g of Object.values(PROVINCE_GROUND)) {
    assert.ok(Object.keys(g.rich).length >= 1 && Object.keys(g.rich).every((k) => RICH_KINDS.includes(k) && g.rich[k] >= 2), 'rich in a kind of the four, at least twice');
    assert.ok(Object.keys(g.rich).every((k) => NODE_COUNTS[g.climate][k] > 0), 'and in a kind its climate stands at all');
    if (g.ore) assert.ok(minedMaterial(g.ore), `${g.ore} is a mined material`);
  }
  for (const kind of RICH_KINDS) {
    assert.equal(richness(CYRODIIL_REGION, kind), 1, `Cyrodiil's ${kind}: its climate's count`);
    for (let r = 0; r < BAY_REGION_COUNT; r++) assert.equal(richness(r, kind), 1, 'a Bay region is as it was');
  }
  assert.deepEqual([richness(regionOfTheatre(6), 'tree'), richness(regionOfTheatre(6), 'vein')], [4, 1], 'Valenwood: four times the trees, its veins sprinkled');
  assert.deepEqual(provinceOres(regionOfTheatre(3)), Array(PROVINCE_ORE_SLOTS).fill('ore:orichalcum'), 'Skyrim\'s own ore, twice');
  assert.deepEqual(provinceOres(regionOfTheatre(6)), [], 'Valenwood holds no ore of its own');
  assert.deepEqual(provinceOres(CYRODIIL_REGION), [], 'nor Cyrodiil');
  assert.deepEqual(provinceOres(17), [], 'a Bay region\'s is its crown\'s (regionSignature)');
});

test('WW-C1 one slot law: a confirmed province pixel stands its richness times its climate\'s, its ores beside its veins; unconfirmed its climate\'s alone; Cyrodiil, the Bay and the jungle their climate\'s (mutants: richness on unconfirmed ground; the ores unconfirmed; the jungle multiplied; Cyrodiil rich again)', () => {
  const W = C.Woodlands;
  const at = (kind, region, confirmed, climate = W, x = HX, y = HY) => nodeSlots(kind, { x, y, climate, region, confirmed });
  // the Bay: Daggerfall's veins its four and its Moonstone's two, as AUDIT 29 A6 stood them
  assert.deepEqual(['tree', 'herb', 'vein', 'boulder'].map((k) => at(k, 17, true, W, 300, 200)), [12, 8, 6, 3]);
  // High Rock past the Bay, confirmed: three times the trees, twice the herbs, its Mithril twice beside the veins
  assert.deepEqual(['tree', 'herb', 'vein', 'boulder'].map((k) => at(k, HIGH_ROCK, true)), [12 * 3, 8 * 2, 4 + 2, 3]);
  // unconfirmed: the climate's alone - the province is the claim a lie is worth most on
  assert.deepEqual(['tree', 'herb', 'vein', 'boulder'].map((k) => at(k, HIGH_ROCK, false)), [12, 8, 4, 3]);
  assert.deepEqual(['tree', 'herb', 'vein', 'boulder'].map((k) => at(k, null, true)), [12, 8, 4, 3], 'no region named: the climate\'s');
  // Cyrodiil, confirmed or not: the Woodlands' own, as a Bay region with no crown's ore
  for (const confirmed of [true, false]) {
    assert.deepEqual(['tree', 'herb', 'vein', 'boulder'].map((k) => at(k, CYRODIIL_REGION, confirmed, W, CX, CY)), [12, 8, 4, 3], `Cyrodiil, confirmed ${confirmed}`);
  }
  // Skyrim: its veins three times the Mountain's and its Orichalcum twice; its trees sprinkled
  assert.deepEqual(['tree', 'vein', 'boulder'].map((k) => at(k, regionOfTheatre(3), true, C.Mountain)), [4, 12 * 3 + 2, 5 * 2]);
  // a kind the climate stands none of stays none (Hammerfell's desert grows no tree)
  assert.equal(at('tree', regionOfTheatre(2), true, C.Desert), 0);
  // the three readers are the one law
  assert.equal(veinSlots({ climate: W, region: HIGH_ROCK, confirmed: true }), at('vein', HIGH_ROCK, true));
  assert.equal(treeSlots({ x: HX, y: HY, climate: W, region: HIGH_ROCK, confirmed: true }), at('tree', HIGH_ROCK, true));
  assert.equal(veinSlots({ climate: W, region: CYRODIIL_REGION, confirmed: true }), at('vein', CYRODIIL_REGION, true, W, CX, CY));
  // the jungle's forty-eight, whatever the region says (JUNGLE-WOODS: its area's, never multiplied)
  const [jy, jx] = BANTHA_AREA_ROWS[0];
  assert.equal(treeSlots({ x: jx, y: jy, climate: C.Rainforest, region: regionOfTheatre(6), confirmed: true }), JUNGLE_TREE_SLOTS);
  // what the law stands is what it counts
  for (const kind of ['tree', 'herb', 'vein', 'boulder']) {
    for (const [region, x, y] of [[HIGH_ROCK, HX, HY], [CYRODIIL_REGION, CX, CY]]) {
      const p = { x, y, day: TODAY, climate: W, region, confirmed: true };
      const stood = kind === 'tree' ? trees(p) : kind === 'herb' ? herbPatches(p) : kind === 'vein' ? veins(p) : boulders(p);
      if (kind !== 'tree') assert.equal(stood.length, at(kind, region, true, W, x, y), `${kind}: every slot stands`);
      assert.ok(stood.every((n) => n.slot < at(kind, region, true, W, x, y)));
    }
  }
});

test('WW-C1 a pixel draws over its own climate\'s tables alone: Cyrodiil\'s confirmed ground the Woodlands\' metals, woods and herbs and no province\'s ore; High Rock\'s the same tables with its Mithril beside; unconfirmed, held to their tiers (mutants: Cyrodiil\'s tables merged again; a province\'s ore in Cyrodiil; the tiers unheld)', () => {
  const W = C.Woodlands;
  const metals = new Set(), sigs = new Set(), woods = new Set(), herbs = new Set(), highRockSigs = new Set();
  for (const day of days(40)) {
    for (const v of veins({ x: CX, y: CY, day, climate: W, region: CYRODIIL_REGION, confirmed: true })) (v.signature ? sigs : metals).add(v.material);
    for (const t of trees({ x: CX, y: CY, day, climate: W, region: CYRODIIL_REGION, confirmed: true })) woods.add(t.material);
    for (const h of herbPatches({ x: CX, y: CY, day, climate: W, region: CYRODIIL_REGION, confirmed: true })) herbs.add(h.herb);
    for (const v of veins({ x: HX, y: HY, day, climate: W, region: HIGH_ROCK, confirmed: true })) {
      if (v.signature) highRockSigs.add(v.material);
      else assert.ok(VEIN_TABLES[W].includes(v.material), `High Rock's metal its climate's: ${v.material}`);
    }
    // unconfirmed: the Woodlands' own table, held to the unwitnessed tier; no ore of a province's; no wood past tier 2
    for (const [region, x, y] of [[CYRODIIL_REGION, CX, CY], [HIGH_ROCK, HX, HY]]) {
      for (const v of veins({ x, y, day, climate: W, region, confirmed: false })) {
        assert.ok(VEIN_TABLES[W].includes(v.material) && !v.signature && v.tier <= UNCONFIRMED_VEIN_TIER, v.material);
      }
      for (const t of trees({ x, y, day, climate: W, region, confirmed: false })) assert.ok(t.tier <= 2 && !t.rare, t.material);
    }
  }
  assert.ok(metals.size > 0 && [...metals].every((k) => VEIN_TABLES[W].includes(k)), `Cyrodiil's metals the Woodlands': ${[...metals]}`);
  assert.deepEqual([...sigs], [], 'no province\'s ore in Cyrodiil');
  assert.deepEqual([...highRockSigs], ['ore:mithril'], 'High Rock\'s Mithril beside its veins');
  assert.ok(woods.size > 0 && [...woods].every((k) => k === 'log:pine' || WOOD_TABLES[W].includes(k) || RARE_WOODS[W] === k), `Cyrodiil's woods the Woodlands': ${[...woods]}`);
  assert.ok(herbs.size > 0 && [...herbs].every((h) => HERB_TABLES[W].flat().includes(h)), 'Cyrodiil\'s herbs the Woodlands\'');
  // a slot past the day's count stands nothing - nor a vein of a province's ore off confirmed ground
  const n = veinSlots({ climate: W, region: CYRODIIL_REGION, confirmed: true });
  assert.equal(vein({ x: CX, y: CY, day: TODAY, slot: n, climate: W, region: CYRODIIL_REGION, confirmed: true }), null);
  assert.equal(vein({ x: HX, y: HY, day: TODAY, slot: 4, climate: W, region: HIGH_ROCK, confirmed: false }), null);
  assert.equal(tree({ x: HX, y: HY, day: TODAY, slot: 12, climate: W, region: HIGH_ROCK, confirmed: false }), null);
  assert.equal(regionSignature(CYRODIIL_REGION), null, 'Cyrodiil stands no ore of its own');
  assert.equal(regionSignature(HIGH_ROCK).slots, PROVINCE_ORE_SLOTS);
});

test('WW-C1 the ground is the world\'s grid, and a province is never claimed on the Bay\'s map (mutants: the Bay\'s map alone; a province on the Bay)', () => {
  assert.deepEqual([[CX, CY], [-800, 1500], [8191, -8191], [8192, 0], [0, -8192]].map(([x, y]) => pixelOk(x, y)), [true, true, true, false, false]);
  assert.deepEqual([[CYRODIIL_REGION, 300, 200], [regionOfTheatre(1), 999, 499], [CYRODIIL_REGION, CX, CY], [CYRODIIL_REGION, 1000, 200], [17, 300, 200], [17, CX, CY], [0, -5, 250]]
    .map(([r, x, y]) => regionOnPixel(r, x, y)), [false, false, true, true, true, true, true]);
});

test('WW-C1 the service: a High Rock vein past the Woodlands\' four is refused on unwitnessed ground and taken on confirmed; Cyrodiil\'s past its four refused even confirmed; a province claimed on the Bay\'s map is refused (mutants: the bound the climate\'s; richness unconfirmed; no Bay check; Cyrodiil rich again)', async () => {
  const s = await standService({ PROFESSIONS_OPEN: 'on' });
  const raw = s.env.DB._raw;
  const realNow = Date.now;
  Date.now = () => NOW * 1000;
  try {
    const w = await s.registered('Mac');
    raw.prepare('UPDATE players SET registered_at = ? WHERE id = ?').run(NOW - WITNESS.ageS, w.id);
    const row = () => raw.prepare('SELECT * FROM players WHERE id = ?').get(w.id);
    raw.prepare('INSERT OR REPLACE INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, ?)').run(w.id, w.character, 'mining', 100_000, NOW);
    const W = C.Woodlands;
    const ask = (x, y, slot, region, rid) => harvestNode({ db: s.env.DB, nowS: NOW, rand: (b) => globalThis.crypto.getRandomValues(b) }, row(), s.env, {
      character: w.character, node: nodeKey({ kind: 'vein', x, y, day: TODAY, slot }), kind: 'ore', climate: W, region, act: { strikes: 3, glints: 0 }, at: NOW - 2, rid,
    });
    assert.equal((await ask(HX, HY, 4, HIGH_ROCK, 'wwc1-0001')).error, 'bad-node', 'unwitnessed: the Woodlands\' four veins alone');
    assert.equal((await ask(300, 200, 0, HIGH_ROCK, 'wwc1-0002')).error, 'prof-pixel', 'High Rock past the Bay claimed on the Bay\'s map');
    // three accounts a week old witness the pixels High Rock's and Cyrodiil's
    for (const name of ['Ada', 'Bram', 'Cass']) {
      const a = await s.registered(name);
      raw.prepare('INSERT INTO world_witness (kind, key, account, report, region, at) VALUES (?, ?, ?, ?, ?, ?)').run('pixel', pixelKey(HX + 1, HY), a.id, pixelReport(W, HIGH_ROCK), HIGH_ROCK, NOW - 3600);
      raw.prepare('INSERT INTO world_witness (kind, key, account, report, region, at) VALUES (?, ?, ?, ?, ?, ?)').run('pixel', pixelKey(CX + 1, CY), a.id, pixelReport(W, CYRODIIL_REGION), CYRODIIL_REGION, NOW - 3600);
    }
    const slot = veinSlots({ climate: W, region: HIGH_ROCK, confirmed: true }) - 1;   // the last: a province's ore
    const r = await ask(HX + 1, HY, slot, HIGH_ROCK, 'wwc1-0003');
    assert.equal(r.error, undefined, JSON.stringify(r));
    assert.equal(r.ok, true);
    assert.equal(vein({ x: HX + 1, y: HY, day: TODAY, slot, climate: W, region: HIGH_ROCK, confirmed: true }).material, provinceOres(HIGH_ROCK).at(-1));
    assert.equal((await ask(HX + 1, HY, slot + 1, HIGH_ROCK, 'wwc1-0004')).error, 'bad-node', 'and none past it');
    assert.equal((await ask(CX + 1, CY, 4, CYRODIIL_REGION, 'wwc1-0005')).error, 'bad-node', 'Cyrodiil confirmed: the Woodlands\' four alone');
  } finally { Date.now = realNow; }
});

test('WW-C1 both ends: the client stands the pixel\'s region into every kind, the service bounds every slot by nodeSlots (mutants: a host without the region; the service\'s old ternary)', () => {
  const src = (f) => readFileSync(new URL(`../../../${f}`, import.meta.url), 'utf8');
  assert.match(src('src/scenes/treeHost.js'), /standTrees\(\{ px, py, day, climate: info\.climate, region: info\.region, confirmed,/);
  assert.match(src('src/scenes/herbHost.js'), /px,\n\s*py,\n\s*day,\n\s*climate: info\.climate,\n\s*region: info\.region,\n\s*confirmed,\n\s*seasonalEye:/);
  assert.match(src('src/scenes/mineHost.js'), /boulders\(\{ x: px, y: py, day, climate, region, confirmed \}\)/);
  const svc = src('server-account/src/professions.js');
  // PIN MOVED (AUDIT TESA II J5, bible/06-Systems/Professions-Arc.md JUNGLE-WOODS PAST THE BAY): and the witnesses' jungle word
  assert.match(svc, /n\.slot >= nodeSlots\(n\.kind, \{ x: n\.x, y: n\.y, climate, region, confirmed, jungle: fact\?\.jungle === true \}\)\) return \{ error: 'bad-node' \}/);
  assert.match(svc, /!regionOnPixel\(region, n\.x, n\.y\)\) return \{ error: 'prof-pixel' \}/);
  // PIN MOVED (AUDIT TESA II J5): a tree's call with the witnesses' jungle word
  for (const call of [/tree\(\{ x: n\.x, y: n\.y, day, slot: n\.slot, climate, region, confirmed, jungle: fact\?\.jungle === true \}\)/, /herbPatch\(\{ x: n\.x, y: n\.y, day, slot: n\.slot, climate, region, confirmed,/, /boulder\(\{ x: n\.x, y: n\.y, day, slot: n\.slot, climate, region, confirmed \}\)/]) {
    assert.match(svc, call);
  }
  // every province ore is a tier the veins weigh (drawFromTable's weights reach 6)
  const ores = Object.values(PROVINCE_GROUND).map((g) => g.ore).filter(Boolean);
  assert.ok(ores.length === 6 && ores.every((k) => tierOf(k) >= 4 && tierOf(k) <= 6));
});
