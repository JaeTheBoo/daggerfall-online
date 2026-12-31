// Mining's four perks (src/net/miningPerks.js): an Ore Prospector's square and dungeon stand twice as many ore veins, every
// one another miner sees among them; an Ore Surveyor's veins are rare ores twice as often; a Gem Surveyor's gems are
// Flawless and Perfect twice as often. The page stands what the service counts, in the Bay and past it. A Gem Prospector's
// veins are test/net/gemlaw.test.js's and test/scenes/gemhost.test.js's. And, for everyone: the Overworld's marks of
// Mining's nearest nodes, a Keen Eye pick's compass, and a dungeon vein at its wall's foot.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { standService, T0 } from '../accountDb.mjs';
import { fakeJudge, judgeBound } from '../fakeJudge.mjs';
import {
  createGatherHost, GROUP_REFRESH_MS, OW_ONE_EACH, GROUP_MAX, groupLabel, MARK_WALK_M, NODE_MARK_M, NODE_MARK_MAX,
} from '../../src/scenes/gatherHost.js';
import { splitOverworldMarks, marksNode, nodesShown, groupCount } from '../overworldMarks.mjs';
import { mineKind, mineNodeName } from '../../src/scenes/mineHost.js';
import { GATHERING_TOOL } from '../../src/characters/gatheringSlots.js';
import { equipItem, unequipItem } from '../../src/systems/equip.js';
import { createForagingItem, setForagingHost } from '../../src/systems/foraging/foragingInstall.js';
import { CLIMATES, LOCATION_TYPES } from '../../src/formats/mapsFile.js';
import { CLIMATES as C, regionOfTheatre } from '../../src/formats/mapsTables.js';
import {
  veins, vein, veinSlots, nodeCount, boulders, nodeKey, dveinKey, utcDayOfMs, UNCONFIRMED_VEIN_TIER, dungeonVein, dungeonVeins,
  dungeonVeinCount, DUNGEON_GEM, DUNGEON_VEINS_MAX,
} from '../../src/net/nodeLaw.js';
import { HEIGHTMAP_DIMENSION, TERRAIN_SIZE } from '../../src/world/terrain/terrainSampler.js';
import { nodeMarkCss } from '../../src/ui/nodeMarks.js';
import { minerPerks, ORE_PROSPECTOR, GEM_PROSPECTOR, ORE_SURVEYOR, GEM_SURVEYOR } from '../../src/net/miningPerks.js';
import { specOk, specOf, SPECIALISATIONS, minedMaterial, xpForRank } from '../../src/net/professionLaw.js';
import { GEM_QUALITIES, gemFinds, gradeOdds } from '../../src/net/gemVeins.js';
import { gemHarvestGoods } from '../../server-account/src/gemHarvest.js';
import { AMBER_TREE, GEM_VEIN } from '../../src/net/gemNodes.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { oreMapTip } from '../../src/ui/oreMapTip.js';
import { regionalDraws } from '../../src/net/regionalNodes.js';
import { createProfBook } from '../../src/net/profBook.js';
import { MINING_SURVEYOR_LINE, miningGroundLine } from '../../src/ui/professions/profPages.js';
import { hostStations, openProfession } from '../craftStation.mjs';
import { setJewelPart } from '../../server-account/src/jewelParts.js';

const read = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const tick = () => new Promise((r) => setImmediate(r));
const NOON_MS = (20500 * 86_400 + 43_200) * 1000;
const DAY = utcDayOfMs(NOON_MS);
const MARCH = 21;   // Anticlere, a March of the Bay: a lesser home of Mithril, Platinum and Moonstone
const SKYRIM = regionOfTheatre(3);
/** A Mountain square of the Bay, and one past it. */
const SQUARES = Object.freeze([
  Object.freeze({ where: 'in the Bay', x: 405, y: 150, region: MARCH }),
  Object.freeze({ where: 'past the Bay', x: 1900, y: -600, region: SKYRIM }),
]);
const WILD = Object.freeze({ inside: false, insideDungeon: false, insideCastle: false, locationType: LOCATION_TYPES.None, inLocationRect: false,
  hour: 12, climate: CLIMATES.Mountain, region: MARCH, enemiesNear: false, carriedWeight: 0, maxEncumbrance: 100, swimming: false, exteriorWater: 'None' });

