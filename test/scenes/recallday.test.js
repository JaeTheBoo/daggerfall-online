// @ts-check
// A Recall's anchor in a dungeon past the Bay that rerolls each day. The anchor keeps the roll its layout was laid from
// (systems/teleportAnchor.js); another day's layout is another interior; and the world's own Recall (scenes/world.js
// recallToAnchor, off its text) re-enters the anchor's layout, or stands the player at the entrance where the dungeon
// is held on another.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { isSameInterior, makeAnchor, standsInAnchorsLayout, teleportPlan, WORLD_CONTEXT } from '../../src/systems/teleportAnchor.js';
import { createDungeonDayHost } from '../../src/scenes/dungeonDayHost.js';
import { DAY_ROLLS_GATHER_MS } from '../../src/net/dungeonDayBook.js';
import { DUNGEON_DAY_MS, rolledDayOf } from '../../src/world/dungeon/dungeonDayRoll.js';
import { lairPlaceId, lairSite } from '../../src/world/tamrielDungeons.js';
import { answerFor, bookOn, fakeClock, fakeDoor, lairRoll, NOON } from '../net/dungeonDayFakes.mjs';
import { hostText } from '../hostText.mjs';

const TODAY = Math.floor(NOON / DUNGEON_DAY_MS);
const CELL = 42;
const LAIR = lairPlaceId(CELL);
const SITE = lairSite(CELL);
const PIXEL = Object.freeze({ x: SITE.px, y: SITE.py });
/** The spot the anchor marks, in the dungeon's own frame. */
const SPOT = Object.freeze([12, -8, 30]);
/** The roll of the day before today, which the anchor was set on. */
const YESTERDAY = Object.freeze({ day: TODAY - 1, roll: lairRoll(8) });

/** The lair as a roll in force lays it. @param {any} dayRoll */
const lairOn = (dayRoll) => ({ mapTableData: { mapId: LAIR }, country: { dungeon: true, px: SITE.px, py: SITE.py, ...(dayRoll ? { dayRoll } : {}) } });

/** An anchor set inside the lair, as the world sets one. @param {any} dayRoll the roll the lair was laid from then */
const anchorOn = (dayRoll) =>
  makeAnchor(/** @type {any} */ ({ worldContext: WORLD_CONTEXT.Dungeon, pixel: PIXEL, nativeX: 0, nativeZ: 0, local: [...SPOT], dungeon: { whole: true, ...(dayRoll ? { dayRoll } : {}) } }));

/** The world's own Recall, off its text. @param {Record<string, any>} scope the bindings it reads */
function recallOn(scope) {
  const source = hostText('src/scenes/world.js');
  const start = source.indexOf('  async function recallToAnchor() {');
  assert.ok(start >= 0, 'the world\'s Recall moved');
  const code = source.slice(start, source.indexOf('\n  }\n', start) + 4);
  const names = Object.keys(scope);
  return new Function(...names, `let _recalling = false, _wodInside = false;\n${code}\nreturn recallToAnchor;`)(...names.map((name) => scope[name]));
}

