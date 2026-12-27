// The tiered grounds on the game server (game-server/src/tierFoes.js): a foe asked for in a cell stands as strong as
// its page stands it, by Cyrodiil's tier or the open sea's ring under its asker's body, read by the server. A Greater
// Giant is one copy at a time, refused off its tier and while it is down. A tier's body rolls at its tier's share,
// and a Greater Giant's carries an elite's drop twice.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { tierAtBody, askTier, roomTier, forgetGreaterGiants, GIANT_DOWN_SLACK_MS } from '../../game-server/src/tierFoes.js';
import { asOnlinePage, lootReady } from '../../game-server/src/lootRolls.js';
import { readGsStand, GS_STAND_GIANTS, GS_STAND_GIANT_SPECIES } from '../../src/net/gsWire.js';
import { ledMarks } from '../../src/scenes/gsLedHost.js';
import { rollContainerBase, lootPlace, eliteLootOptions } from '../../src/scenes/roomBaseRoll.js';
import { cyrodiilMask } from '../../src/systems/wild/cyrodiilZone.js';
import { wildRingAt } from '../../src/systems/wild/wildMask.js';
import { etherWildRingAt } from '../../src/systems/wild/etherWild.js';
import { WILD_FOE_HEALTH_MULT, WILD_FOE_DAMAGE_MULT, CYRODIIL_FOE_DAMAGE_MULT, wildRingLoot } from '../../src/systems/wild/wildZone.js';
import { WILD_GIANT, WILD_GIANT_COUNT, WILD_GIANT_HEALTH_MULT, WILD_GIANT_DAMAGE_MULT, WILD_GIANT_RESPAWN_MS, wildGiantRing } from '../../src/systems/wild/wildGiants.js';
import { ETHER_BOX } from '../../src/world/ethericSea.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { PIXEL_UNITS, WORLD_CELL } from '../../src/net/wire.js';
import { STEP_UNITS_PER_M } from '../../src/net/realm/stepLaw.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { isGoldPieces } from '../../src/systems/inventory.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const skip = files ? false : 'ARENA2_PATH not set (sh tools/fetch-data.sh)';
const RAT = 0;
const WALL = 1_700_000_000_000;
/** A Bay pixel of the Iliac Bay's own map, on no tier and no sea. */
const BAY_PIXEL = [12, 473];

/** A body in a cell's frame, in the world's metres, that stands in the middle of map pixel (x, y). */
const bodyAt = (/** @type {number} */ x, /** @type {number} */ y) => [((x + 0.5) * PIXEL_UNITS) / STEP_UNITS_PER_M, 0, ((499 - y + 0.5) * PIXEL_UNITS) / STEP_UNITS_PER_M];
/** The cell room that holds map pixel (x, y). */
const cellOf = (/** @type {number} */ x, /** @type {number} */ y) => `world:${Math.floor(x / WORLD_CELL)},${Math.floor(y / WORLD_CELL)}`;

/** A pixel of each Cyrodiil tier whose eight neighbours share it, and one past the Bay on no tier, off the mask. */
function cyrodiilPixels(/** @type {any} */ mask) {
  const tiers = /** @type {Record<number, number[]>} */ ({});
  let untiered = null;
  const x0 = mask.ox, y0 = mask.oy, x1 = mask.ox + mask.width * mask.cell, y1 = mask.oy + mask.height * mask.cell;
  for (let y = y0 + 1; y < y1 - 1; y++)
    for (let x = x0 + 1; x < x1 - 1; x++) {
      const ring = wildRingAt(x, y, mask);
      if (!ring && !untiered && !inBay(x, y) && !etherWildRingAt(x, y)) untiered = [x, y];
      if (!ring || tiers[ring]) continue;
      let alike = true;
      for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) alike &&= wildRingAt(x + dx, y + dy, mask) === ring;
      if (alike) tiers[ring] = [x, y];
    }
  return { tiers, untiered };
}