/** A pixel of `climate` and `region` on flat ground: a rock piece by every vein and boulder the law stands. */
function pixelEntry(px, py, climate, region) {
  const samples = new Float32Array(HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION).fill(0.5);
  const rocks = veins({ x: px, y: py, day: DAY, climate, region, confirmed: true }).map((v) => [v.u * TERRAIN_SIZE - 2, 0, v.v * TERRAIN_SIZE + 4, v.u * TERRAIN_SIZE + 2, 6, v.v * TERRAIN_SIZE + 8]);
  for (const b of boulders({ x: px, y: py, day: DAY, climate, region, confirmed: true })) rocks.push([b.u * TERRAIN_SIZE - 1.5, -1, b.v * TERRAIN_SIZE + 1, b.u * TERRAIN_SIZE + 1.5, 4, b.v * TERRAIN_SIZE + 4]);
  return { px, py, samples, tilemap: new Uint8Array(128 * 128).fill(2), locationRect: null, batches: [], rocks };
}

/** The real gathering host with the real mine kind over stood pixels - one, or `grid` x `grid` about it, laid out east and
 *  south of the first as the streamer lays them; the track's choices `S.specs`, live; `miner` the character who looks. */
async function stage({ climate = CLIMATES.Mountain, px = 405, py = 150, grid = 1, region = MARCH, specs = { 50: null, 100: null }, miner = { items: [] } } = {}) {
  const S = { now: NOON_MS, specs };
  const book = {
    state: { open: true, today: {}, caps: { stores: 5000 } },
    stale: () => false, refresh: async () => ({ ok: true }), pixel: () => ({ state: 'none' }), askPixels: async () => [], pump: () => {},
    dungeon: () => null, askDungeon: async () => false, held: () => 0, taken: () => false, counting: () => false,
    track: (prof) => ({ rank: 100, specs: prof === 'mining' ? S.specs : { 50: null, 100: null } }), harvest: () => new Promise(() => {}),   // Mining's choices alone
  };
  const renderer = { createBillboardBatch: () => ({}), destroyBatch: () => {}, moveBillboardBatch: () => true };
  const built = new Map();
  for (let j = 0; j < grid; j++) for (let i = 0; i < grid; i++) built.set(`${px + i},${py + j}`, pixelEntry(px + i, py + j, climate, region));
  S.host = createGatherHost({
    book, kinds: [mineKind({ book })],
    hud: { setPrompt: () => {}, setMeter: () => {}, toast: () => {}, banner: () => {}, setChip: () => {}, frame: () => {}, dispose: () => {} },
    renderer, getTexture: async () => ({ recordCount: 999 }), uploadRecord: () => {}, billboardSize: () => ({ w: 0.3, h: 0.3 }), flatBatchAabb: () => [0, 0, 0, 0, 0, 0],
    built: () => built, pixelTranslation: (x, y, out) => { out[0] = (x - px) * TERRAIN_SIZE; out[1] = 0; out[2] = (py - y) * TERRAIN_SIZE; return out; },
    pixelInfo: () => ({ climate, region }), nowMs: () => S.now,
    eye: () => ({ pos: [0, 1.6, 0], dir: [0, 0, 1] }), view: () => ({ yaw: 0, pitch: 0 }), feet: () => [0, 0, 0], entity: () => miner,
    keyLabel: () => 'E', input: () => ({ held: false, attack: false, choice: false }), active: () => true, activeDungeon: () => false,
  });
  setForagingHost({ world: () => WILD, monthValue: () => 5, entity: () => null, startQuest: () => true, professionsOpen: () => true, keyLabel: () => 'E', professionUse: () => false });
  for (const e of built.values()) S.host.onBuilt(e);
  await tick(); await tick();
  S.veins = () => S.host.nodesOf(px, py).filter((n) => n.what === 'vein');
  S.later = () => { S.now += GROUP_REFRESH_MS + 1; };
  S.done = () => { S.host.dispose(); setForagingHost(null); };
  return S;
}

// ─── THE CHOICES ──────────────────────────────────────────────────────