/** The world round one lair: a real book and day host, the player inside on today's layout or outside, and an anchor. */
async function recallWorld(anchor, { inside = false, quest = null } = {}) {
  const clock = fakeClock();
  const book = bookOn(clock, fakeDoor(answerFor(TODAY, () => 5)));
  const moves = [];
  const state = { mode: 'exterior', location: /** @type {any} */ (null) };
  const standing = () => lairOn(book.inForce(LAIR));
  const host = createDungeonDayHost({
    book,
    lairIdsNear: () => [LAIR],
    spawnIdsNear: () => [],
    locationAt: standing,
    playerPixel: () => PIXEL,
    insideKey: () => (state.mode === 'dungeon' ? `dungeon:${LAIR}` : null),
    questMachine: () => quest && { quests: new Map([[1, { uid: 1, resources: new Map([['_place_', { isPlace: true, symbol: { name: '_place_' }, siteDetails: { mapId: LAIR, dayRoll: quest } }]]) }]]) },
    nowMs: clock.nowMs,
    every: () => 0,
    stopEvery: () => {},
  });
  const enter = async () => {
    const hit = { dfLocation: standing() };
    await host.enter(hit);
    state.location = hit.dfLocation;
    state.mode = 'dungeon';
    return true;
  };
  host.tick();
  await clock.advance(DAY_ROLLS_GATHER_MS);
  if (inside) await enter();
  const modes = {
    get mode() {
      return state.mode;
    },
    get dungeonLocation() {
      return state.location;
    },
    insideContext: () => ({ insideBuilding: false, insideDungeon: state.mode === 'dungeon', buildingKey: 0, dungeonDay: rolledDayOf(state.location) }),
    forceExitToExterior: () => {
      moves.push('out');
      state.mode = 'exterior';
      state.location = null;
    },
    startInDungeon: async () => {
      moves.push('in');
      return enter();
    },
    setPlayerLocalPosition: (spot) => moves.push(spot),
  };
  const playerEntity = { anchorPosition: anchor };
  const nothing = () => {};
  const recall = recallOn({
    modes, playerEntity, teleportPlan, standsInAnchorsLayout, rolledDayOf, dungeonDays: host,
    worldMoveBusy: () => false, arenaBouts: { holds: () => false }, ARENA_TEXT: {}, CARAVAN_TEXT: {}, madeRuleHere: () => null, madeSay: nothing,
    playerTravelPixel: () => PIXEL, townTalk: { say: (line) => moves.push(line) }, wildTeleportRefused: () => false, veilRefused: () => false,
    anchorLanding: (a) => [...a.local], cam: { yaw: 0, pitch: 0, pos: [0, 0, 0] }, surfacePlayer: nothing, routByJump: nothing, cacheExteriorScene: nothing,
    _teleportToPixel: async () => moves.push('jump'), caravanDoorLanding: () => null, player: { eyeAt: () => [0, 0, 0], spawn: nothing }, walkMode: true,
    playerSpawned: true, ohAbyss: null, restoreExteriorScene: nothing,
  });
  return { recall, moves, state, playerEntity };
}

test('an anchor set in a dungeon past the Bay keeps the roll its layout was laid from; one on the map id\'s own layout keeps none', () => {
  assert.deepEqual(anchorOn(YESTERDAY).dungeon, { whole: true, dayRoll: YESTERDAY });
  assert.deepEqual(anchorOn(null).dungeon, { whole: true });
});

test('another day\'s layout on the anchor\'s pixel is another interior', () => {
  const here = (dungeonDay) => ({ insideBuilding: false, insideDungeon: true, buildingKey: 0, pixel: PIXEL, dungeonDay });
  assert.equal(isSameInterior(anchorOn(YESTERDAY), here(TODAY - 1)), true);
  assert.equal(isSameInterior(anchorOn(YESTERDAY), here(TODAY)), false);
  assert.equal(isSameInterior(anchorOn(YESTERDAY), here(null)), false, 'the map id\'s own layout is no day\'s');
  assert.equal(isSameInterior(anchorOn(null), here(null)), true);
  assert.equal(isSameInterior(anchorOn(null), here(undefined)), true, 'a Bay dungeon, as before');
  assert.equal(isSameInterior(anchorOn(null), here(TODAY)), false, 'an anchor from before the rolls');
});

test('a Recall from outside on a later day lands on the anchor\'s spot in the layout it was set in', async () => {
  const { recall, moves, state, playerEntity } = await recallWorld(anchorOn(YESTERDAY));
  await recall();
  assert.deepEqual(moves, ['jump', 'in', [...SPOT]]);
  assert.equal(rolledDayOf(state.location), TODAY - 1);
  assert.equal(playerEntity.anchorPosition, null, 'consumed');
});

test('a Recall from inside the same dungeon on today\'s layout leaves it and comes into the anchor\'s', async () => {
  const { recall, moves, state } = await recallWorld(anchorOn(YESTERDAY), { inside: true });
  assert.equal(rolledDayOf(state.location), TODAY);
  await recall();
  assert.deepEqual(moves, ['out', 'jump', 'in', [...SPOT]]);
  assert.equal(rolledDayOf(state.location), TODAY - 1);
});

test('a Recall within the layout the anchor was set in moves the player there and no more', async () => {
  const { recall, moves } = await recallWorld(anchorOn({ day: TODAY, roll: lairRoll(5) }), { inside: true });
  await recall();
  assert.deepEqual(moves, [[...SPOT]]);
});

test('a Recall into a dungeon a quest holds on another layout stands the player at its entrance, never at a spot of a layout that is not there', async () => {
  const { recall, moves, state } = await recallWorld(anchorOn(YESTERDAY), { quest: { day: TODAY - 4, roll: lairRoll(2) } });
  await recall();
  assert.equal(rolledDayOf(state.location), TODAY - 4);
  assert.deepEqual(moves, ['jump', 'in']);
});