/** A pixel of each ring of the open sea. */
function seaPixels() {
  const rings = /** @type {Record<number, number[]>} */ ({});
  const y = Math.floor((ETHER_BOX.y0 + ETHER_BOX.y1) / 2);
  for (let x = ETHER_BOX.x0; x < ETHER_BOX.x1; x++) {
    const ring = etherWildRingAt(x, y);
    if (ring && !rings[ring]) rings[ring] = [x, y];
  }
  return rings;
}

/** A seat whose body stands at `pos`. */
const seatAt = (/** @type {number[]} */ pos, account = 'acct-1') => /** @type {any} */ ({ rid: `rid-${account}`, account, ci: `r${account.padEnd(20, '0')}`, name: account, sheet: null, level: 5, shadow: { anchored: true, motor: { pos: [...pos] } }, send: () => {} });
/** A cell room on the wall clock WALL. */
async function roomAt(/** @type {string} */ key) {
  const foes = new RoomFoes({ level: fieldLevel(files, key), log: () => {} });
  await foes.stand(5);
  foes.loot.clock = () => WALL;
  foes.wallMs = () => WALL;
  return foes;
}
/** A page's led ask for a foe of kind `t` at the body's feet, as gsWire reads it; `wild` its page's word of the wilds. */
const askAt = (/** @type {number} */ n, /** @type {number} */ t, /** @type {number[]} */ p, more = {}) => ({ n, t, p: [...p], y: null, gender: 'unspecified', passive: false, led: true, wild: true, ...more });
/** Felled by a blow of `seat`'s. */
const kill = (/** @type {any} */ foes, /** @type {any} */ seat, /** @type {any} */ f) => {
  f.entity.health = 0.001;
  for (let t = 4000; !f.dead && t < 60_000; t += 1000) foes.hit(seat, { i: f.i, kind: 'melee', dmg: 0, xs: true }, t);
  assert.equal(f.dead, true);
};

test('the wire names a Greater Giant by its index, on a led Giant alone, and the page names its own (mutants: `gg` read on any species; a page that names none)', () => {
  assert.equal(GS_STAND_GIANTS, WILD_GIANT_COUNT, "the wire's bound is the giants' count");
  assert.equal(GS_STAND_GIANT_SPECIES, WILD_GIANT, "the wire's species is the Giant");
  const stand = (/** @type {any} */ more) => readGsStand({ t: 'stand', n: 1, m: WILD_GIANT, p: [1, 2, 3], ld: 1, ...more });
  assert.equal(stand({ gg: 3 })?.giant, 3);
  assert.equal(stand({ gg: 0, z: 1, bt: 0 })?.giant, 0, "an elite's mark beside it");
  assert.equal(stand({ gg: 7, cp: 2, sd: 3 })?.giant, 7, "a champion's mark and a side beside it");
  assert.equal(stand({})?.giant, undefined, 'a plain Giant names none');
  for (const bad of [{ gg: 8 }, { gg: -1 }, { gg: 1.5 }, { gg: '2' }, { gg: 1, m: RAT }, { gg: 1, ld: undefined }, { gg: 1, q: 1 }, { gg: 1, ek: 'raid:1' }, { gg: 1, z: 1, bt: 0, rl: 1 }, { gg: 1, sb: 1, hp: 500 }, { gg: 1, lv: 4 }, { gg: 1, cy: 1 }, { gg: 1, al: 1 }])
    assert.equal(stand(bad), null, JSON.stringify(bad));
  const giant = { seq: 4, mobileType: WILD_GIANT, ai: {}, puppet: null, dead: false, companion: null, entity: { wildGiant: true, zoneGiant: 5 } };
  assert.deepEqual(ledMarks(giant), { gg: 5 });
  assert.deepEqual(ledMarks({ ...giant, entity: { zoneGiant: 5 } }), {}, 'a giant of its call is no Greater Giant');
});

