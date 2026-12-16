// CYRODIIL'S TIERS WITHOUT PVP: the province's four tiers round the Imperial City (cyrodiilZone.js's mask), their foes the open sea's
// four times on health and half its blows, times their share, in packs four times as many (wildZone.js setTierHere, applyWildFoe),
// their loot their share richer, their elite halls and the seal on the province's other dungeons, their Greater Giants,
// the fee of a fast journey into a tier, and their fog and red line on the world map - online alone. No player may
// attack another there: the open zone's flag stays the sea's. Driven on Cyrodiil itself, past the Bay, and on small masks.
import '../../modsOff.js';
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { buildWildMask, fillEnclosed, wildInside, wildRingAt, ringOfCell, maskWorld, setWildMask } from '../../../src/systems/wild/wildMask.js';
import { setTierHere, tierRing, tierGround, applyWildFoe, wildHere, WILD_RINGS, WILD_FOE_HEALTH_MULT, WILD_FOE_DAMAGE_MULT, CYRODIIL_FOE_DAMAGE_MULT, TIER_GROUND } from '../../../src/systems/wild/wildZone.js';
import { cyrodiilMask, inCyrodiil, tiersCentre } from '../../../src/systems/wild/cyrodiilZone.js';
import { cyrodiilJourney, cyrodiilTierName, cyrodiilTravelFee, cyrodiilFoeHealthTimes, cyrodiilFoeBlowTimes, CYRODIIL_TRAVEL_FEES, CYRODIIL_TRAVEL_WAIT_MS, CYRODIIL_TIER_TEXT } from '../../../src/systems/wild/cyrodiilTiers.js';
import { wildHallPicks, wildHallMayStand, WILD_DUNGEONS_PER_RING, WILD_HALL_POOL_MAX } from '../../../src/systems/wild/wildDungeons.js';
import { wildGiantsAt, wildGiantRing, giantGroundBlocked, applyGreaterGiant, WILD_GIANT_COUNT, WILD_GIANT_HEALTH_MULT, WILD_GIANT_DAMAGE_MULT, GIANT_CLEAR_R, GREATER_GIANT_CALL_AT } from '../../../src/systems/wild/wildGiants.js';
import { giantLeashStep } from '../../../src/scenes/giantLeash.js';
import { createZoneHalls } from '../../../src/scenes/zoneHallsHost.js';
import { createCyrodiilTiers } from '../../../src/scenes/cyrodiilTiersHost.js';
import { setTamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { installLoreWorld, NO_ARENA2 } from '../../loreWorld.mjs';
import { CAPITALS, capitalPixel } from '../../../src/world/tamrielCapitals.js';
import { theatreAt } from '../../../src/world/worldWide/worldGrid.js';
import { CLIMATES, CYRODIIL_REGION } from '../../../src/formats/mapsTables.js';
import { spawnedHallMapId } from '../../../src/net/wire.js';
import { Collider } from '../../../src/player/collider.js';
import { trs } from '../../../src/world/mat4.js';
import { fogPixels, wildInk, paintWildZone, WILD_LINE } from '../../../src/ui/wild/wildMapInk.js';

const realSkip = NO_ARENA2;
const online = (on) => { if (on) globalThis.location = /** @type {any} */ ({ search: '?online' }); else delete globalThis.location; };
const rd = (path) => readFileSync(new URL(`../../../${path}`, import.meta.url), 'utf8');
afterEach(() => { online(false); setTamrielTrace(null); setTamrielFit(null); setWildMask(null); setTierHere(0); });


/** The Bay's WOODS alone - every read past it clamped to its edge, as WoodsFile is (TAMRIEL2's own stub, test/world/tamriel2.test.js). */
const MAP_W = 1000, MAP_H = 500;
class BayWoods {
  constructor() { this.heightMapBuffer = new Uint8Array(MAP_W * MAP_H).fill(3); }
  getHeightMapValue(x, y) { return this.heightMapBuffer[Math.max(0, Math.min(MAP_H - 1, y)) * MAP_W + Math.max(0, Math.min(MAP_W - 1, x))]; }
  getHeightMapValuesRange1Dim(x0, y0, dim) { const d = new Uint8Array(dim * dim); for (let y = 0; y < dim; y++) for (let x = 0; x < dim; x++) d[x + y * dim] = this.getHeightMapValue(x0 + x, y0 + y); return d; }
  getLargeMapData() { const d = []; for (let i = 0; i < 5; i++) d.push(new Uint8Array(5).fill(3)); return d; }
  getLargeHeightMapValuesRange(x0, y0, dim) {
    const side = dim * 3, dst = new Uint8Array(side * side);
    for (let y = 0; y < dim; y++) for (let x = 0; x < dim; x++) {
      const src = this.getLargeMapData(x0 + x, y0 - y);
      for (let iy = 1; iy < 4; iy++) for (let ix = 1; ix < 4; ix++) dst[(y * 3 + iy - 1) * side + (x * 3 + ix - 1)] = src[ix][4 - iy];
    }
    return dst;
  }
}

/** A stable scatter, 0..1. */
const hash = (x, y) => { let h = Math.imul(x, 0x27d4eb2d) ^ Math.imul(y, 0x165667b1); h = Math.imul(h ^ (h >>> 15), 0x85ebca6b); return ((h ^ (h >>> 13)) >>> 0) / 4294967296; };
/** A pixel of Cyrodiil's mask in tier `ring`, the first the scan meets. */
function pixelInTier(mask, ring) {
  const { x0, y0, x1, y1 } = mask.box;
  for (let cy = y0; cy <= y1; cy++)
    for (let cx = x0; cx <= x1; cx++)
      if (ringOfCell(mask, cx, cy) === ring) {
        const x = mask.ox + cx * mask.cell + 2, y = mask.oy + cy * mask.cell + 2;
        if (wildRingAt(x, y, mask) === ring) return { x, y };
      }
  return null;
}

test('THE TIERS ARE THE DEPTH: what a ground encloses is its own, so a lake in its middle is the heart\'s and the depth runs from the outer side alone; a bay open to the edge stays out, and a corner is no way out', () => {
  const ground = (x, y) => x >= 1 && x <= 19 && y >= 1 && y <= 19 && !(x >= 6 && x <= 14 && y >= 6 && y <= 14) && !(y === 3 && x <= 8);
  const mask = buildWildMask({ width: 21, height: 21, inZone: ground, nearPx: 1 });
  assert.equal(wildInside(mask, 10, 10), true, 'the lake is the ground\'s');
  assert.equal(ringOfCell(mask, 10, 10), 4, 'and its middle the Heart');
  assert.equal(ringOfCell(mask, 1, 10), 1, 'the edge the Borderlands');
  assert.equal(wildInside(mask, 4, 3), false, 'a bay open to the edge is the outside');
  const ring = new Uint8Array(81);
  for (let y = 1; y <= 7; y++) for (let x = 1; x <= 7; x++) ring[y * 9 + x] = x === 1 || x === 7 || y === 1 || y === 7 ? 1 : 0;
  ring[7 * 9 + 7] = 0;
  fillEnclosed(ring, 9, 9);
  assert.equal(ring[4 * 9 + 4], 1, 'a corner is no way out');
});

test('THE TIERS LIE ROUND A CENTRE: with one, the Heart is the cells nearest it against their depth, the edge the Borderlands, each tier its share (7, 5, 3 and 1 sixteenths); the depth stays the edge\'s; without one, the depth alone', () => {
  const ground = (x, y) => x >= 1 && x <= 38 && y >= 1 && y <= 38;
  const plain = buildWildMask({ width: 40, height: 40, inZone: ground, nearPx: 1 });
  const mask = buildWildMask({ width: 40, height: 40, inZone: ground, nearPx: 1, centre: { x: 10.5, y: 20.5 } });
  assert.equal(plain.rings, null, 'no centre: no centred rings');
  assert.deepEqual([...mask.depth], [...plain.depth], 'the depth is the edge\'s still (the giants\' leash reads it)');
  assert.equal(ringOfCell(mask, 10, 20), 4, 'the centre in the Heart');
  assert.equal(wildRingAt(10.5, 20.5, mask), 4, 'and its pixel');
  assert.equal(ringOfCell(mask, 37, 20), 1, 'the far edge the Borderlands');
  assert.equal(ringOfCell(mask, 10, 2), 1, 'and the edge straight north of the centre');
  assert.equal(ringOfCell(plain, 20, 20), 4, 'by depth alone the ground\'s middle is the Heart');
  assert.ok(ringOfCell(mask, 20, 20) < 4, 'round the centre it is not');
  const counts = [0, 0, 0, 0, 0];
  let heartX = 0;
  for (let y = 0; y < 40; y++) for (let x = 0; x < 40; x++) {
    const r = ringOfCell(mask, x, y);
    counts[r]++;
    if (r === 4) heartX += x + 0.5;
  }
  const n = 38 * 38, cut = (k) => Math.ceil((n * k) / 16);
  assert.deepEqual(counts.slice(1), [n - cut(9), cut(9) - cut(4), cut(4) - cut(1), cut(1)], 'each tier its share');
  assert.ok(heartX / counts[4] < 15, 'the Heart lies round the centre, west of the middle');
});

test('THE TIER FLAG IS NOT THE ZONE\'S: setTierHere sets the ring and the ground the foe pools read, held to the four, and never the open zone\'s flag, so no PvP law reads it', () => {
  setTierHere(2, TIER_GROUND.cyrodiil);
  assert.deepEqual([tierRing(), tierGround(), wildHere()], [2, 'cyrodiil', false], 'Cyrodiil: tier two, no PvP');
  setTierHere(3);
  assert.equal(tierGround(), 'sea', 'a ground unsaid: the sea\'s');
  setTierHere(9, TIER_GROUND.cyrodiil);
  assert.equal(tierRing(), WILD_RINGS, 'held to the four');
  setTierHere(0, TIER_GROUND.cyrodiil);
  assert.deepEqual([tierRing(), tierGround()], [0, null], 'off the tiers: nothing');
});

test('A TIER\'S FOE HAS FOUR TIMES ITS HEALTH AND TWICE ITS BLOWS, TIMES ITS SHARE: health x5 at the Borderlands to x8 in the Heart, blows x2.5 to x4, half the sea\'s; a puppet its blows alone; once', () => {
  assert.equal(WILD_FOE_HEALTH_MULT, 4, 'the sea\'s four times on health');
  assert.deepEqual([WILD_FOE_DAMAGE_MULT, CYRODIIL_FOE_DAMAGE_MULT], [4, 2], 'four times on the sea\'s blows, twice on the tiers\'');
  const foe = (health = 100) => ({ maxHealth: health, health, damageScale: 1 });
  const edge = foe(), heart = foe(), puppet = foe(), sea = foe();
  applyWildFoe(edge, { ring: 1, ground: TIER_GROUND.cyrodiil });
  applyWildFoe(heart, { ring: 4, ground: TIER_GROUND.cyrodiil });
  applyWildFoe(puppet, { own: false, ring: 2, ground: TIER_GROUND.cyrodiil });
  applyWildFoe(sea, { ring: 4, ground: TIER_GROUND.sea });
  assert.deepEqual([edge.maxHealth, edge.damageScale], [500, 2.5], 'the Borderlands: x5 health, x2.5 blows');
  assert.deepEqual([heart.maxHealth, heart.damageScale], [800, 4], 'the Heart: x8 health, x4 blows');
  assert.deepEqual([puppet.maxHealth, puppet.damageScale], [100, 3], 'a puppet: its owner\'s maximum, its own blows');
  assert.deepEqual([sea.maxHealth, sea.damageScale], [800, 8], 'the sea\'s Abyss: x8 on both');
  assert.deepEqual([1, 2, 3, 4].map(cyrodiilFoeHealthTimes), [5, 6, 7, 8], 'the tiers\' words say the same health');
  assert.deepEqual([1, 2, 3, 4].map(cyrodiilFoeBlowTimes), [2.5, 3, 3.5, 4], 'and the same blows');
  assert.equal(applyWildFoe(heart, { ring: 4, ground: TIER_GROUND.cyrodiil }), false, 'once');
});

test('A FAST JOURNEY INTO A TIER: free outside Cyrodiil and out of it; into a tier its fee, 2,500 at the edge to 15,000 in the Heart, one every ten minutes; too poor, refused and said', () => {
  const mask = buildWildMask({ width: 40, height: 40, ox: 2000, oy: 600, inZone: (x, y) => x >= 2 && x <= 37 && y >= 2 && y <= 37 });
  const heart = { x: 2020, y: 620 }, edge = { x: 2002, y: 620 }, out = { x: 1900, y: 620 };
  assert.deepEqual(cyrodiilJourney({ to: out, mask, gold: 0 }), { ok: true, fee: 0 }, 'outside: free');
  assert.deepEqual(cyrodiilJourney({ to: heart, mask: null, gold: 0 }), { ok: true, fee: 0 }, 'no mask (offline): free');
  assert.deepEqual(cyrodiilJourney({ to: edge, mask, gold: 1e6 }), { ok: true, fee: CYRODIIL_TRAVEL_FEES[0] }, 'the Borderlands');
  assert.deepEqual(cyrodiilJourney({ to: heart, mask, gold: 1e6 }), { ok: true, fee: CYRODIIL_TRAVEL_FEES[3] }, 'the Heart');
  assert.equal(cyrodiilTravelFee(wildRingAt(heart.x, heart.y, mask)), 15000);
  const poor = cyrodiilJourney({ to: heart, mask, gold: 100 });
  assert.equal(poor.ok, false);
  assert.match(String(poor.text), /15,000/);
  const now = 1e12;
  const waited = cyrodiilJourney({ to: edge, mask, gold: 1e6, now, lastAt: now - 60_000 });
  assert.equal(waited.ok, false, 'within ten minutes: wait');
  assert.match(String(waited.text), /9 minutes/);
  assert.equal(cyrodiilJourney({ to: edge, mask, gold: 1e6, now, lastAt: now - CYRODIIL_TRAVEL_WAIT_MS }).ok, true, 'ten minutes on: go');
});

test('THE TIERS\' WORDS: the four names, a tier\'s line with its share, the crossing, the HUD\'s card - which says no player can attack you', () => {
  assert.deepEqual([1, 2, 3, 4].map(cyrodiilTierName), ['The Borderlands', 'The Wilds', 'The Heartlands', 'The Heart']);
  assert.equal(CYRODIIL_TIER_TEXT.tier(2), 'The Wilds: foes have 6 times their usual health and hit 3 times as hard, for 50% more loot.');
  assert.match(CYRODIIL_TIER_TEXT.enter(1), /^You enter the tiers of Cyrodiil\. The Borderlands: foes have 5 times their usual health and hit 2\.5 times as hard, for 25% more loot\.$/);
  assert.match(CYRODIIL_TIER_TEXT.cross(4, true), /^Deeper\. The Heart: foes have 8 times their usual health and hit 4 times as hard, for 100% more loot\.$/);
  assert.match(CYRODIIL_TIER_TEXT.cross(3, false), /^Back out\. The Heartlands/);
  assert.equal(CYRODIIL_TIER_TEXT.chip(3), 'Cyrodiil - The Heartlands, +75% loot');
  const card = CYRODIIL_TIER_TEXT.tipCard(2, '2/4');
  assert.ok(card.lines.some((line) => /No player can attack you/.test(line)), 'no PvP, said');
  assert.equal(card.foot, 'Tier 2/4');
});

test('THE HALLS AND THE GIANTS ON CYRODIIL, past the Bay: every tier its count, each hall in its own tier and the province; the giants two a tier, each in its own; the ground asked a few hundred times', () => {
  const mask = cyrodiilMask();
  assert.ok(mask?.box, 'offline, untraced: the authored shape stands in');
  let asked = 0;
  const free = (x, y) => { asked++; return hash(x, y) > 0.15; };
  const halls = wildHallPicks(mask, free, 20500);
  assert.deepEqual([1, 2, 3, 4].map((ring) => halls.filter((hall) => hall.ring === ring).length), [...WILD_DUNGEONS_PER_RING]);
  assert.ok(asked <= WILD_RINGS * WILD_HALL_POOL_MAX * 3, `the ground asked ${asked} times`);
  for (const hall of halls) {
    assert.equal(wildRingAt(hall.x, hall.y, mask), hall.ring, `${hall.key}: in its own tier`);
    assert.ok(inCyrodiil(hall.x, hall.y) || wildInside(mask, hall.x, hall.y), `${hall.key}: the province's`);
    assert.ok(hall.x > 1000 || hall.y > 500, `${hall.key}: past the Bay`);
  }
  const giants = wildGiantsAt(mask, free, 1.78e12);
  assert.equal(giants.length, WILD_GIANT_COUNT);
  for (const giant of giants) assert.equal(wildRingAt(giant.x, giant.y, mask), wildGiantRing(giant.g), `giant ${giant.g} in its tier`);
});

test('A HALL STOOD IN THE INDEX: on the halls\' lane of map ids, its region Cyrodiil\'s whatever the Bay\'s maps say, its tier on it, elite; never beside a place', () => {
  const mask = cyrodiilMask();
  const places = new Set();
  const index = new Map();
  index.set('500,250', { name: 'Old Keep', hasDungeon: true, dungeon: { blocks: [{}] }, exterior: { exteriorData: { width: 1, height: 1 } }, mapTableData: { mapId: 1234, locationType: 7, dungeonType: 0 }, regionIndex: 17 });
  const halls = createZoneHalls({ maps: { getClimateIndex: () => CLIMATES.Ocean, getRegionIndexAt: () => 0, getPoliticIndex: () => 128 }, woods: new BayWoods(), places: { at: (x, y) => (places.has(`${x},${y}`) ? { x, y } : null) }, locationIndex: index, isMainStory: () => false, dayNow: () => 20500, indexMoved: () => {} });
  const active = halls.activeOf(mask);
  assert.deepEqual([1, 2, 3, 4].map((ring) => active.filter((hall) => hall.ring === ring).length), [...WILD_DUNGEONS_PER_RING], 'the province\'s ground, not the Bay\'s clamp');
  const hall = active[0];
  places.add(`${hall.x + 1},${hall.y}`);
  assert.equal(halls.free(hall.x, hall.y), false, 'beside a place: never');
  places.clear();
  const loc = halls.standOf(mask, hall.x, hall.y);
  assert.equal(loc.mapTableData.mapId, spawnedHallMapId(hall.x, hall.y), 'on the halls\' lane');
  assert.equal(loc.regionIndex, CYRODIIL_REGION);
  assert.deepEqual(loc.wildHall, { ring: hall.ring, key: hall.key });
  assert.equal(loc.elite, true);
});

/** The tiers' host on a world of nothing but the deps a test names: online, spawned, at no pixel. */
function tiersHost(deps) {
  return createCyrodiilTiers({
    zoneHalls: { activeOf: () => [], standOf: () => null, keys: new Set(), free: () => true, heightAt: () => 0 },
    locationIndex: new Map(), townTalk: { say() {} }, exteriorFoes: { foes: [] }, cityGuards: { guards: [] }, collider: null,
    heightAt: () => 0, player: { feetAt: () => [0, 0, 0] }, state: { worldCoords: () => ({ x: 0, z: 0 }) },
    playerTravelPixel: () => null, campToWire: (p) => p, socialLink: () => null, duelEnemyNear: () => false,
    onlineSession: () => true, spawned: () => true, dayNow: () => 0, hubSkew: () => 0, insideSpawn: () => false, indexMoved() {},
    water: () => false, sceneOf: () => null, peersNear: () => [], myId: () => null, gold: () => 0, payGold() {},
    startLair: () => false, questMachine: () => null, modes: null, travelOptions: null,
    ...deps,
  });
}

test('THE FLAG NAMES ITS GROUND: on a tier the host sets Cyrodiil\'s ground, at sea the sea\'s, off both none, so each ground\'s foes hit as its own', () => {
  let at = pixelInTier(cyrodiilMask(), 2);
  const tiers = tiersHost({ playerTravelPixel: () => at });
  const say = () => {};
  tiers.frame({ seaRing: 0, say });
  assert.deepEqual([tierRing(), tierGround()], [2, TIER_GROUND.cyrodiil], 'tier two: Cyrodiil\'s ground');
  tiers.frame({ seaRing: 3, say });
  assert.deepEqual([tierRing(), tierGround()], [3, TIER_GROUND.sea], 'the sea\'s third ring: the sea\'s ground');
  at = { x: 300, y: 200 };
  tiers.frame({ seaRing: 0, say });
  assert.deepEqual([tierRing(), tierGround()], [0, null], 'on the Bay: no ground');
});

test('THE SEAL: online, Cyrodiil\'s own dungeons are sealed while its halls stand - but a hall, a capital\'s castle, an Abyss Dungeon, a running quest\'s dungeon and a province start\'s are open; outside Cyrodiil, and offline, nothing is sealed', () => {
  const mask = cyrodiilMask();
  const inside = pixelInTier(mask, 2);
  let at = inside, session = true, questSite = null, startLair = false;
  const machine = { quests: new Map([[1, { uid: 1, resources: new Map([[0, { isPlace: true, get siteDetails() { return questSite; } }]]) }]]) };
  const tiers = tiersHost({ playerTravelPixel: () => at, onlineSession: () => session, startLair: () => startLair, questMachine: () => machine });
  const lair = (mapId, extra = {}) => ({ dfLocation: { name: 'A Lair', hasDungeon: true, mapTableData: { mapId }, ...extra } });
  assert.equal(tiers.sealed(lair(77)), true, 'a lair of Cyrodiil: sealed');
  assert.equal(tiers.sealed(lair(77, { capital: true })), false, 'a capital\'s castle: open');
  assert.equal(tiers.sealed(lair(77, { superTier: true })), false, 'an Abyss Dungeon: open');
  assert.equal(tiers.sealed(lair(77, { wildHall: { ring: 2, key: 'k' } })), false, 'a hall: open');
  assert.equal(tiers.sealed({ ...lair(77), group: 'abyss:77' }), false, 'an Ocean Hole\'s abyss: open');
  questSite = { siteType: 2, mapId: 77 };   // a dungeon's site (quest/place.js SITE_TYPES.Dungeon)
  assert.equal(tiers.sealed(lair(77)), false, 'a running quest\'s dungeon: open');
  questSite = null;
  startLair = true;
  assert.equal(tiers.sealed(lair(77)), false, 'a province start\'s dungeon, its commission in it: open');
  startLair = false;
  at = { x: 300, y: 200 };
  assert.equal(tiers.sealed(lair(77)), false, 'on the Bay: open');
  at = inside;
  session = false;
  assert.equal(tiers.sealed(lair(77)), false, 'offline: open');
});

test('THE GREATER GIANTS: ten times a giant\'s health and four times its blows over its tier\'s share; a step over the edge put back; at half health it calls its kin once; when I leave it walks back and heals; a rock is no ground to stand it on', () => {
  const entity = { maxHealth: 100, health: 100, damageScale: 1.5 };
  applyGreaterGiant(entity, 3);
  assert.deepEqual([entity.wildGiant, entity.zoneGiant, entity.wildGiantName], [true, 3, 'Greater Giant']);
  assert.deepEqual([entity.maxHealth, entity.damageScale], [100 * WILD_GIANT_HEALTH_MULT, 1.5 * WILD_GIANT_DAMAGE_MULT]);
  const giant = (feet, health = 100) => {
    const ai = { feet, fleeLeft: 0, fleeFrom: null, fled: null, flee(from, s, m) { this.fled = { from, s, m }; } };
    return { foe: { ai, entity: { health, maxHealth: 100 } } };
  };
  const tiny = { width: 1, height: 1, inside: [1] };
  const stepped = giant([10, 0, 10]);
  const frame = (out) => ({ mask: tiny, now: 0, meOut: false, call: () => {}, goal: () => null, mapAt: () => (out ? [5, 5] : [0, 0]) });
  giantLeashStep([stepped], frame(false));
  stepped.foe.ai.feet[0] = 99;
  giantLeashStep([stepped], frame(true));
  assert.deepEqual(stepped.foe.ai.feet, [10, 0, 10], 'put back where it last stood inside');
  const hurt = giant([0, 0, 0], Math.floor(100 * GREATER_GIANT_CALL_AT));
  let calls = 0;
  for (let k = 0; k < 2; k++) giantLeashStep([hurt], { mask: tiny, now: 0, meOut: false, call: () => calls++, goal: () => null, mapAt: () => [0, 0] });
  assert.equal(calls, 1, 'its call once a life');
  const left = giant([0, 0, 0], 40);
  giantLeashStep([left], { mask: tiny, now: 0, meOut: true, call: () => {}, goal: () => [100, 0, 0], mapAt: () => [0, 0] });
  assert.ok(left.retreat && left.foe.ai.fled, 'it walks back');
  left.foe.ai.feet[0] = 95;
  giantLeashStep([left], { mask: tiny, now: 1000, meOut: true, call: () => {}, goal: () => [100, 0, 0], mapAt: () => [0, 0] });
  assert.deepEqual([left.retreat, left.foe.entity.health], [null, 100], 'and heals at its goal');
  const collider = new Collider(() => 0);
  const box = { positions: new Float32Array([-0.5, 0, -0.5, 0.5, 0, -0.5, 0.5, 0, 0.5, -0.5, 0, 0.5, -0.5, 1, -0.5, 0.5, 1, -0.5, 0.5, 1, 0.5, -0.5, 1, 0.5]), indices: new Uint32Array([0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7]) };
  collider.addMesh('rocks', box.positions, box.indices, trs(0, 0, 0, 0, 0, 0, 12, 8, 12));
  assert.equal(giantGroundBlocked(collider, 0, 0, 0), true, 'inside a rock: no');
  assert.equal(giantGroundBlocked(collider, 6 + GIANT_CLEAR_R + 0.5, 0, 0), false, 'a step past its face: clear');
});

test('THE TIERS ON THE WORLD MAP: a fog on the ground alone, feathered in from its edge, each tier a step denser and redder toward the Heart; a red line on the edge; no dotted line between the tiers', () => {
  const mask = buildWildMask({ width: 48, height: 48, inZone: (x, y) => Math.hypot(x - 24, y - 24) <= 21 });
  const res = 2;
  const fog = /** @type {any} */ (fogPixels(mask, res));
  const tiers = [0, 1, 2, 3, 4].map(() => ({ alpha: 0, red: 0, n: 0 }));
  const rim = { edge: 0, edgeN: 0, deep: 0, deepN: 0 };
  for (let py = 0; py < fog.h; py++) for (let px = 0; px < fog.w; px++) {
    const cx = mask.box.x0 + Math.floor(px / res), cy = mask.box.y0 + Math.floor(py / res);
    const ring = ringOfCell(mask, cx, cy), o = (py * fog.w + px) * 4, alpha = fog.data[o + 3];
    // the feather's slope may spill half a cell past the edge, which the edge's clip cuts; a cell further off has none
    const byGround = [-1, 0, 1].some((dy) => [-1, 0, 1].some((dx) => ringOfCell(mask, cx + dx, cy + dy) > 0));
    if (!ring) { if (!byGround) assert.equal(alpha, 0, `no fog off the ground (${cx}, ${cy})`); continue; }
    tiers[ring].alpha += alpha; tiers[ring].red += fog.data[o] - fog.data[o + 1]; tiers[ring].n++;
    const depth = mask.depth[cy * mask.width + cx];   // a chamfer's: three a cell's side
    if (depth <= 4) { rim.edge += alpha; rim.edgeN++; } else if (depth >= 10 && ring === 1) { rim.deep += alpha; rim.deepN++; }
  }
  assert.ok(rim.edge / rim.edgeN < rim.deep / rim.deepN, 'thin at the edge, thicker inside it');
  const mean = (ring, key) => tiers[ring][key] / tiers[ring].n;
  for (let ring = 2; ring <= WILD_RINGS; ring++) {
    assert.ok(mean(ring, 'alpha') > mean(ring - 1, 'alpha') + 8, `tier ${ring}'s fog denser than tier ${ring - 1}'s`);
    assert.ok(mean(ring, 'red') > mean(ring - 1, 'red'), `and redder`);
  }
  const province = cyrodiilMask();
  const whole = /** @type {any} */ (fogPixels(province));
  assert.deepEqual([whole.x0, whole.y0], maskWorld(province, province.box.x0, province.box.y0), 'laid on the world');
  assert.ok(whole.w * whole.h < 4_000_000, 'a province\'s fog canvas held small');
  const doc = { createElement: () => ({ getContext: () => null }) };
  const ink = /** @type {any} */ (wildInk(mask, doc));
  const painted = (far) => {
    const log = { drawn: 0, clipped: 0, strokes: [] }, ctx = { dash: [] };
    Object.assign(ctx, {
      save() {}, restore() {}, beginPath() {}, moveTo() {}, lineTo() {}, closePath() {},
      clip() { log.clipped++; }, drawImage() { log.drawn++; }, setLineDash(d) { ctx.dash = d; },
      stroke() { log.strokes.push({ style: ctx.strokeStyle, dashed: ctx.dash.length > 0 }); },
    });
    paintWildZone(ctx, { ox: 0, oy: 0, scale: 10 }, ink, { paperW: 800, paperH: 600, far });
    return log;
  };
  const near = painted(false), far = painted(true);
  assert.deepEqual([near.drawn, near.clipped], [1, 1], 'the fog drawn once, cut by the edge');
  assert.ok(near.strokes.some((s) => s.style === WILD_LINE.red && !s.dashed), 'the red line, solid');
  assert.deepEqual(near.strokes.filter((s) => s.dashed).map((s) => s.style), [WILD_LINE.bright], 'up close, the bright dashes on it alone');
  assert.ok(far.strokes.every((s) => !s.dashed), 'from afar, no dash at all');
  const held = rd('src/ui/heldMap.js');
  assert.match(held, /if \(fog\) paintWildZone\(ctx, env\.view, fog, \{ paperW: env\.paperW, paperH: env\.paperH, far: env\.band === 'far' && !this\._zoneMap, fog: this\._zoneMap \? 0\.35 : 1 \}\);/);
  assert.doesNotMatch(held + rd('src/ui/wild/wildZoneMap.js'), /paintWildRings/, 'the dotted tier lines are gone from the world map');
});

test('ON THE PLAYER\'S OWN PICTURE: the tiers lie round the Imperial City, on Lake Rumare\'s isle, in The Heart, each its share; the lake the tiers\' own; online the mask waits for the trace', { skip: realSkip }, async () => {
  online(true);
  assert.equal(cyrodiilMask(), null, 'online, untraced: no tiers');
  await installLoreWorld();
  const mask = cyrodiilMask();
  const city = /** @type {any} */ (capitalPixel(CAPITALS[0]));
  assert.equal(wildRingAt(city.px, city.py, mask), 4, 'the Imperial City in The Heart');
  const centre = tiersCentre();
  assert.ok(Math.hypot(centre.x - city.px, centre.y - city.py) < 2, 'the tiers\' centre the city\'s');
  const counts = [0, 0, 0, 0, 0];
  for (let cy = mask.box.y0; cy <= mask.box.y1; cy++) for (let cx = mask.box.x0; cx <= mask.box.x1; cx++) counts[ringOfCell(mask, cx, cy)]++;
  const n = counts[1] + counts[2] + counts[3] + counts[4];
  assert.ok(Math.abs(counts[4] / n - 1 / 16) < 0.001 && Math.abs(counts[1] / n - 7 / 16) < 0.001, `each tier its share (${counts.slice(1)})`);
  const lake = { x: 1520, y: 934 };
  assert.equal(theatreAt(lake.x, lake.y), -1, 'Lake Rumare: water');
  assert.equal(wildInside(mask, lake.x, lake.y), true, 'but the tiers\'');
  assert.equal(cyrodiilJourney({ to: lake, mask, gold: 1e9 }).fee, cyrodiilTravelFee(wildRingAt(lake.x, lake.y, mask)), 'a journey to the lake pays its tier');
});

test('THE HOST\'S SEAMS by source: the world host builds the tiers\' host and runs it each online frame with the sea\'s ring; the street\'s foes, their pool\'s cap and a band born on the tiers read the tiers; a fast journey pays the tier\'s fee; a dungeon door asks the seal; the open zone\'s flag is still the sea\'s alone', () => {
  const world = rd('src/scenes/world.js');
  assert.match(world, /const cyrodiilTiers = createCyrodiilTiers\(\{/);
  assert.match(world, /cyrodiilTiers\.frame\(\{ seaRing, say: wildSay \}\);/);
  assert.match(world, /const here = seaRing > 0;/, 'the open zone: the sea alone');
  assert.match(world, /if \(cyrodiilTiers\.sealed\(hit\)\) \{ townTalk\.say\(CYRODIIL_TIER_TEXT\.sealed\(\)\); return false; \}/);
  assert.match(world, /const tierTrip = cyrodiilTiers\.travelGate\(pick\.pixel, computed\?\.piecesCost \?\? 0\);/);
  assert.match(world, /cyrodiilTiers\.travelPaid\(tierTrip\);/);
  assert.match(world, /function wildBornHere\(px, py\) \{ return cyrodiilTiers\.onTiers\(px, py\) \|\| \(etherSea && /, 'a band born on the tiers is four times as many');
  const foes = rd('src/scenes/exteriorFoes.js');
  assert.match(foes, /const wild = tierRing\(\) > 0 && !allied;/);
  assert.match(foes, /applyWildFoe\(entity, \{ own: !puppet, ring: tierRing\(\), ground: tierGround\(\) \}\)/, 'the ground the player stands on sets its foes\' blows');
  assert.match(foes, /export const encounterCap = \(\) => \(tierRing\(\) > 0 \? MAX_ACTIVE_ENCOUNTER_FOES \* WILD_PACK_MULT : MAX_ACTIVE_ENCOUNTER_FOES\);/, 'the tiers\' packs are four times as many, as the sea\'s');
  const host = rd('src/scenes/cyrodiilTiersHost.js');
  assert.match(host, /setTierHere\(seaRing \|\| ring, seaRing \? TIER_GROUND\.sea : TIER_GROUND\.cyrodiil\);/, 'the sea\'s ring is the sea\'s ground, a tier Cyrodiil\'s');
  assert.match(host, /if \(slope > 1\.6 \|\| crest > 4 \|\| giantGroundBlocked\(collider, x, ground, z\)\) continue;/, 'the giants\' field asks the ground');
  assert.match(host, /if \(!wildInside\(tiers, mapX, mapY\) \|\| giantGroundBlocked\(collider, x, ground, z\)\) continue;/, 'and its call\'s ring');
  assert.doesNotMatch(host, /setWildHere\(/, 'the tiers never raise the open zone');
});

test('A HALL STANDS ONLY ON ITS CELLS\' PIXELS: every hall the day picks lies where wildHallMayStand says one may, on Cyrodiil and on grounds of any origin and cell; a pixel past them may hold none (mutants: the box a cell short, the far corner\'s pixel left out)', () => {
  const grounds = [
    ['Cyrodiil', cyrodiilMask()],
    ['cells of one pixel', buildWildMask({ width: 70, height: 50, inZone: (x, y) => Math.hypot(x - 35, y - 25) < 22 })],
    ['cells of four, the origin off the grid', buildWildMask({ width: 60, height: 40, ox: 13, oy: -7, cell: 4, inZone: (x, y) => Math.hypot(x - 30, y - 20) < 18 })],
    ['cells of three, a ridge to the edge', buildWildMask({ width: 50, height: 30, ox: -9, oy: 21, cell: 3, inZone: (x, y) => Math.abs(y - 15) < 6 })],
  ];
  for (const [name, mask] of grounds) {
    let tight = { left: Infinity, top: Infinity, right: -Infinity, bottom: -Infinity };
    for (const day of [20400, 20401, 20517, 21000]) {
      const halls = wildHallPicks(mask, () => true, day, { poolMax: Infinity });
      assert.ok(halls.length > 0, `${name}: halls stand`);
      for (const hall of halls) {
        assert.equal(wildHallMayStand(mask, hall.x, hall.y), true, `${name} day ${day}: the hall at ${hall.key}`);
        tight = { left: Math.min(tight.left, hall.x), top: Math.min(tight.top, hall.y), right: Math.max(tight.right, hall.x), bottom: Math.max(tight.bottom, hall.y) };
      }
    }
    const box = mask.box;
    const corner = (cx, cy) => maskWorld(mask, cx + 0.5, cy + 0.5).map(Math.floor);
    const [left, top] = corner(box.x0, box.y0), [right, bottom] = corner(box.x1, box.y1);
    assert.deepEqual([left, top, right, bottom].map((v) => Number.isInteger(v)), [true, true, true, true]);
    assert.ok(left <= tight.left && top <= tight.top && right >= tight.right && bottom >= tight.bottom, `${name}: the halls inside the bounds`);
    assert.equal(wildHallMayStand(mask, right, bottom), true, `${name}: the far corner's pixel`);
    for (const [x, y] of [[left - 1, top], [left, top - 1], [right + 1, bottom], [right, bottom + 1]])
      assert.equal(wildHallMayStand(mask, x, y), false, `${name}: (${x}, ${y}) past the cells`);
  }
  assert.equal(wildHallMayStand(cyrodiilMask(), 300, 200), false, 'a pixel of the Bay');
  assert.equal(wildHallMayStand(null, 300, 200), false, 'no tiers');
});

test('A PLACE FAR FROM THE TIERS IS NO HALL, ASKED WITHOUT THE DAY\'S PICKS: the summary of a pixel on the Bay never picks the halls; a hall\'s own pixel still answers its summary (mutant: the guard taken out)', () => {
  const mask = cyrodiilMask();
  const [hall] = wildHallPicks(mask, () => true, 20400);
  let picks = 0;
  const loc = { name: 'Elite Old Keep', regionIndex: CYRODIIL_REGION };
  const tiers = tiersHost({
    zoneHalls: { activeOf: () => (picks++, [hall]), standOf: () => loc, keys: new Set(), free: () => true, heightAt: () => 0 },
  });
  assert.equal(tiers.hallSummaryAt(300, 200), null, 'the Bay: no hall');
  assert.equal(picks, 0, 'and the day\'s picks never read');
  const summary = tiers.hallSummaryAt(hall.x, hall.y);
  assert.deepEqual([summary?.name, summary?.mapId, picks > 0], [loc.name, spawnedHallMapId(hall.x, hall.y), true], 'the hall\'s own pixel');
  const offline = tiersHost({ onlineSession: () => false, zoneHalls: { activeOf: () => (picks++, null), standOf: () => null, keys: new Set() } });
  picks = 0;
  assert.equal(offline.hallSummaryAt(hall.x, hall.y), null, 'offline: no tiers, no hall');
});