test("the four perks: an ore perk and a gem perk at each rank, on the ids that hold the choices made before them", () => {
  const cards = (rank) => SPECIALISATIONS.mining[rank].map(({ id, name, text }) => [id, name, text]);
  assert.deepEqual(cards(50), [
    ['deep-delver', 'Ore Prospector', 'You find ore veins twice as often, on the land and in dungeons.'],
    ['prospector', 'Gem Prospector', 'You find gem veins twice as often, on the land and in dungeons.'],
  ]);
  assert.deepEqual(cards(100), [
    ['stonebreaker', 'Ore Surveyor', 'Ore veins on the land are rare ores twice as often.'],
    ['motherlode-sense', 'Gem Surveyor', 'Gem veins give you Flawless and Perfect gems twice as often.'],
  ]);
  for (const [rank, id] of [[50, ORE_PROSPECTOR], [50, GEM_PROSPECTOR], [100, ORE_SURVEYOR], [100, GEM_SURVEYOR]]) assert.equal(specOk('mining', rank, id), true, id);
});

test('what each choice gives a miner, and that none gives nothing', () => {
  const none = { moreOre: false, moreGems: false, rareOres: false, bestGemShare: 0 };
  assert.deepEqual([minerPerks(null), minerPerks(undefined), minerPerks({ 50: null, 100: null })], [none, none, none]);
  assert.deepEqual(minerPerks({ 50: ORE_PROSPECTOR, 100: ORE_SURVEYOR }), { ...none, moreOre: true, rareOres: true });
  assert.deepEqual(minerPerks({ 50: GEM_PROSPECTOR, 100: GEM_SURVEYOR }), { ...none, moreGems: true, bestGemShare: 1 });
  assert.deepEqual(minerPerks({ 50: ORE_SURVEYOR, 100: ORE_PROSPECTOR }), none, "a choice counts at its own rank alone");
});

// ─── THE ORE PROSPECTOR ───────────────────────────────────────────────

for (const { where, x, y, region } of SQUARES)
  test(`an Ore Prospector's square ${where} holds twice as many ore veins, every one another miner sees among them, and as many boulders`, () => {
    const square = { x, y, day: DAY, climate: C.Mountain, region };
    for (const confirmed of [true, false]) {
      const [plain, prospected] = [false, true].map((prospector) => veins({ ...square, confirmed, prospector }));
      assert.ok(plain.length > 0);
      assert.equal(prospected.length, 2 * plain.length);
      assert.deepEqual(prospected.slice(0, plain.length), plain);
      assert.equal(new Set(prospected.map(({ u, v }) => `${u}|${v}`)).size, prospected.length, 'each at a place of its own');
      assert.equal(vein({ ...square, confirmed, prospector: true, slot: prospected.length }), null, 'and no more');
      assert.deepEqual(boulders({ ...square, confirmed, prospector: true }), boulders({ ...square, confirmed }));
      if (!confirmed) assert.ok(prospected.every(({ tier }) => tier <= UNCONFIRMED_VEIN_TIER), 'none past Silver on ground nobody read');
    }
  });

test("an Ore Prospector's dungeon holds twice as many veins, every one another miner sees among them", () => {
  const most = new Set();
  for (let dungeon = 1; dungeon <= 200; dungeon++) {
    const place = { dungeon, day: DAY, climate: C.Mountain, confirmed: dungeon % 2 === 0 };
    const [plain, prospected] = [false, true].map((prospector) => dungeonVeins({ ...place, prospector }));
    assert.equal(dungeonVeinCount(dungeon, DAY, true), 2 * dungeonVeinCount(dungeon, DAY));
    assert.deepEqual([prospected.length, prospected.slice(0, plain.length)], [2 * plain.length, plain]);
    assert.equal(dungeonVein({ ...place, prospector: true, slot: prospected.length }), null);
    most.add(prospected.length);
  }
  assert.equal(Math.max(...most), 2 * DUNGEON_VEINS_MAX);
});

test("the page stands an Ore Prospector's veins, on a square as soon as the perk is chosen and in a dungeon", async () => {
  const S = await stage();
  try {
    const materials = (prospector) => veins({ x: 405, y: 150, day: DAY, climate: CLIMATES.Mountain, region: MARCH, confirmed: true, prospector }).map((v) => v.material);
    assert.deepEqual(S.veins().map((v) => v.material), materials(false));
    S.host.tick(0.016);   // the frame reads the choices the pixels stand under
    S.specs = { 50: ORE_PROSPECTOR, 100: null };
    S.host.tick(0.016);
    await tick(); await tick();
    assert.deepEqual(S.veins().map((v) => v.material), materials(true));
    S.specs = { 50: GEM_PROSPECTOR, 100: null };
    S.host.tick(0.016);
    await tick(); await tick();
    assert.deepEqual(S.veins().map((v) => v.material), materials(false), "a Gem Prospector's ore veins are anyone's");
  } finally { S.done(); }
  const dungeon = 4242;
  const standing = (/** @type {string | null} */ perk) => mineKind({ book: {} }).dungeonNodesOf(
    /** @type {any} */ ({ dungeon, day: DAY, info: { climate: C.Mountain }, confirmed: true, specs: () => ({ 50: perk, 100: null }), wall: () => [1, 2, 3] })).length;
  assert.deepEqual([standing(null), standing(GEM_PROSPECTOR), standing(ORE_PROSPECTOR)], [dungeonVeinCount(dungeon, DAY), dungeonVeinCount(dungeon, DAY), 2 * dungeonVeinCount(dungeon, DAY)]);
});