test('the tier under a body: the sea is read with no continent, Cyrodiil once it stands; a Bay pixel, a pixel off both, an ally, a building and a dungeon have none (mutant: an ally tiered)', { skip }, async () => {
  const sea = seaPixels();
  assert.deepEqual(Object.keys(sea).map(Number), [1, 2, 3, 4], "the sea's four rings");
  for (const [ring, [x, y]] of Object.entries(sea)) assert.deepEqual(tierAtBody(bodyAt(x, y)), { ring: Number(ring), ground: 'sea' }, `sea pixel ${x},${y}`);
  await tamrielReady(/** @type {any} */ (files));
  const mask = cyrodiilMask();
  assert.ok(mask, "Cyrodiil's mask stands");
  const { tiers, untiered } = cyrodiilPixels(mask);
  assert.deepEqual(Object.keys(tiers).map(Number), [1, 2, 3, 4], "Cyrodiil's four tiers");
  for (const [ring, [x, y]] of Object.entries(tiers)) {
    const body = bodyAt(x, y);
    assert.deepEqual(tierAtBody(body), { ring: Number(ring), ground: 'cyrodiil' }, `tier pixel ${x},${y}`);
    const level = fieldLevel(/** @type {any} */ (files), cellOf(x, y));
    assert.deepEqual(askTier(level, body, {}), { ring: Number(ring), ground: 'cyrodiil' });
    assert.equal(askTier(level, body, { ally: true }), null, 'an ally stands as its maker made it');
    assert.equal(askTier({ ...level, location: { building: true } }, body, {}), null, "a building's frame is its own");
    assert.equal(askTier({ ...level, roomKey: 'dungeon:m1234' }, body, {}), null, 'a dungeon reads its own place');
    assert.equal(askTier(level, null, {}), null, 'no body, no tier');
  }
  assert.ok(untiered, 'a pixel past the Bay on no tier');
  assert.equal(tierAtBody(bodyAt(untiered[0], untiered[1])), null, `pixel ${untiered} off the tiers`);
  assert.equal(tierAtBody(bodyAt(BAY_PIXEL[0], BAY_PIXEL[1])), null, 'the Bay is on no tier');

  // a whole room's: a cell's is what stands under its middle, whatever its corners hold
  const middle = (/** @type {number} */ at) => Math.floor(at / WORLD_CELL) * WORLD_CELL + WORLD_CELL / 2;
  let grounds = 0;
  for (const [x, y] of [...Object.values(sea), ...Object.values(tiers), untiered, BAY_PIXEL]) {
    const tier = roomTier(cellOf(x, y), fieldLevel(/** @type {any} */ (files), cellOf(x, y)));
    assert.deepEqual(tier, tierAtBody(bodyAt(middle(x), middle(y))), `the cell of ${x},${y}`);
    if (tier) grounds++;
  }
  assert.ok(grounds > 0, 'some of those cells are tiered');
  assert.equal(roomTier(cellOf(BAY_PIXEL[0], BAY_PIXEL[1]), null), null, 'a Bay cell is on no tier');
  assert.deepEqual(roomTier('dungeon:m1234', { location: { wildHall: { ring: 3 } } }), { ring: 3, ground: 'cyrodiil' }, "a Cyrodiil hall's");
  assert.equal(roomTier('dungeon:m1234', { location: {} }), null);
});

