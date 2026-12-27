// A Wild Zone fighter's count, carried into the next cell. Once the player's report has anchored it, the count is the
// player's own health, so the next cell takes its whole as well as its health. A cell's own whole is a level's default
// (siegeRef.js siegeVitality), far below a grown character's, and a count above it would be cut to it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { newWildRef, wildZone, wildCarry, wildCarryOf, WILD_REF } from '../../src/net/wild/wildRef.js';
import { siegeVitality, SIEGE_UNITS_PER_M } from '../../src/net/siege/siegeRef.js';
import { takeHealthReport, PVP_HEALTH_MAX } from '../../src/net/siege/refereeHealthShare.js';
import { worldRoom, PIXEL_UNITS, SOCIAL_ROOM } from '../../src/net/wire.js';
import { fakeRooms } from '../fakeRoom.mjs';

const LV = 40;
const T0 = 10_000_000;
const SPOT = { x: 1000, y: 0, z: 1000 };
const roomWith = (carry, now) => {
  const st = newWildRef();
  wildZone(st, 'acct-b', { id: 'peer-b', lv: LV, carry }, true, SPOT, now);
  return st.fighters.get('acct-b');
};
/** A fighter anchored at `hp` of 1000 by its own report, struck by a player just now (so in a fight), and its carry as
 *  the hub keeps it. */
function anchoredCarry(hp) {
  const st = newWildRef();
  wildZone(st, 'acct-b', { id: 'peer-b', lv: LV }, true, SPOT, T0);
  const f = st.fighters.get('acct-b').f;
  takeHealthReport(f, { report: 1, share: hp * 10, max: 1000, seen: [] }, T0, { sourced: true });
  f.share.playerBlowAt = T0;
  assert.deepEqual([f.hp, f.max, f.share.heard], [hp, 1000, true], 'the count is the player\'s own health');
  return wildCarryOf(JSON.parse(JSON.stringify(wildCarry(st, 'acct-b', T0 + 100))));
}

test('WILD-CARRY-WHOLE: an anchored count keeps its whole and its health in the next cell - whole, above the cell\'s default and below it - and a flagged report there of the same health changes nothing; an unanchored count, a stale word and a whole past the pool\'s most keep the room\'s law (mutants: the whole uncarried; the anchor unread; no most; a whole carry left at the default)', () => {
  const room = siegeVitality(LV);
  assert.ok(room < 500, `the cell's own whole (${room}) is below the counts carried here`);
  for (const hp of [1000, 900, 500, 300]) {
    const x = roomWith(anchoredCarry(hp), T0 + 200);
    assert.deepEqual([x.f.hp, x.f.max], [hp, 1000], `${hp}/1000 carried: the next cell counts ${hp}/1000`);
    assert.equal(x.f.share.playerBlowAt, T0, 'and it is still in the fight');
    takeHealthReport(x.f, { report: 2, share: hp * 10, max: 1000, seen: [] }, T0 + 300, { sourced: true });
    assert.deepEqual([x.f.hp, x.f.max], [hp, 1000], 'its next report, flagged and in the fight, is no loss and asks no heal');
  }
  assert.equal(roomWith(anchoredCarry(500), T0 + 200).struckAt, T0 + 100, 'a wounded count is a struck one');
  const unheard = { ...anchoredCarry(900), heard: false };
  const plain = roomWith(unheard, T0 + 200);
  assert.deepEqual([plain.f.hp, plain.f.max, plain.f.share.heard], [room, room, false], 'an unanchored count is the room\'s own: its whole stays the room\'s');
  const stale = roomWith(anchoredCarry(900), T0 + 100 + WILD_REF.mendMs);
  assert.deepEqual([stale.f.hp, stale.f.max, stale.f.share.heard], [room, room, false], 'a word older than the mend: the count starts again');
  const huge = roomWith({ ...anchoredCarry(900), hp: 99_999, max: 99_999 }, T0 + 200);
  assert.deepEqual([huge.f.hp, huge.f.max], [PVP_HEALTH_MAX, PVP_HEALTH_MAX], 'never past the pool\'s most');
});

const PX = 400, PY = 120, CELL = worldRoom(PX, PY), NEXT = worldRoom(PX + 16, PY);
const BASE = { x: PX * PIXEL_UNITS + 16384, z: (499 - PY) * PIXEL_UNITS + 16384 };
const M = SIEGE_UNITS_PER_M;
const P = (x) => ({ x: BASE.x + x * M, y: 0, z: BASE.z, yaw: 0, pitch: 0 });
const W = (x) => [BASE.x + x * M, 0, BASE.z];
const LOOK = { race: 'Nord', gender: 'male', faceIndex: 0, items: [] };
const CI = { 'peer-0001': 'r00000000000000000a02', 'peer-0002': 'r00000000000000000a01' };

test('WILD-CARRY-WHOLE THE RELAY: a fighter struck in one cell steps into the next over the real door - the hub keeps its carry, the next cell takes it - and the count there is the one it left, whole and health; its report there changes nothing (mutant: the whole uncarried)', async () => {
  const realNow = Date.now;
  let clock = 1_800_000_000_000;
  Date.now = () => clock;
  try {
    const world = fakeRooms({ now: () => clock });
    const hub = world.room(SOCIAL_ROOM), here = world.room(CELL), next = world.room(NEXT);
    const join = async (room, id, x) => {
      const ws = room.connect();
      await room.hello(ws, id, P(x), { lv: 10, look: LOOK, rc: 1, ci: CI[id] });
      await room.raw(ws, JSON.stringify({ t: 'wild', data: { k: 'zone', z: 1 } }));
      return ws;
    };
    const a = await join(here, 'peer-0001', -1), b = await join(here, 'peer-0002', 1);
    clock += 300;
    await here.raw(b, JSON.stringify({ t: 'vit', n: 1, s: 9000, x: 1000, seen: [] }));
    clock += 300;
    await here.raw(a, JSON.stringify({ t: 'wild', data: { k: 'strike', to: 'peer-0002', n: 1, by: 'melee', p: W(-1), d: 999 } }));
    const left = here.room._wildRef.fighters.get('acct-peer-0002').f;
    assert.equal(left.max, 1000, 'anchored at the player\'s whole');
    assert.ok(left.hp < 900 && left.hp > siegeVitality(10), `struck, and still above the cell's default (${left.hp})`);
    const kept = () => hub.room._wildVits?.get('acct-peer-0002');
    for (let i = 0; i < 200 && kept()?.hp !== left.hp; i++) await new Promise((r) => setTimeout(r, 1));
    assert.equal(kept()?.hp, left.hp, 'the hub keeps the count as it was left');
    clock += 300;
    const b2 = await join(next, 'peer-0002', 1);
    const there = next.room._wildRef.fighters.get('acct-peer-0002').f;
    assert.deepEqual([there.hp, there.max, there.share.heard], [left.hp, 1000, true], 'the next cell counts what the last one left');
    clock += 300;
    await next.raw(b2, JSON.stringify({ t: 'vit', n: 2, s: left.hp * 10, x: 1000, seen: [] }));
    assert.deepEqual([there.hp, there.max], [left.hp, 1000], 'and the player\'s report of the same health there changes nothing');
  } finally {
    Date.now = realNow;
  }
});