/** The service on `ground`, which its judge reads (none with `ground` null), and two miners of rank 100: `chooser` with the
 *  perks `specs`, `other` with none. `body(rig)` runs with the clock at four in the morning of T0's day. */
async function withMiners({ ground, specs, dungeons = undefined }, body) {
  const realNow = Date.now;
  const now = utcDay(T0) * 86_400 + 4 * 3600;
  Date.now = () => now * 1000;
  try {
    const service = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', DEVELOPER_HANDLES: 'Mac,Sab', ...(ground ? judgeBound(fakeJudge(ground, { dungeons })) : {}) });
    await setJewelPart(service.env.DB, 'gemVeins', 'off', now, 'Admin');   // an ore vein holds gems only while gem veins are shut
    const chooser = await service.seated('Mac'), other = await service.seated('Sab');
    const track = service.env.DB._raw.prepare(`INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, 'mining', ?, ?, ?, ?)`);
    track.run(chooser.id, chooser.character, xpForRank(100), specs[50] ?? null, specs[100] ?? null, now);
    track.run(other.id, other.character, xpForRank(100), null, null, now);
    let asked = 0;
    const mine = (miner, node, { climate = C.Mountain, region = MARCH } = {}) => service.call('/v1/prof/harvest',
      { character: miner.character, node, kind: 'ore', climate, region, act: { glints: 3, clean: true }, at: now - 2, rid: `ore-${String(++asked).padStart(6, '0')}` }, miner.secret);
    await body({ mine, chooser, other, day: utcDay(now) });
  } finally { Date.now = realNow; }
}

for (const { where, x, y, region } of SQUARES)
  test(`the service gives an Ore Prospector the veins ${where} that no other miner finds, on the land and in a dungeon`, () =>
    withMiners({ ground: { climate: C.Mountain, region, jungle: false }, specs: { 50: ORE_PROSPECTOR } }, async ({ mine, chooser, other, day }) => {
      const square = { climate: C.Mountain, region, confirmed: true };
      const slot = veinSlots(square);
      const own = nodeKey({ kind: 'vein', x, y, day, slot });
      assert.deepEqual((await mine(other, own, square)).body, { error: 'bad-node' });
      const mined = await mine(chooser, own, square);
      assert.equal(mined.status, 200, JSON.stringify(mined.body));
      assert.equal(mined.body.material, vein({ x, y, day, slot, ...square, prospector: true })?.material);
      assert.deepEqual((await mine(chooser, nodeKey({ kind: 'vein', x, y, day, slot: 2 * slot }), square)).body, { error: 'bad-node' }, 'twice as many, and no more');
      const dungeon = 4242;
      const deep = dveinKey({ dungeon, day, slot: dungeonVeinCount(dungeon, day) });
      assert.deepEqual((await mine(other, deep, square)).body, { error: 'bad-node' });
      const found = await mine(chooser, deep, square);
      assert.equal(found.status, 200, JSON.stringify(found.body));
    }));

// ─── THE ORE SURVEYOR ─────────────────────────────────────────────────────

/** Every vein a Mountain pixel of `region` stands over 60 days and 40 pixels, as `p` says the ground. */
const veinsOver = (region, p) => {
  const out = [];
  for (let d = 0; d < 60; d++) for (let x = 300; x < 340; x++) out.push(...veins({ x, y: 150, day: 20_300 + d, climate: C.Mountain, region, ...p }));
  return out;
};