test("a foe asked for on a tier stands its tier's strength on the server, the sea's ring too, each ground's own blows; off the tiers it stands plain (mutant: no tier worn)", { skip }, async () => {
  await tamrielReady(/** @type {any} */ (files));
  const { tiers, untiered } = cyrodiilPixels(cyrodiilMask());
  const plainAt = bodyAt(untiered[0], untiered[1]);
  const plainRoom = await roomAt(cellOf(untiered[0], untiered[1]));
  const plain = await plainRoom.askStand(seatAt(plainAt), askAt(1, RAT, plainAt), 1000).stood;
  assert.ok(plain && !plain.entity.wildFoe, 'off the tiers: no tier worn');
  const grounds = [...Object.entries(tiers).map(([ring, at]) => [Number(ring), at, 'cyrodiil']), [4, seaPixels()[4], 'sea']];
  const blowsOf = { cyrodiil: CYRODIIL_FOE_DAMAGE_MULT, sea: WILD_FOE_DAMAGE_MULT };
  for (const [ring, [x, y], ground] of /** @type {[number, number[], 'cyrodiil' | 'sea'][]} */ (grounds)) {
    const at = bodyAt(x, y);
    const room = await roomAt(cellOf(x, y));
    const foe = await room.askStand(seatAt(at), askAt(1, RAT, at), 1000).stood;
    const share = WILD_FOE_HEALTH_MULT * wildRingLoot(ring);
    const blows = blowsOf[ground] * wildRingLoot(ring);
    assert.deepEqual([foe.entity.wildFoe, foe.entity.wildRing, foe.rec.street.tier], [true, ring, { ring, ground }], `pixel ${x},${y}`);
    assert.ok(Math.abs(foe.entity.healthMult / (plain.entity.healthMult ?? 1) - share) < 1e-9, `health ${share} times a plain one's`);
    assert.ok(Math.abs(foe.entity.damageScale / (plain.entity.damageScale ?? 1) - blows) < 1e-9, `blows ${blows} times a plain one's on ${ground}'s ground`);
  }
  const [x, y] = tiers[2];
  const at = bodyAt(x, y);
  const ally = await (await roomAt(cellOf(x, y))).askStand(seatAt(at), askAt(1, RAT, at, { ally: true, wild: undefined }), 1000).stood;
  assert.ok(ally && !ally.entity.wildFoe, 'an ally wears no tier');
});

test('a Greater Giant stands once on its tier, ten times a tier Giant, and is refused off its tier, while it stands and while it is down (mutants: no giant check; a fall not kept; the wait not slackened)', { skip }, async () => {
  forgetGreaterGiants();
  await tamrielReady(/** @type {any} */ (files));
  const { tiers } = cyrodiilPixels(cyrodiilMask());
  const g = 4;
  const ring = wildGiantRing(g);
  const [x, y] = tiers[ring];
  const at = bodyAt(x, y);
  const room = await roomAt(cellOf(x, y));
  const seat = seatAt(at);
  let n = 0;
  let now = 1000;
  const ask = (/** @type {any} */ more = {}) => room.askStand(seat, askAt(++n, WILD_GIANT, at, more), (now += 11_000));
  const ordinary = await ask().stood;
  const giant = await ask({ giant: g }).stood;
  assert.deepEqual([giant.entity.wildGiant, giant.entity.zoneGiant, giant.rec.street.tier], [true, g, { ring, ground: 'cyrodiil', giant: g }]);
  assert.ok(Math.abs(giant.entity.healthMult / ordinary.entity.healthMult - WILD_GIANT_HEALTH_MULT) < 1e-9, 'ten times a tier Giant');
  assert.ok(Math.abs(giant.entity.damageScale / ordinary.entity.damageScale - WILD_GIANT_DAMAGE_MULT) < 1e-9, 'four times its blows');
  assert.equal(ask({ giant: g }).refused, 'already standing');
  assert.equal(ask({ giant: g, t: RAT }).refused, 'no such giant');
  const far = Object.keys(tiers).map(Number).find((r) => Math.abs(r - ring) > 1);
  assert.equal(ask({ giant: (/** @type {number} */ (far) - 1) * 2 }).refused, 'not on its tier');
  const [sx, sy] = seaPixels()[ring];
  const atSea = bodyAt(sx, sy);
  const seaRoom = await roomAt(cellOf(sx, sy));
  assert.equal(seaRoom.askStand(seatAt(atSea), askAt(1, WILD_GIANT, atSea, { giant: g }), 1000).refused, 'not on its tier', 'no Greater Giant on the sea');
  kill(room, seat, giant);
  assert.equal(ask({ giant: g }).refused, 'still down');
  room.wallMs = () => WALL + WILD_GIANT_RESPAWN_MS - GIANT_DOWN_SLACK_MS - 1;
  assert.equal(ask({ giant: g }).refused, 'still down', 'down until its wait is nearly over');
  room.wallMs = () => WALL + WILD_GIANT_RESPAWN_MS - GIANT_DOWN_SLACK_MS;
  const back = await ask({ giant: g }).stood;
  assert.equal(back?.entity.wildGiant, true, 'stands again once its wait is nearly over');
  forgetGreaterGiants();
});

