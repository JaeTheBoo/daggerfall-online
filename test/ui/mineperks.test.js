// MINE-PERKS (bible/06-Systems/Professions-Arc.md 43) - the players' feature-feedback thread "Mining perks need buff",
// handed over as screenshots: the Prospector's compass was "only a 50m difference" from everyone's 150 m ("Maybe change
// this to where on the overhead travel it shows all the individual veins in the area?"); the Deep Delver's +50% was "kinda
// meh" when a dungeon's veins "like to spawn halfway in the wall so its hard to see not to mention actually finding one in
// the labyrinths"; the Motherlode Sense's twenty minutes more "doesn't do anything" ("Make it mark the motherlode spots
// with a waypoint on the travel map"); and the Stonebreaker "probably should be something completely different, maybe
// being able to 'self witness' high end nodes so that they spawn with just you around?".
//
// The Prospector's veins on the compass from 500 m; every vein and boulder its own mark on the Overworld, for everyone;
// the Deep Delver's x2 and every vein of the dungeon on the compass, and every dungeon vein stood at its wall's foot; the day's Motherlodes on a Sense's
// maps; the Stonebreaker made the Surveyor, whose own veins find the rare ores twice as often.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { standService, T0 } from '../accountDb.mjs';
import { fakeJudge, judgeBound } from '../fakeJudge.mjs';
import { createGatherHost, GROUP_REFRESH_MS, NODE_MARK_M, NODE_MARK_MAX, MARK_WALK_M, OW_ONE_EACH, GROUP_MAX, groupLabel } from '../../src/scenes/gatherHost.js';
import { splitOverworldMarks, marksNode, nodesShown, groupCount } from '../overworldMarks.mjs';
import { mineKind, mineNodeName, MINE_MARKS, PROSPECT_M, PROSPECT_DEEP_M, PROSPECT_REACH, DEEP_DELVER_M } from '../../src/scenes/mineHost.js';
import { setForagingHost } from '../../src/systems/foraging/foragingInstall.js';
import { CLIMATES, LOCATION_TYPES } from '../../src/formats/mapsFile.js';
import { CLIMATES as C, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { veins, vein, nodeCount, boulders, nodeKey, dveinKey, utcDayOfMs, UNCONFIRMED_VEIN_TIER, dungeonVein, DUNGEON_GEM } from '../../src/net/nodeLaw.js';
import { HEIGHTMAP_DIMENSION, TERRAIN_SIZE } from '../../src/world/terrain/terrainSampler.js';
import { nodeMarkCss, MOTHERLODE_MARK_CSS } from '../../src/ui/nodeMarks.js';
import { SURVEYOR, specOk, specOf, SPECIALISATIONS, DEEP_DELVER_MULT, minedMaterial, xpForRank } from '../../src/net/professionLaw.js';
import { veinYield } from '../../src/net/nodeLaw.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { oreMapTip } from '../../src/ui/oreMapTip.js';
import { regionalDraws } from '../../src/net/regionalNodes.js';
import { lodeMapMarks, lodeLabel, lodeLegendText, LODE_RING_CSS, LODE_FILL_CSS, LODE_COMPASS_CSS, LODE_DOT_RGB, LODE_LEGEND_TEXT } from '../../src/ui/lodeMapMark.js';
import { PARCHMENT_RGB } from '../../src/ui/ink/inkMap.js';
import { SERPENT_RING_MAP_CSS } from '../../src/ui/serpentMapMark.js';
import { createProfBook } from '../../src/net/profBook.js';
import { MINING_SURVEYOR_LINE, miningGroundLine } from '../../src/ui/professions/profPages.js';
import { hostStations, openProfession } from '../craftStation.mjs';
import { readBountyMarks, BOUNTY_RING_R } from '../../src/ui/bounty/bountyMapMark.js';
import { createMotherlodeBook } from '../../src/net/motherlodeBook.js';
import { motherlodeKey } from '../../src/net/motherlodeLaw.js';
import { setJewelPart } from '../../server-account/src/jewelParts.js';

const read = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const tick = () => new Promise((r) => setImmediate(r));
const NOON_MS = (20500 * 86_400 + 43_200) * 1000;
const DAY = utcDayOfMs(NOON_MS);
const MARCH = 21;   // Anticlere, a March of the Bay: a lesser home of Mithril, Platinum and Moonstone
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
 *  south of the first as the streamer lays them; the track's choices `S.specs`, live. */
async function stage({ climate = CLIMATES.Mountain, px = 405, py = 150, grid = 1, region = MARCH } = {}) {
  const S = { now: NOON_MS, specs: { 50: null, 100: null } };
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
    eye: () => ({ pos: [0, 1.6, 0], dir: [0, 0, 1] }), view: () => ({ yaw: 0, pitch: 0 }), feet: () => [0, 0, 0], entity: () => ({ items: [] }),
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

// ─── THE CHOICES' WORDS ───────────────────────────────────────────────

test('MINE-PERKS the four choices say what they now do; the Surveyor stands on the Stonebreaker\'s id, so a track that chose it keeps it (mutants: the id moved)', () => {
  assert.equal(SURVEYOR, 'stonebreaker', 'the rows that chose the Stonebreaker hold this id');
  assert.deepEqual(SPECIALISATIONS.mining[50].map((s) => s.id), ['prospector', 'deep-delver']);
  assert.deepEqual(SPECIALISATIONS.mining[100].map((s) => [s.id, s.name]), [['motherlode-sense', 'Motherlode Sense'], ['stonebreaker', 'Surveyor']]);
  assert.equal(specOk('mining', 100, SURVEYOR), true);
  assert.match(specOf('mining', 50, 'prospector').text, /within 500 m .*, and you find gem veins twice as often\.$/);
  assert.doesNotMatch(specOf('mining', 50, 'prospector').text, /Overworld/, 'every node is named on the Overworld for everyone');
  assert.match(specOf('mining', 50, 'deep-delver').text, /yield double, and every vein in the dungeon is marked on the compass/);
  assert.match(specOf('mining', 100, 'motherlode-sense').text, /marked on your map from the day's start/);
  assert.match(specOf('mining', 100, SURVEYOR).text, /Rare ores turn up twice as often in your veins\. Quarrying yields Cut Stone directly/);
});

// ─── THE PROSPECTOR ───────────────────────────────────────────────────

test('MINE-PERKS the Prospector: surface veins on the compass from 500 m (everyone\'s 150), a dungeon\'s from PROF2\'s 200 - the Deep Delver\'s whole dungeon is the other choice\'s (mutants: the reach 200; a dungeon\'s 500)', () => {
  assert.equal(PROSPECT_M, 500);
  assert.equal(PROSPECT_DEEP_M, 200);
  assert.equal(NODE_MARK_M, 150);
  const kind = mineKind({ book: { taken: () => false, counting: () => false } });
  const specs = (s50) => () => ({ 50: s50, 100: null });
  assert.equal(kind.mark({ key: 'v', what: 'vein' }, { specs: specs('prospector') }).reach, PROSPECT_M);
  assert.equal(kind.mark({ key: 'd', what: 'dvein' }, { specs: specs('prospector') }).reach, PROSPECT_DEEP_M);
  assert.equal(kind.mark({ key: 'v', what: 'vein' }, { specs: specs(null) }).reach, undefined, 'everyone\'s: NODE_MARK_M');
  assert.equal(kind.mark({ key: 'b', what: 'boulder' }, { specs: specs('prospector') }).reach, undefined, 'a boulder never');
});

test('AUDIT MINE-PERKS the Prospector\'s walk and count: the stood pixels within 500 m walked and up to 32 marked - for a Prospector alone; everyone else\'s walk 256 m and sixteen (mutants: the walk unread; the count unread; the reach for anyone)', async () => {
  assert.equal(MARK_WALK_M, 256);
  assert.equal(NODE_MARK_MAX, 16);
  assert.deepEqual({ ...PROSPECT_REACH }, { walk: PROSPECT_M, max: 32 });
  const kind = mineKind({ book: { taken: () => false, counting: () => false } });
  assert.equal(kind.markReach({ specs: () => ({ 50: 'prospector', 100: null }) }), PROSPECT_REACH);
  assert.equal(kind.markReach({ specs: () => ({ 50: 'deep-delver', 100: null }) }), null);
  // 5 x 5 of Skyrim's Mountain pixels, three times as rich in veins: the standpoint over the middle one with the most veins within 500 m - more than sixteen, and
  // some on pixels whose ground is farther than the 256 m walk
  const S = await stage({ grid: 5, region: regionOfTheatre(3) });
  try {
    const all = [];
    for (let j = 0; j < 5; j++) for (let i = 0; i < 5; i++) {
      for (const n of S.host.nodesOf(405 + i, 150 + j)) if (n.what === 'vein') all.push({ key: n.key, x: n.local[0] + i * TERRAIN_SIZE, z: n.local[2] - j * TERRAIN_SIZE, i, j });
    }
    const rectD = (i, j, f) => Math.hypot(Math.max(i * TERRAIN_SIZE - f[0], 0, f[0] - (i + 1) * TERRAIN_SIZE), Math.max(-j * TERRAIN_SIZE - f[2], 0, f[2] - (-j + 1) * TERRAIN_SIZE));
    let feet = null, veinsNear = [];
    for (let a = 0; a <= 16; a++) for (let b = 0; b <= 16; b++) {
      const f = new Float32Array([2 * TERRAIN_SIZE + (a * TERRAIN_SIZE) / 16, 0, -2 * TERRAIN_SIZE + (b * TERRAIN_SIZE) / 16]);
      const near = all.filter((v) => Math.hypot(v.x - f[0], v.z - f[2]) <= PROSPECT_M).map((v) => ({ ...v, far: rectD(v.i, v.j, f) > MARK_WALK_M }));
      if (near.length > veinsNear.length) { feet = f; veinsNear = near; }
    }
    assert.ok(veinsNear.length > NODE_MARK_MAX, `more than sixteen veins within 500 m (${veinsNear.length})`);
    const plain = S.host.marks(feet);
    assert.ok(plain.length <= NODE_MARK_MAX && plain.every((m) => m.d <= NODE_MARK_M), 'everyone: sixteen at most, 150 m');
    S.specs = { 50: 'prospector', 100: null };
    const pro = S.host.marks(feet);
    const vs = pro.filter((m) => m.reach === PROSPECT_M);
    assert.equal(vs.length, Math.min(veinsNear.length, PROSPECT_REACH.max - pro.filter((m) => m.reach !== PROSPECT_M).length), 'every vein within 500 m, room kept');
    assert.ok(vs.length > NODE_MARK_MAX, 'past sixteen');
    // from the middle pixel's heart every neighbour's ground is 409 m off - past the 256 m walk - and its veins within
    // 500 m are the Prospector's all the same
    const heart = new Float32Array([2.5 * TERRAIN_SIZE, 0, -1.5 * TERRAIN_SIZE]);
    const far = all.filter((v) => Math.hypot(v.x - heart[0], v.z - heart[2]) <= PROSPECT_M && rectD(v.i, v.j, heart) > MARK_WALK_M);
    assert.ok(far.length > 0, 'a neighbour\'s vein within 500 m of the heart');
    const fromHeart = new Set(S.host.marks(heart).map((m) => m.key));
    assert.ok(far.every((v) => fromHeart.has(v.key)), 'each marked - its pixel walked');
  } finally { S.done(); }
});

// ─── THE OVERWORLD ────────────────────────────────────────────────────

test('the Overworld names Mining\'s nearest four veins and boulders on their own, for everyone, by their menu\'s name ("Silver Vein"), nearest first, in Mining\'s glyph and colour; the rest in Mining\'s count - a Prospector\'s the same as anyone\'s (mutants: the veins alone; the Prospector\'s alone; the singles never asked)', async () => {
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
    S.specs = { 50: 'prospector', 100: null };
    S.later();
    assert.deepEqual(S.host.overworldGroups(feet).map((x) => x.key), anyone.map((x) => x.key), 'a Prospector\'s Overworld is anyone\'s');
  } finally { S.done(); }
  assert.equal(OW_ONE_EACH, 4);
});

test('the Overworld over many pixels: Mining\'s nearest four nodes stand alone, and every other still counts in its pixel\'s group - none lost (mutants: the overflow dropped; the cap unread)', async () => {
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

// ─── THE DEEP DELVER ──────────────────────────────────────────────────

test('MINE-PERKS the Deep Delver: a dungeon vein x2 (x1.5 was "meh"), and on the compass from anywhere in the dungeon - a surface vein not (mutants: x1.5; the reach a vein\'s; every vein given it)', () => {
  assert.equal(DEEP_DELVER_MULT, 2);
  assert.equal(veinYield({ roll: 3, deep: true, deepDelver: true }, 0.9), 6);
  assert.equal(veinYield({ roll: 3, deepDelver: true }, 0.9), 3, 'the surface\'s veins its own');
  assert.ok(DEEP_DELVER_M >= 2000, 'past any dungeon\'s reach');
  const kind = mineKind({ book: { taken: () => false, counting: () => false } });
  const dd = () => ({ 50: 'deep-delver', 100: null });
  assert.equal(kind.mark({ key: 'd', what: 'dvein' }, { specs: dd }).reach, DEEP_DELVER_M);
  assert.equal(kind.mark({ key: 'd', what: 'dvein' }, { specs: dd }).w, MINE_MARKS.dvein.w, 'its glow a dungeon vein\'s');
  assert.equal(kind.mark({ key: 'v', what: 'vein' }, { specs: dd }).reach, undefined, 'a surface vein: everyone\'s reach');
  assert.equal(kind.mark({ key: 'd', what: 'dvein' }, { specs: () => ({ 50: null, 100: null }) }).reach, undefined);
});

test('MINE-PERKS every dungeon vein stands at its wall\'s foot - on the floor, 0.75 m out - never a third of a metre off the face and half a metre up, where its flats went into the wall (mutants: the old offsets)', () => {
  const d = read('src/scenes/dungeonContext.js');
  assert.match(d, /const PROF_VEIN_WALL_M = 12, PROF_VEIN_OFF_M = 0\.75, PROF_VEIN_CHEST_M = 0\.9, PROF_VEIN_UP_M = 0;/);
  assert.match(d, /const d = Math\.max\(0, hit\.dist - PROF_VEIN_OFF_M\);/);
  assert.match(d, /const foot = \[at\[0\], at\[1\] - down \+ PROF_VEIN_UP_M, at\[2\]\];/);
  // AUDIT MINE-PERKS: a wall nearer the marker than the offset stood the vein on the marker, as near the wall - the next
  // bearing, and that foot only where none of the four markers' stands one clear (a vein never lost to the rule)
  assert.match(d, /if \(hit\.dist < PROF_VEIN_OFF_M\) \{ close \?\?= foot; continue; \}\n\s*return foot;\n\s*\}\n\s*\}\n\s*return close;/);
});

// ─── THE SURVEYOR ─────────────────────────────────────────────────────

/** Every vein a Mountain pixel of `region` stands over 60 days and 40 pixels, as `p` says the ground. */
const veinsOver = (region, p) => {
  const out = [];
  for (let d = 0; d < 60; d++) for (let x = 300; x < 340; x++) out.push(...veins({ x, y: 150, day: 20_300 + d, climate: C.Mountain, region, ...p }));
  return out;
};

test('MINE-PERKS the Surveyor\'s law: on read ground their own veins roll each rare ore at twice its chance, the rest of the draw unmoved; on unread ground their word adds nothing (mutants: surveyed unread; the chance not doubled; their unread ground rich)', () => {
  const WAYREST = 23;
  for (const draw of regionalDraws('vein', C.Mountain, WAYREST)) {
    const surveyed = regionalDraws('vein', C.Mountain, WAYREST, true).find((d) => d.material === draw.material);
    assert.equal(surveyed.chance, 2 * draw.chance, draw.material);
  }
  const everyone = veinsOver(WAYREST, { confirmed: true });
  const theirs = veinsOver(WAYREST, { confirmed: true, surveyed: true });
  const share = (list) => list.filter((v) => v.regional).length / list.length;
  const ratio = share(theirs) / share(everyone);
  assert.ok(ratio > 1.6 && ratio < 2.1, `a Surveyor's rare veins ${ratio.toFixed(2)} times everyone's`);
  theirs.forEach((v, i) => {
    if (!v.regional) assert.deepEqual(v, everyone[i], 'a vein that finds no rare ore is everyone\'s');
    if (everyone[i].regional) assert.equal(v.regional, true, 'a rare vein of everyone\'s is rare for them');
  });
  assert.deepEqual(veinsOver(MARCH, { confirmed: false, surveyed: true }), veinsOver(MARCH, { confirmed: false }), 'unread ground: the same capped draw');
  // nor a province's richness: unread Skyrim stands the Mountain's twelve for a Surveyor too
  assert.equal(vein({ x: 1900, y: -600, day: 20500, slot: nodeCount(C.Mountain, 'vein'), climate: C.Mountain, region: regionOfTheatre(3), confirmed: false, surveyed: true }), null);
});

test('MINE-PERKS the Surveyor\'s stand: the client stands their veins as the service rolls them - and a choice made mid-session stands the pixel again (mutants: the spec unread at the stand; the restand key without Mining\'s)', async () => {
  const S = await stage();
  try {
    const law = (surveyed) => veins({ x: 405, y: 150, day: DAY, climate: CLIMATES.Mountain, region: MARCH, confirmed: true, surveyed }).map((v) => v.material);
    assert.deepEqual(S.veins().map((v) => v.material), law(false).slice(0, S.veins().length));
    const before = S.veins().map((v) => v.material);
    S.host.tick(0.016);   // the frame reads the choices the pixels stand under
    S.specs = { 50: null, 100: SURVEYOR };
    S.host.tick(0.016);
    await tick(); await tick();
    const after = S.veins().map((v) => v.material);
    assert.deepEqual(after, law(true).slice(0, after.length), 'stood again, the rare ores twice as often');
    assert.notDeepEqual(after, before, 'this pixel\'s day holds a rare vein for a Surveyor alone');
  } finally { S.done(); }
});

test('MINE-PERKS the Surveyor at the service: on ground the judge read, a vein that is Iron for anyone is a rare ore for a Surveyor, and both find gems; on unread ground their vein is anyone\'s, capped and with no gem (mutants: surveyed never passed; passed for anyone)', async (t) => {
  const realNow = Date.now;
  const now = utcDay(T0) * 86_400 + 4 * 3600;
  Date.now = () => now * 1000;
  try {
    /** The service with a Surveyor (Mac) and a miner of no choice (Sab), both Mining 100, a judge bound when `judge`. */
    const standMiners = async (judge) => {
      const service = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', DEVELOPER_HANDLES: 'Mac,Sab', ...(judge ? judgeBound(judge) : {}) });
      await setJewelPart(service.env.DB, 'gemVeins', 'off', now, 'Admin');   // an ore vein holds gems only while gem veins are shut
      const raw = service.env.DB._raw;
      const miners = { mac: await service.seated('Mac'), sab: await service.seated('Sab') };
      const track = raw.prepare(`INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, 'mining', ?, NULL, ?, ?)`);
      track.run(miners.mac.id, miners.mac.character, xpForRank(100), SURVEYOR, now);
      track.run(miners.sab.id, miners.sab.character, xpForRank(100), null, now);
      return { service, ...miners };
    };
    const day = utcDay(now);
    let found = null;
    for (let x = 300; x < 900 && !found; x++) {
      const everyone = veins({ x, y: 200, day, climate: C.Mountain, region: MARCH, confirmed: true });
      const slot = veins({ x, y: 200, day, climate: C.Mountain, region: MARCH, confirmed: true, surveyed: true }).findIndex((v, i) => v.regional && !everyone[i].regional);
      if (slot >= 0) found = { x, slot, rare: veins({ x, y: 200, day, climate: C.Mountain, region: MARCH, confirmed: true, surveyed: true })[slot], plain: everyone[slot], capped: veins({ x, y: 200, day, climate: C.Mountain, region: MARCH, confirmed: false })[slot] };
    }
    assert.ok(found, 'a vein rare for a Surveyor alone on a read Mountain pixel');
    let { service: s, mac, sab } = await standMiners(fakeJudge({ climate: C.Mountain, region: MARCH, jungle: false }));
    const ask = (who, rid, slot = found.slot) => s.call('/v1/prof/harvest', {
      character: who.character, node: nodeKey({ kind: 'vein', x: found.x, y: 200, day, slot }), kind: 'ore',
      climate: C.Mountain, region: MARCH, act: { glints: 3, clean: true }, at: now - 2, rid,
    }, who.secret);
    // the service's dice at their lowest: every strike on the glint finds its gem where a gem may be found
    const real = globalThis.crypto.getRandomValues.bind(globalThis.crypto);
    t.mock.method(globalThis.crypto, 'getRandomValues', (b) => (b.byteLength === 4 ? b.fill(0) : real(b)));
    const r = await ask(mac, 'ore-000001');
    assert.equal(r.status, 200, JSON.stringify(r.body));
    assert.equal(r.body.material, found.rare.material, 'the Surveyor\'s: the rare ore');
    assert.ok(r.body.gem, 'a gem on read ground');
    const o = await ask(sab, 'ore-000002');
    assert.equal(o.status, 200, JSON.stringify(o.body));
    assert.equal(o.body.material, found.plain.material, 'anyone else\'s: the base table\'s');
    assert.ok(o.body.gem, 'a gem for anyone on read ground');
    ({ service: s, mac, sab } = await standMiners(null));
    const u = await ask(mac, 'ore-000003');
    assert.equal(u.status, 200, JSON.stringify(u.body));
    assert.equal(u.body.material, found.capped.material, 'unread ground: the Surveyor\'s vein is held to Silver too');
    assert.ok(minedMaterial(u.body.material).tier <= UNCONFIRMED_VEIN_TIER);
    assert.equal(u.body.gem, undefined, 'and no gem on ground nobody read');
    // AUDIT MINE-PERKS: and never a dungeon's - its id the client's word: a Surveyor's strike in a dungeon nobody vouched
    // for is anyone's there. PIN MOVED (DEEP-OPEN, Professions-Arc.md section 53; the owner: "FULL ORE TABLE", witnesses
    // "only for the climate claim"): anyone's there is the deep table's whole draw now - it was Silver and no gem - and its
    // Diamond, no climate's claim, on the dice; the account's four such veins a day the bound
    const dv = await s.call('/v1/prof/harvest', { character: mac.character, node: dveinKey({ dungeon: 4242, day, slot: 0 }), kind: 'ore', climate: C.Mountain, region: MARCH, act: { glints: 3, clean: true }, at: now - 2, rid: 'ore-000004' }, mac.secret);
    assert.equal(dv.status, 200, JSON.stringify(dv.body));
    assert.equal(dv.body.material, dungeonVein({ dungeon: 4242, day, slot: 0, climate: C.Mountain }).material, 'a deep vein on anyone\'s word: the whole table\'s, the Surveyor\'s word adding nothing');
    assert.equal(dv.body.gem, DUNGEON_GEM, 'the dungeon\'s Diamond, the dice at their lowest');
  } finally { Date.now = realNow; }
  const svc = read('server-account/src/professions.js');
  assert.match(svc, /const surveyed = n\.kind === 'vein' && specs\[100\] === SURVEYOR;/);
  assert.match(svc, /gem = veinGem\(\{ kind: n\.kind, climate, glints: s\.glints, confirmed, prospector: specs\[50\] === 'prospector' \}, \(\) => dice\(rand\)\);/);
});

test('MINE-PERKS the Surveyor\'s ore card is everyone\'s: the card takes the ground alone, and the world host hands it the climate and region (mutants: a word of the choice on the card; the host reads the track)', () => {
  const WAYREST = 23;
  assert.deepEqual(oreMapTip({ climate: C.Mountain, region: WAYREST, surveyed: true }), oreMapTip({ climate: C.Mountain, region: WAYREST }));
  const w = read('src/scenes/world.js');
  assert.match(w, /const oreMapAt = \(px, py\) => oreMapTip\(\{ climate: maps\.getClimateIndex\(px, py\), region: maps\.getRegionIndexAt\(px, py\), tables: profBook\?\.regional\.tablesNow\(\) \}\);/);
  assert.doesNotMatch(w, /SURVEYOR/);
});

test('AUDIT MINE-PERKS a change of mind come due is the book\'s at once - the service stands a track under its paid change once its week is out, and the client stood the old choice\'s veins until the next read (mutants: the change never applied; applied before its hour)', async () => {
  let t = 1_000_000_000;
  const at = Math.floor(t / 1000) + 3600;
  const door = { account: () => 'acct-1', harvest: async () => ({ ok: true, data: { node: 'vein:1:1:1:0', kind: 'ore', material: 'metal:iron', qty: 2, xp: 0, today: 1,
    track: { profession: 'mining', xp: xpForRank(100), rank: 100, specs: { 50: null, 100: SURVEYOR }, respec: { rank: 100, to: 'motherlode-sense', at } },
    store: { material: 'metal:iron', own: 2, bought: 0 } } }) };
  const mem = new Map();
  const book = createProfBook({ door, storage: { getItem: (k) => mem.get(k) ?? null, setItem: (k, v) => mem.set(k, String(v)) }, character: () => 'char-1', now: () => t, sleep: () => Promise.resolve() });
  const r = await book.harvest({ node: 'vein:1:1:1:0', kind: 'ore', climate: 226, region: 21, act: {}, at: Math.floor(t / 1000) });
  assert.equal(r.ok, true);
  assert.equal(book.track('mining').specs[100], SURVEYOR, 'its week not out: the Surveyor still');
  assert.ok(book.track('mining').respec, 'the change said as coming');
  t = at * 1000 - 1;
  assert.equal(book.track('mining').specs[100], SURVEYOR, 'a millisecond short');
  t = at * 1000;
  assert.equal(book.track('mining').specs[100], 'motherlode-sense', 'its hour: the change stands, as the service\'s specsAt says');
  assert.equal(book.track('mining').respec, null, 'and is no longer coming');
  assert.equal(book.track('mining').specs[50], null, 'the other rank\'s choice untouched');
});

test('AUDIT MINE-PERKS the Mining page tells a Surveyor their rare ores come twice as often, under the ground line - theirs alone, the choice named by its card (mutants: said to anyone; never said)', () => {
  assert.equal(MINING_SURVEYOR_LINE, 'As a {name}, you find rare ores twice as often in your veins.');
  const src = read('src/ui/professions/profPages.js');
  assert.match(src, /const miningSurveyorLine = \(\) => t\('prof\.page\.how\.miningSurveyor', MINING_SURVEYOR_LINE, \{ name: specOf\('mining', 100, SURVEYOR\)\?\.name \?\? '' \}\);/);
  const said = (perk) => {
    hostStations({ ranks: { mining: 100 }, specs: { mining: { 50: null, 100: perk } } });
    const page = openProfession('mining');
    try {
      return page.nodes('.px-note').map((note) => note.textContent);
    } finally {
      page.close();
    }
  };
  const line = MINING_SURVEYOR_LINE.replace('{name}', 'Surveyor');
  const asSurveyor = said(SURVEYOR);
  assert.equal(asSurveyor[asSurveyor.indexOf(miningGroundLine()) + 1], line);
  assert.ok(!said(null).includes(line), 'nobody else is told');
});

// ─── THE MOTHERLODE SENSE ─────────────────────────────────────────────

const DAY0 = Math.floor(T0 / 86400);
const lode = (k, over = {}) => ({ k, key: motherlodeKey(DAY0, k), x: 300 + k, y: 120, climate: 226, region: 21, material: 'ore:ebony', opensAt: DAY0 * 86400 + k * 28800 + 3600, closesAt: DAY0 * 86400 + k * 28800 + 3600 + 7200, struck: 0, ...over });
function bookRig({ lodes = [lode(0), lode(1), lode(2)], found = null } = {}) {
  let nowS = DAY0 * 86400 + 60;
  const door = { motherlodes: async () => ({ ok: true, data: { day: Math.floor(nowS / 86400), lodes: lodes.map((l) => ({ ...l })), found } }) };
  const b = createMotherlodeBook({ door, character: () => 'char-1', me: () => 'acct-1', nowS: () => nowS, nowMs: () => 1_000_000, oreName: () => 'Ebony', rand: () => 0 });
  return { b, at: (s) => { nowS = s; } };
}

test('MINE-PERKS a Sense\'s map holds every one of the day\'s Motherlodes from the day\'s start - none spent, none gone, none after the day\'s find (mutants: only the warned; a spent one kept; a gone one kept; a finder shown them)', async () => {
  const r = bookRig({ lodes: [lode(0), lode(1, { struck: 20 }), lode(2)] });
  r.b.tick(); await tick();
  assert.deepEqual(r.b.sensedAll().map((l) => l.k), [0, 2], 'from the day\'s start, hours ahead of any warning - the spent one not');
  assert.deepEqual(r.b.markedAll(), [], 'the compass\'s are the warned (LODE-MARK)');
  const l0 = r.b.state.lodes[0];
  r.at(l0.opensAt + 5); r.b.tick();
  assert.deepEqual(r.b.sensedAll().map((l) => l.k), [0, 2], 'risen');
  r.at(l0.closesAt); r.b.tick();
  assert.deepEqual(r.b.sensedAll().map((l) => l.k), [2], 'gone');
  const out = [];
  assert.equal(r.b.sensedAll(out), out, 'into the caller\'s own list');
  const f = bookRig({ found: 'found-key' });
  f.b.tick(); await tick();
  assert.deepEqual(f.b.sensedAll(), [], 'a finder: none');
});

test('MINE-PERKS the maps\' Motherlode marks: the bounty\'s circle on its pixel, its ore and its hour while it is to rise - read by the bounty\'s reader; no clock, no hour (mutants: the hour once risen; off its pixel)', () => {
  const nowS = 1_000_000;
  const clock = (s) => `@${s}`;
  const m = lodeMapMarks([{ x: 300, y: 120, material: 'ore:ebony', opensAt: nowS + 600 }, { x: 10, y: 20, material: 'ore:adamantium', opensAt: nowS - 5 }, null, { x: 1.5, y: 2 }], nowS, { oreName: (k) => k.slice(4), clock });
  assert.deepEqual(m, [
    { cx: 300.5, cy: 120.5, r: BOUNTY_RING_R, label: `ebony Motherlode, @${nowS + 600}` },
    { cx: 10.5, cy: 20.5, r: BOUNTY_RING_R, label: 'adamantium Motherlode' },
  ]);
  assert.deepEqual(readBountyMarks(() => m, { width: 1000, height: 500 }, LODE_LEGEND_TEXT).map((x) => x.label), m.map((x) => x.label), 'the bounty\'s reader takes them whole');
  assert.deepEqual(lodeMapMarks([{ x: 1, y: 2, material: 'ore:ebony', opensAt: nowS + 600 }], nowS, { oreName: (k) => k.slice(4) }).map((x) => x.label), ['ebony Motherlode'], 'no clock: no hour');
  assert.equal(lodeLabel({ material: 'ore:ebony', opensAt: nowS + 1 }, nowS, { oreName: () => 'Ebony', clock }), `Ebony Motherlode, @${nowS + 1}`, 'the Overworld\'s words are the maps\'');
  assert.equal(lodeLegendText(), LODE_LEGEND_TEXT, 'English through the text core, byte for byte');
});

/** WCAG's contrast ratio of two sRGB triples. */
const contrast = (a, b) => {
  const lum = (c) => { const [r, g, bl] = c.map((v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * bl; };
  const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p);
  return (x + 0.05) / (y + 0.05);
};
const hexRgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));

test('AUDIT MINE-PERKS the held map\'s Motherlode is read: its ink 4.5 : 1 on the parchment its label rides (the compass\'s aqua stood 1.2 : 1), and apart from the serpent\'s sea-green ring; the classic page and the Overworld keep the compass\'s aqua (mutants: the aqua back on the parchment)', () => {
  assert.ok(contrast(hexRgb(LODE_RING_CSS), [...PARCHMENT_RGB]) >= 4.5, `ink ${contrast(hexRgb(LODE_RING_CSS), [...PARCHMENT_RGB]).toFixed(2)} : 1`);
  assert.ok(contrast(hexRgb(MOTHERLODE_MARK_CSS), [...PARCHMENT_RGB]) < 1.5, 'the aqua was not');
  const [a, b] = [hexRgb(LODE_RING_CSS), hexRgb(SERPENT_RING_MAP_CSS)];
  assert.ok(Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]) > 100, 'apart from the serpent\'s');
  assert.match(LODE_FILL_CSS, /^rgba\(14, 107, 94, 0\.16\)$/, 'its wash its own hue');
  assert.equal(LODE_COMPASS_CSS, MOTHERLODE_MARK_CSS);
  assert.deepEqual([...LODE_DOT_RGB], [0, 229, 200], 'the classic page draws no words: the bright aqua over its land');
});