test('an Ore Surveyor\'s law: on read ground their own veins roll each rare ore at twice its chance, the rest of the draw unmoved; on unread ground their word adds nothing', () => {
  const WAYREST = 23;
  for (const draw of regionalDraws('vein', C.Mountain, WAYREST)) {
    const surveyed = regionalDraws('vein', C.Mountain, WAYREST, true).find((d) => d.material === draw.material);
    assert.equal(surveyed.chance, 2 * draw.chance, draw.material);
  }
  const everyone = veinsOver(WAYREST, { confirmed: true });
  const theirs = veinsOver(WAYREST, { confirmed: true, surveyed: true });
  const share = (list) => list.filter((v) => v.regional).length / list.length;
  const ratio = share(theirs) / share(everyone);
  assert.ok(ratio > 1.6 && ratio < 2.1, `an Ore Surveyor's rare veins ${ratio.toFixed(2)} times everyone's`);
  theirs.forEach((v, i) => {
    if (!v.regional) assert.deepEqual(v, everyone[i], 'a vein that finds no rare ore is everyone\'s');
    if (everyone[i].regional) assert.equal(v.regional, true, 'a rare vein of everyone\'s is rare for them');
  });
  assert.deepEqual(veinsOver(MARCH, { confirmed: false, surveyed: true }), veinsOver(MARCH, { confirmed: false }), 'unread ground: the same capped draw');
  // nor a province's richness: unread Skyrim stands the Mountain's twelve for an Ore Surveyor too
  assert.equal(vein({ x: 1900, y: -600, day: 20500, slot: nodeCount(C.Mountain, 'vein'), climate: C.Mountain, region: regionOfTheatre(3), confirmed: false, surveyed: true }), null);
});

test('the page stands an Ore Surveyor\'s veins as the service rolls them, as soon as the perk is chosen', async () => {
  const S = await stage();
  try {
    const law = (surveyed) => veins({ x: 405, y: 150, day: DAY, climate: CLIMATES.Mountain, region: MARCH, confirmed: true, surveyed }).map((v) => v.material);
    assert.deepEqual(S.veins().map((v) => v.material), law(false).slice(0, S.veins().length));
    const before = S.veins().map((v) => v.material);
    S.host.tick(0.016);   // the frame reads the choices the pixels stand under
    S.specs = { 50: null, 100: ORE_SURVEYOR };
    S.host.tick(0.016);
    await tick(); await tick();
    const after = S.veins().map((v) => v.material);
    assert.deepEqual(after, law(true).slice(0, after.length));
    assert.notDeepEqual(after, before, 'this pixel\'s day holds a rare vein for an Ore Surveyor alone');
  } finally { S.done(); }
});

test('the service: a vein that is a common ore for anyone is a rare one for an Ore Surveyor on ground the judge read, and both find gems; on unread ground and in a dungeon their veins are anyone\'s', async (t) => {
  const day = utcDay(T0);
  const ground = { climate: C.Mountain, region: MARCH };
  let found = null;
  for (let x = 300; x < 900 && !found; x++) {
    const square = { x, y: 200, day, ...ground };
    const everyone = veins({ ...square, confirmed: true });
    const surveyed = veins({ ...square, confirmed: true, surveyed: true });
    const slot = surveyed.findIndex((v, i) => v.regional && !everyone[i].regional);
    if (slot >= 0) found = { key: nodeKey({ kind: 'vein', x, y: 200, day, slot }), rare: surveyed[slot], plain: everyone[slot], capped: veins({ ...square, confirmed: false })[slot] };
  }
  assert.ok(found, 'a vein rare for an Ore Surveyor alone on a read Mountain pixel');
  // the service's dice at their lowest: every strike on the glint finds its gem where a gem may be found
  const real = globalThis.crypto.getRandomValues.bind(globalThis.crypto);
  t.mock.method(globalThis.crypto, 'getRandomValues', (b) => (b.byteLength === 4 ? b.fill(0) : real(b)));
  await withMiners({ ground: { ...ground, jungle: false }, specs: { 100: ORE_SURVEYOR } }, async ({ mine, chooser, other }) => {
    const [theirs, anyones] = [await mine(chooser, found.key), await mine(other, found.key)];
    assert.deepEqual([theirs.status, theirs.body.material], [200, found.rare.material], JSON.stringify(theirs.body));
    assert.deepEqual([anyones.status, anyones.body.material], [200, found.plain.material], JSON.stringify(anyones.body));
    assert.ok(theirs.body.gem && anyones.body.gem, 'a gem for each on read ground');
  });
  await withMiners({ ground: null, specs: { 100: ORE_SURVEYOR } }, async ({ mine, chooser }) => {
    const unread = await mine(chooser, found.key);
    assert.deepEqual([unread.status, unread.body.material, unread.body.gem], [200, found.capped.material, undefined], JSON.stringify(unread.body));
    assert.ok(minedMaterial(unread.body.material).tier <= UNCONFIRMED_VEIN_TIER);
    const deep = await mine(chooser, dveinKey({ dungeon: 4242, day, slot: 0 }));
    assert.deepEqual([deep.status, deep.body.material, deep.body.gem], [200, dungeonVein({ dungeon: 4242, day, slot: 0, climate: C.Mountain })?.material, DUNGEON_GEM], JSON.stringify(deep.body));
  });
});