test("a Greater Giant carried over a cell's edge stands again as itself from its record, and is still its one copy (mutants: the tier left off the record a carry rebuilds from; a carried giant not held)", { skip }, async () => {
  forgetGreaterGiants();
  await tamrielReady(/** @type {any} */ (files));
  const { tiers } = cyrodiilPixels(cyrodiilMask());
  const g = 6;
  const [x, y] = tiers[wildGiantRing(g)];
  const at = bodyAt(x, y);
  const store = new Map();
  const withCarries = (/** @type {any} */ seat) => (openSeatEvents(seat, () => {}, store), seat);
  const first = await roomAt(cellOf(x, y));
  const seat = withCarries(seatAt(at));
  const giant = await first.askStand(seat, askAt(9, WILD_GIANT, at, { giant: g }), 1000).stood;
  giant.entity.health = Math.floor(giant.entity.maxHealth / 2);
  assert.equal(first.ledLeft(seat, true), 1, 'carried over the edge');
  const next = await roomAt(cellOf(x, y));
  const there = withCarries(seatAt(at));
  const again = await next.askStand(there, askAt(9, WILD_GIANT, at, { giant: g }), 2000).stood;
  assert.deepEqual([again.entity.wildGiant, again.entity.zoneGiant, again.entity.health, again.entity.maxHealth], [true, g, giant.entity.health, giant.entity.maxHealth], 'the same Greater Giant, with its wounds');
  assert.equal(next.askStand(there, askAt(10, WILD_GIANT, at, { giant: g }), 20_000).refused, 'already standing', 'still its one copy');
  forgetGreaterGiants();
});

test("a tier's body rolls at its tier's share, and a Greater Giant's carries an elite's drop twice (mutants: the tier's ring not read; no giant's drop)", { skip }, async () => {
  await lootReady();
  const place = lootPlace({ location: { field: true, regionIndex: 0, mapTableData: {} } });
  assert.deepEqual(eliteLootOptions({ tierRing: 4 }, place), { lootDropMult: wildRingLoot(4), lootQualityMult: wildRingLoot(4) });
  assert.deepEqual(eliteLootOptions({}, place), {}, 'no tier, no share');
  const career = { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50, attackModifierFlags: 0 };
  const totals = { plain: 0, tier: 0 };
  for (let b = 0; b < 6; b++) {
    const entity = makeEnemyEntity(WILD_GIANT, ENEMY_BASICS[WILD_GIANT], career, 20, () => 0.5);
    const terms = { g: 1000 + b, lv: 20, n: 1, tm: 1 };
    const roll = (/** @type {any} */ src) => asOnlinePage(() => rollContainerBase(place, { foe: { entity, mobileType: WILD_GIANT, src, eliteFoe: false } }, `world:1,1|enc:${b}|${terms.g}`, terms));
    const gold = (/** @type {any} */ list) => list.items.filter(isGoldPieces).reduce((/** @type {number} */ s, /** @type {any} */ it) => s + it.stackCount, 0);
    const rare = (/** @type {any} */ list) => list.items.filter((/** @type {any} */ it) => it.rarity).length;
    totals.plain += gold(roll(undefined));
    totals.tier += gold(roll({ tierRing: 4 }));
    const big = roll({ tierRing: 4, greaterGiant: true });
    assert.ok(rare(big) >= 2 && rare(big) > rare(roll({ tierRing: 4 })), `body ${b}: a Greater Giant's carries its two drops`);
  }
  assert.ok(totals.tier > totals.plain, `the heart's gold over a plain body's: ${totals.tier} and ${totals.plain}`);
});