test('AUDIT MINE-PERKS a Motherlode\'s hour is said on THIS machine\'s clock with its weekday where it is not today (a bare "13:00" read as past across the date line), and a Sense\'s Motherlodes stand on the Overworld too, held at the edge with their distance (mutants: the relay\'s clock; the hour bare; the Overworld unwired; shown without the Sense)', () => {
  const w = read('src/scenes/world.js');
  assert.match(w, /const lodeWords = \{ oreName: \(m\) => materialLabel\(m\)\.replace\(\/ Ore\$\/, ''\), clock: \(s\) => localWhenText\(s \* 1000 - _sharedOffsetMs, Date\.now\(\)\) \};/);
  assert.match(w, /const lodeSense = \(\) => !!motherlodeBook && profBook\?\.state\.open === true && profBook\.track\('mining'\)\.specs\?\.\[100\] === 'motherlode-sense';/);
  assert.match(w, /if \(!lodeSense\(\)\) return \[\];\n\s*return lodeMapMarks\(motherlodeBook\.sensedAll\(_lodesSensed\), Math\.floor\(\(Date\.now\(\) \+ _sharedOffsetMs\) \/ 1000\), lodeWords\);/);
  // PIN MOVED (HOST-SPLIT 1, 2026-10-15): the Overworld's marks left world.js for scenes/travelViewMarks.js
  const tvm = read('src/scenes/travelViewMarks.js');
  assert.match(tvm, /if \(lodeSense\(\)\) \{\n\s*const nowS = [^\n]*\n\s*for \(const l of motherlodeBook\.sensedAll\(_lodesSensed\)\) \{/);
  assert.match(tvm, /marks\.push\(\{ key: `lode:\$\{l\.key\}`, at: tvSceneKept\(h, x, z, TV_PLACE_LIFT\), label: lodeLabel\(l, nowS, lodeWords\), sub: farDistanceText\(km\), kind: 'gather mining', color: LODE_COMPASS_CSS, edge: true \}\);/);
  assert.match(tvm, /for \(const k of \[\.\.\._tvLodeHold\.keys\(\)\]\) if \(!keep\.has\(k\)\) _tvLodeHold\.delete\(k\);/);
});

test('MINE-PERKS every map reads them: the held map (its poll, its sheet, its legend), the classic region page (its texels and its repaint), the ink, and the world host\'s dep - a Sense\'s alone (mutants: any unwired; shown without the Sense)', () => {
  const h = read('src/ui/heldMap.js');
  assert.match(h, /const lodes = readBountyMarksIn\(this\.deps\.lodes, sheet, LODE_LEGEND_TEXT\);/);   // PIN MOVED (BAY-LEFT-MAPS): over the sheet's box (heldMap.js _marksBox) - a Motherlode past the Bay is drawn
  assert.match(h, /if \(mKey !== this\._lodesKey\) \{ this\._lodesKey = mKey; this\._lodes = lodes; gateMoved = true; this\._dirty = true; \}/);
  assert.match(h, /lodes: this\._lodes,   \/\/ MINE-PERKS/);
  assert.match(h, /if \(this\._lodes\.length\) \{   \/\/ MINE-PERKS: and a Motherlode's teal circle\n\s*const dot = el\('span', 'hmlegdot'\);\n\s*dot\.style\.background = LODE_RING_CSS;\n\s*leg\.append\(dot, el\('span', 'hmlegtext', lodeLegendText\(\)\)\);/);
  assert.match(h, /&& !this\._vendor && !this\._lodes\.length\)/);
  const t = read('src/ui/travel/travelMapWindow.js');
  assert.match(t, /const lodes = readBountyMarks\(this\.deps\.lodes, \{ width: MAP_WIDTH, height: MAP_HEIGHT \}, LODE_LEGEND_TEXT\);\n\s*this\._lodesKey = bountyMarksKey\(lodes\);\n\s*if \(lodes\.length\) \{\n\s*const lodePx = packRGBA\(LODE_DOT_RGB\[0\], LODE_DOT_RGB\[1\], LODE_DOT_RGB\[2\], 255\);\n\s*for \(const \[x, y\] of bountyRingTexels\(lodes, originX, originY, width, height\)\) plot\(x, y, lodePx\);/);
  assert.match(t, /&& bountyMarksKey\(readBountyMarks\(this\.deps\.lodes, \{ width: MAP_WIDTH, height: MAP_HEIGHT \}, LODE_LEGEND_TEXT\)\) === \(this\._lodesKey \?\? ''\)/);
  assert.match(read('src/ui/ink/inkMap.js'), /for \(const b of opts\.lodes \?\? \[\]\) if \(visible\(b\.cx, b\.cy, b\.r \+ 2\)\) paintBountyRing\(ctx, view, b, pulse, LODE_INK\);/);
  const w = read('src/scenes/world.js');
  assert.match(w, /lodes: \(\) => lodeMapMarksNow\(\),/);
});