test('the ore card names the ground alone, whatever the miner\'s perk', () => {
  const WAYREST = 23;
  assert.deepEqual(oreMapTip(/** @type {any} */ ({ climate: C.Mountain, region: WAYREST, surveyed: true })), oreMapTip({ climate: C.Mountain, region: WAYREST }));
  assert.match(read('src/scenes/world.js'), /const oreMapAt = \(px, py\) => oreMapTip\(\{ climate: maps\.getClimateIndex\(px, py\), region: maps\.getRegionIndexAt\(px, py\), tables: profBook\?\.regional\.tablesNow\(\) \}\);/);
});

// ─── THE GEM SURVEYOR ─────────────────────────────────────────────────

test("a Gem Surveyor's odds: Flawless and Perfect twice what they are at every quality and rank, beside a tool's Gem Quality, and the low gems as they were", () => {
  const { bestGemShare } = minerPerks({ 50: null, 100: GEM_SURVEYOR });
  for (const quality of GEM_QUALITIES) for (const rank of [25, 60, 100]) {
    const [plain, raised, both] = [0, bestGemShare, bestGemShare + 0.25].map((share) => gradeOdds(quality, rank, share));
    const best = (odds) => (odds[3] + odds[4]) / odds.reduce((sum, chance) => sum + chance, 0);
    assert.ok(Math.abs(best(raised) - 2 * best(plain)) < 1e-9, `${quality.id} at ${rank}`);
    assert.ok(Math.abs(best(both) - 2.25 * best(plain)) < 1e-9, 'a quarter more from the pick');
  }
  const dice = () => 0.4;
  const [plain, raised] = [0, bestGemShare].map((qualityShare) => gemFinds({ kind: 'ruby', vein: GEM_QUALITIES[2], rank: 100, qualityShare }, dice));
  assert.deepEqual([raised.extra, raised.extraQty], [plain.extra, plain.extraQty]);
});

test("a gem vein's harvest reads the Gem Surveyor's share, and an Amber Tree's does not", () => {
  const quality = GEM_QUALITIES[2], rank = 100;
  // a roll that lands just under the best two grades for anyone, and on them once their odds are twice as great
  const odds = gradeOdds(quality, rank);
  const unit = (odds[0] + odds[1] + odds[2]) / odds.reduce((sum, chance) => sum + chance, 0) - 0.01;
  const goods = (kind, gem, bestGemShare) => gemHarvestGoods({ kind }, /** @type {any} */ ({ gem, quality }), { rank, march: false, tideMult: 1, bestGemShare }, () => unit);
  assert.deepEqual([goods(GEM_VEIN, 'ruby', 0).material, goods(GEM_VEIN, 'ruby', 1).material], ['gem:ruby', 'gem:flawless-ruby']);
  assert.deepEqual([goods(AMBER_TREE, 'amber', 0).gem, goods(AMBER_TREE, 'amber', 1).gem], ['gem:amber', 'gem:amber']);
});

// ─── EVERY MINER'S ────────────────────────────────────────────────────

test("the Mining page tells an Ore Surveyor their rare ores come twice as often, under the ground line, and nobody else", () => {
  assert.equal(MINING_SURVEYOR_LINE, 'As a {name}, you find rare ores twice as often in your veins.');
  const said = (perk) => {
    hostStations({ ranks: { mining: 100 }, specs: { mining: { 50: null, 100: perk } } });
    const page = openProfession('mining');
    try {
      return page.nodes('.px-note').map((note) => note.textContent);
    } finally {
      page.close();
    }
  };
  const line = MINING_SURVEYOR_LINE.replace('{name}', specOf('mining', 100, ORE_SURVEYOR).name);
  const asSurveyor = said(ORE_SURVEYOR);
  assert.equal(asSurveyor[asSurveyor.indexOf(miningGroundLine()) + 1], line);
  for (const perk of [null, GEM_SURVEYOR]) assert.ok(!said(perk).includes(line));
});

test('a change of perk come due is the book\'s at once, as the service stands it', async () => {
  let t = 1_000_000_000;
  const at = Math.floor(t / 1000) + 3600;
  const door = { account: () => 'acct-1', harvest: async () => ({ ok: true, data: { node: 'vein:1:1:1:0', kind: 'ore', material: 'metal:iron', qty: 2, xp: 0, today: 1,
    track: { profession: 'mining', xp: xpForRank(100), rank: 100, specs: { 50: null, 100: ORE_SURVEYOR }, respec: { rank: 100, to: GEM_SURVEYOR, at } },
    store: { material: 'metal:iron', own: 2, bought: 0 } } }) };
  const mem = new Map();
  const book = createProfBook({ door, storage: { getItem: (k) => mem.get(k) ?? null, setItem: (k, v) => mem.set(k, String(v)) }, character: () => 'char-1', now: () => t, sleep: () => Promise.resolve() });
  const r = await book.harvest({ node: 'vein:1:1:1:0', kind: 'ore', climate: 226, region: 21, act: {}, at: Math.floor(t / 1000) });
  assert.equal(r.ok, true);
  assert.equal(book.track('mining').specs[100], ORE_SURVEYOR, 'its week not out: the Ore Surveyor still');
  assert.ok(book.track('mining').respec, 'the change said as coming');
  t = at * 1000 - 1;
  assert.equal(book.track('mining').specs[100], ORE_SURVEYOR, 'a millisecond short');
  t = at * 1000;
  assert.equal(book.track('mining').specs[100], GEM_SURVEYOR, 'its hour: the change stands, as the service\'s specsAt says');
  assert.equal(book.track('mining').respec, null, 'and is no longer coming');
  assert.equal(book.track('mining').specs[50], null, 'the other rank\'s choice untouched');
});

test('every dungeon vein stands at its wall\'s foot, on the floor and 0.75 m out', () => {
  const d = read('src/scenes/dungeonContext.js');
  assert.match(d, /const PROF_VEIN_WALL_M = 12, PROF_VEIN_OFF_M = 0\.75, PROF_VEIN_CHEST_M = 0\.9, PROF_VEIN_UP_M = 0;/);
  assert.match(d, /const d = Math\.max\(0, hit\.dist - PROF_VEIN_OFF_M\);/);
  assert.match(d, /const foot = \[at\[0\], at\[1\] - down \+ PROF_VEIN_UP_M, at\[2\]\];/);
  // a wall nearer the marker than the offset stood the vein on the marker, as near the wall - the next
  // bearing, and that foot only where none of the four markers' stands one clear (a vein never lost to the rule)
  assert.match(d, /if \(hit\.dist < PROF_VEIN_OFF_M\) \{ close \?\?= foot; continue; \}\n\s*return foot;\n\s*\}\n\s*\}\n\s*return close;/);
});

// ─── THE OVERWORLD ────────────────────────────────────────────────────

test("a Keen Eye pick's compass reaches over the square's border and past sixteen marks, and another pick's does not", async () => {
  const KEEN_M = 150;
  const pick = { ...createForagingItem(GATHERING_TOOL.PickAxe), rarity: 'magic', affixes: [{ id: 'keenEye', value: KEEN_M }], currentCondition: 50 };
  const miner = { items: [pick] };
  const GRID = 5, reach = NODE_MARK_M + KEEN_M;
  const S = await stage({ grid: GRID, region: SKYRIM, specs: { 50: ORE_PROSPECTOR, 100: null }, miner });
  try {
    const nodes = [];
    for (let j = 0; j < GRID; j++) for (let i = 0; i < GRID; i++) {
      for (const n of S.host.nodesOf(405 + i, 150 + j)) nodes.push({ key: n.key, x: n.local[0] + i * TERRAIN_SIZE, z: n.local[2] - j * TERRAIN_SIZE, west: n.local[0] });
    }
    const markedFrom = (x, z) => S.host.marks([x, 0, z]).map((mark) => mark.key);
    /** Within the pick's reach of a node by its square's west border, and farther from the square than a plain walk. */
    const OUT_M = MARK_WALK_M + 1;
    const overBorder = nodes.filter((n) => n.west + OUT_M <= reach);
    assert.ok(overBorder.length > 0, 'a node by its west border');
    const inReach = (x, z) => nodes.filter((n) => Math.hypot(n.x - x, n.z - z) <= reach).length;
    const crowd = nodes.reduce((best, n) => (inReach(n.x, n.z) > inReach(best.x, best.z) ? n : best));
    assert.ok(inReach(crowd.x, crowd.z) > NODE_MARK_MAX, 'more than sixteen in the reach of one place');

    const seen = () => ({
      border: overBorder.filter((n) => markedFrom(n.x - n.west - OUT_M, n.z).includes(n.key)).length,
      crowd: markedFrom(crowd.x, crowd.z).length,
    });
    const plain = seen();
    assert.equal(plain.border, 0);
    assert.ok(plain.crowd <= NODE_MARK_MAX);
    equipItem(miner, pick);
    assert.deepEqual(seen(), { border: overBorder.length, crowd: Math.min(32, inReach(crowd.x, crowd.z)) });
    unequipItem(miner, pick);
    assert.deepEqual(seen(), plain);
  } finally { S.done(); }
});

test('the Overworld names Mining\'s nearest four veins and boulders on their own, for everyone, by their menu\'s name ("Silver Vein"), nearest first, in Mining\'s glyph and colour; the rest in Mining\'s count - whatever the miner\'s perk', async () => {
  const S = await stage();
  try {
    const mine = S.host.nodesOf(405, 150);
    const boulder = mine.find((n) => n.what === 'boulder');
    assert.ok(S.veins().length >= 4 && boulder, 'the Mountain\'s veins and boulders stood');
    assert.ok(mine.length > OW_ONE_EACH, 'more than four on the pixel');
    const feet = [boulder.local[0], 0, boulder.local[2]];   // a boulder the nearest node
    const away = (n) => Math.hypot(n.local[0] - feet[0], n.local[2] - feet[2]);
    const nearest = [...mine].sort((a, b) => away(a) - away(b)).slice(0, OW_ONE_EACH);
    const anyone = S.host.overworldGroups(feet);
    const { singles, groups } = splitOverworldMarks(anyone);
    assert.deepEqual(singles.map((x) => x.label).sort(), nearest.map(mineNodeName).sort(), 'the nearest four, each named as its menu names it');
    assert.ok(singles.some((x) => / Vein$/.test(x.label)) && singles.some((x) => x.label === 'Boulder'));
    assert.deepEqual(groups.map((x) => x.label), [groupLabel('mining', mine.length - OW_ONE_EACH)], 'the rest in Mining\'s count');
    assert.ok(singles.every((x) => x.kind === 'gather mining' && x.color === nodeMarkCss('mining')), 'Mining\'s glyph and colour, as its group\'s');
    assert.ok(singles.every((x, i) => i === 0 || x.dist >= singles[i - 1].dist), 'nearest first');
    for (const mark of singles) {
      const node = mine.find((n) => marksNode(mark, n));
      assert.ok(node && mark.at[0] === node.local[0] && mark.at[2] === node.local[2], 'over its own node');
    }
    S.specs = { 50: GEM_PROSPECTOR, 100: GEM_SURVEYOR };
    S.later();
    assert.deepEqual(S.host.overworldGroups(feet).map((x) => x.key), anyone.map((x) => x.key), 'the same with the gem perks');
  } finally { S.done(); }
  assert.equal(OW_ONE_EACH, 4);
});

test('the Overworld over many pixels: Mining\'s nearest four nodes stand alone, and every other still counts in its pixel\'s group - none lost', async () => {
  const S = await stage({ grid: 5 });
  try {
    const heart = [2.5 * TERRAIN_SIZE, 0, -1.5 * TERRAIN_SIZE];
    const marks = S.host.overworldGroups(heart);
    const { singles, groups } = splitOverworldMarks(marks);
    assert.equal(singles.length, OW_ONE_EACH, 'four singles where more stand');
    assert.equal(groups.length, GROUP_MAX, 'and the nearest twelve groups');
    for (const group of groups) {
      const [px, py] = /^gather:(\d+),(\d+):mining$/.exec(group.key).slice(1).map(Number);
      assert.equal(nodesShown(marks, S.host.nodesOf(px, py), px, py, 'mining'), S.host.nodesOf(px, py).length, `${group.key}: its group and its singles are every node it stands`);
    }
    assert.ok(groups.some((group) => groupCount(group) > 3), 'a far pixel\'s group still holds its veins (a Mountain\'s boulders are three)');
  } finally { S.done(); }
});
