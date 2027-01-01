// The game server's count of a character's lock picks (game-server/src/acts.js, seatPicks.js): a lock counts once in
// the room's life whatever the seat, only the room's own relock lets it count again, the picks that snapped on it count
// with it up to the lockpicks the record holds, and a dungeon's locked chests and crates count too.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { ActGate, ACT_REACH_M, PICK_DUE_MS, PICKS_DUE_MAX, pickLot } from '../../game-server/src/acts.js';
import { picksOf, snapsOwed, relocked } from '../../game-server/src/seatPicks.js';
import { RoomTable, Room } from '../../game-server/src/rooms.js';
import { seatPlayer, seatFrame } from '../../game-server/src/seats.js';
import { boxLockOf, loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { ActionSystem, MAGIC_LOCK_THRESHOLD } from '../../src/world/actionSystem.js';
import { ACTION_FLAGS } from '../../src/world/rdbLayout.js';
import { Collider } from '../../src/player/collider.js';
import { lockpicks } from '../../src/systems/lockpick/lockpickItem.js';
import { searchableKind, searchLockValue, SEARCH_KINDS } from '../../src/systems/searchables.js';
import { roomKeyFor } from '../../src/net/online.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { SKILLS } from '../../src/systems/skills.js';

const ARENA2 = process.env.ARENA2_PATH;
const AT = [0, 1, 0];
const CI = 'r00000000000000000a01';

/** A room's graph of stand-in doors: `locked` (5) beside the body, `far` (5) out of reach, `open` with no lock, and a
 *  door keyed as a dungeon's graph keys it. */
function doors() {
  const door = (key, lock, x) => ({ key, state: 'start', aabb: { min: [x - 1, 0, -1], max: [x + 1, 3, 1] }, currentLockValue: lock });
  const objects = new Map([door('locked', 5, 1), door('far', 5, 100), door('open', 0, 1), door('magic', MAGIC_LOCK_THRESHOLD, 1), door('act:0:5', 5, 1)].map((o) => [o.key, o]));
  for (let i = 0; i < PICKS_DUE_MAX + 1; i++) objects.set(`d${i}`, door(`d${i}`, 5, 1));
  return { objects, reachedBy: () => [], applyRemote() {} };
}
const off = (key) => [{ key, state: 'start', t: 1, lock: 0 }];
const lockOn = (key) => [{ key, state: 'start', t: 1, lock: 5 }];
const BOXES = new Map([['0:7', { lock: 6, aabb: { min: [1, 0, -1], max: [2, 1, 1] } }], ['3:9', { lock: 2, aabb: { min: [60, 0, 0], max: [61, 1, 1] } }]]);

test('picks: a lock counts once a character in the room, whatever its seat; a record that locks it again is no new pick', () => {
  const actions = doors();
  const lot = pickLot();
  const first = new ActGate(actions, { lot });
  assert.equal(first.admit(off('locked'), { at: AT, sole: true, nowMs: 0 }).picked, 1);
  actions.objects.get('locked').currentLockValue = 5;
  const again = new ActGate(actions, { lot });
  assert.deepEqual(again.admit(off('locked'), { at: AT, sole: true, nowMs: 0 }), { admitted: off('locked'), refused: [], picked: 0, snaps: 0, again: 1 }, 'a new seat of the same character');
  actions.objects.get('locked').currentLockValue = 5;
  const other = new ActGate(actions, { lot: pickLot() });
  assert.equal(other.admit(off('locked'), { at: AT, sole: true, nowMs: 0 }).picked, 1, 'another character picks it once too');
  assert.equal(new ActGate(actions).lot.locks.size, 0, 'a gate with no lot keeps its own');
});

test("picks: only the room's own LockDoor, or CloseDoor's return to a starting lock, lets a lock count again", async () => {
  const actions = new ActionSystem(new Collider(() => -Infinity));
  actions.toggleDoor = () => {};
  const room = new Room('dungeon:m1', { collider: null, actions });
  await room.ready;
  const lot = picksOf(room, { account: 'a', ci: CI });
  const mark = () => ['k1', 'k2', 'k3'].forEach((k) => lot.locks.add(k));
  mark();
  actions._doorVerb({ key: 'k1', actionFlag: ACTION_FLAGS.LockDoor, currentLockValue: 0 });
  actions._doorVerb({ key: 'k2', actionFlag: ACTION_FLAGS.LockDoor, currentLockValue: 3 });
  assert.deepEqual([...lot.locks].sort(), ['k2', 'k3'], 'a LockDoor on an unlocked door; one already locked locks nothing again');
  actions._doorVerb({ key: 'k3', actionFlag: ACTION_FLAGS.CloseDoor, state: 'end', startingLockValue: 4, currentLockValue: 0 });
  actions._doorVerb({ key: 'k2', actionFlag: ACTION_FLAGS.CloseDoor, state: 'end', startingLockValue: 0, currentLockValue: 0 });
  assert.deepEqual([...lot.locks], ['k2'], 'a CloseDoor that locks; one whose door starts unlocked locks nothing');
  const b = picksOf(room, { account: 'b', ci: null });
  b.locks.add('k2');
  relocked(room, 'k2');
  assert.deepEqual([lot.locks.size, b.locks.size], [0, 0], 'every character');
});

test('picks: the snaps a pick frame names count with their door when its lock comes off, while fresh, and for no door already counted', () => {
  const actions = doors();
  const gate = new ActGate(actions);
  const pick = (k, sn, nowMs = 0) => gate.pick({ k, sn, b: false }, { at: AT, nowMs });
  assert.deepEqual(pick('locked', 3), { picked: 0, snaps: 0 }, 'a door counts by its record');
  assert.deepEqual(gate.admit(off('locked'), { at: AT, sole: true, nowMs: 100 }), { admitted: off('locked'), refused: [], picked: 1, snaps: 3, again: 0 });
  pick('locked', 4);
  actions.objects.get('locked').currentLockValue = 5;
  assert.equal(gate.admit(off('locked'), { at: AT, sole: true, nowMs: 100 }).snaps, 0, 'a door counted already');
  pick('far', 2);
  assert.equal(gate.admit(off('far'), { at: AT, sole: true, nowMs: 0 }).refused.length, 1);
  pick('d0', 2, 0);
  assert.deepEqual(gate.admit(off('d0'), { at: AT, sole: true, nowMs: PICK_DUE_MS + 1 }).snaps, 0, 'stale');
  pick('open', 6);
  gate.admit(lockOn('open'), { at: AT, sole: true, nowMs: 0 });
  actions.objects.get('open').currentLockValue = 5;
  assert.deepEqual(gate.admit(off('open'), { at: AT, sole: true, nowMs: 0 }).snaps, 0, 'snaps named while the door was unlocked');
  pick('magic', 6);
  pick('ghost', 9);
  assert.deepEqual([gate.due.has('magic'), gate.due.has('ghost')], [false, false], 'a magic lock has no pick to wait on, and no such door');
  const many = new ActGate(doors());
  for (let i = 0; i < PICKS_DUE_MAX; i++) many.pick({ k: `d${i}`, sn: i + 1, b: false }, { at: AT, nowMs: 0 });
  assert.equal(many.admit(off('d1'), { at: AT, sole: true, nowMs: 0 }).snaps, 2, `${PICKS_DUE_MAX} doors wait at once`);
  many.pick({ k: 'd1', sn: 9, b: false }, { at: AT, nowMs: 0 });
  assert.equal(many.due.has('d1'), false, 'a door counted waits for nothing');
  many.pick({ k: `d${PICKS_DUE_MAX}`, sn: 1, b: false }, { at: AT, nowMs: 0 });
  many.pick({ k: 'far', sn: 1, b: false }, { at: AT, nowMs: 0 });
  assert.deepEqual([...many.due.keys()], ['d2', 'd3', `d${PICKS_DUE_MAX}`, 'far'], 'past the most, the oldest goes');
});

test('picks: a chest or a crate counts on its pick frame, from a body within reach of a lock the level gives it, once a character', () => {
  const gate = new ActGate(doors(), { boxes: BOXES });
  const pick = (k, at = AT, g = gate) => g.pick({ k, sn: 2, b: true }, { at, nowMs: 0 });
  assert.deepEqual(pick('0:7', null), { picked: 0, snaps: 0 }, 'a seat with no position');
  assert.deepEqual(pick('0:7'), { picked: 1, snaps: 2 });
  assert.deepEqual(pick('0:7'), { picked: 0, snaps: 0, again: 1 }, 'once');
  assert.deepEqual(pick('3:9'), { picked: 0, snaps: 0 }, 'out of reach');
  assert.deepEqual(pick('3:9', [60 - ACT_REACH_M + 0.5, 0, 0]), { picked: 1, snaps: 2 }, 'within reach');
  assert.deepEqual(pick('5:5'), { picked: 0, snaps: 0 }, 'no locked box there');
  assert.deepEqual(pick('0:7', AT, new ActGate(doors(), { boxes: BOXES, lot: gate.lot })), { picked: 0, snaps: 0, again: 1 }, 'a new seat');
  assert.deepEqual(pick('0:7', AT, new ActGate(doors())), { picked: 0, snaps: 0 }, 'a level with no boxes');
});

test('picks: the snaps that count are held to the most lockpicks a record of the character held in the room', () => {
  const lot = pickLot();
  assert.equal(snapsOwed(lot, { items: [lockpicks(3)] }, 5), 3);
  assert.equal(snapsOwed(lot, { items: [lockpicks(3)] }, 5), 0, 'all three spent');
  assert.equal(snapsOwed(lot, { items: [lockpicks(5)] }, 1.7), 1, 'a record with more');
  assert.equal(snapsOwed(lot, { items: [lockpicks(2)] }, 4), 1, 'a record with fewer: the most it held stands');
  assert.equal(snapsOwed(pickLot(), null, 4), 0, 'no record, no lockpicks');
});

test('picks: a reseated character counts no lock its last seat counted, its snaps go on against one bound, and each is declined in the log', async () => {
  const lines = [];
  const rooms = new RoomTable({ placeOf: () => ({ collider: new Collider(() => -Infinity), actions: doors(), boxes: BOXES }), onEvent: () => {}, log: () => {} });
  const closed = [];
  const conn = { send() {}, close: (code, why) => closed.push(why), open: () => true };
  const seatIn = async () => {
    const seat = seatPlayer({ rooms, conn, roomKey: 'dungeon:m123', who: { s: 'acct', n: 'Tester', rc: 1, ci: CI }, hello: { tok: 't' }, log: (l) => lines.push(l), clock: () => 0 });
    await seat.welcomed;
    seat.sheet = { items: [lockpicks(3)] };
    seat.shadow.anchored = true;
    seat.shadow.motor.pos = [...AT];
    return seat;
  };
  const seat = await seatIn();
  rooms.get('dungeon:m123').foes = {};
  const uses = (s) => s.events.held.get(SKILLS.Lockpicking)?.n ?? 0;
  seatFrame(rooms, seat, JSON.stringify({ t: 'pick', k: '0:7', b: 1, sn: 2 }));
  assert.equal(uses(seat), 3, 'the chest and its two snaps');
  seatFrame(rooms, seat, JSON.stringify({ t: 'pick', k: 'act:0:5', sn: 5 }));
  seat.shadow.act(off('act:0:5'), true);
  assert.equal(uses(seat), 3 + 1 + 1, 'the door and the one lockpick left of three');
  const declined = () => lines.filter((l) => l.startsWith('uses: ')).map((l) => l.replace(/^.* earned no credit for /, ''));
  assert.deepEqual(declined(), ['snaps past its lockpicks']);
  rooms.leave('dungeon:m123', seat, 0);
  const next = await seatIn();
  assert.equal(next.shadow.gate.lot, seat.shadow.gate.lot, "the room keeps the character's picks");
  rooms.get('dungeon:m123').level.actions.objects.get('act:0:5').currentLockValue = 5;
  next.shadow.act(off('act:0:5'), true);
  assert.equal(uses(next), 0, 'the door counts not again');
  assert.deepEqual(declined(), ['snaps past its lockpicks', 'a lock it picked before']);
  rooms.leave('dungeon:m123', next, 0);
  const third = await seatIn();
  seatFrame(rooms, third, JSON.stringify({ t: 'pick', k: '0:7', b: 1, sn: 2 }));
  assert.equal(uses(third), 0, 'nor the chest');
  assert.deepEqual(declined(), ['snaps past its lockpicks', 'a lock it picked before', 'a lock it picked before']);
  seatFrame(rooms, third, JSON.stringify({ t: 'pick', k: '0:7', b: 2, sn: 2 }));
  assert.deepEqual(closed, ['bad pick']);
});

test('picks: the server reads a placement as a chest or crate locked as the page locks it', () => {
  const chest = { modelIdNum: 41811, position: 7 };
  const at = (mapId, p, bi = 0) => searchLockValue(p.action ? null : searchableKind(p.modelIdNum), `d${mapId}`, `${bi}:${p.position}`);
  let locked = 0;
  for (let mapId = 1; mapId < 60; mapId++) {
    for (const p of [chest, { modelIdNum: 41815, position: 9 }, { modelIdNum: 41315, position: 3 }]) {
      assert.equal(boxLockOf(p, 2, mapId), at(mapId, p, 2));
      if (boxLockOf(p, 2, mapId) > 0) locked++;
    }
    assert.equal(boxLockOf({ ...chest, action: { actionFlag: 1 } }, 2, mapId), 0, "a model with an action is the action's");
  }
  assert.ok(locked > 10 && locked < 60, `${locked} of 120 chests and crates locked`);
  assert.equal(boxLockOf({ modelIdNum: 41315, position: 3 }, 0, 1), 0, 'a coffin has no lock');
});

test('picks: a dungeon level holds its locked chests and crates, each one the page locks', { skip: !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false }, () => {
  // A cemetery or a castle may hold none, so the walk takes the Bay's dungeons in turn until two hold some.
  const files = loadGameFiles(ARENA2);
  const keyOf = (loc) => roomKeyFor({ mode: 'dungeon', mapId: loc.mapTableData.mapId, size: dungeonRoomSize(dungeonLocationFor(loc, { online: true })) });
  let [walked, seen, boxes, lockable] = [0, 0, 0, 0];
  for (let region = 0; region < files.maps.regionCount && seen < 2 && walked < 60; region++) {
    for (const index of files.maps.getRegion(region)?.mapIdLookup?.values() ?? []) {
      const loc = files.maps.getLocation(region, index);
      const level = loc?.hasDungeon ? dungeonLevel(files, keyOf(loc)) : null;
      if (!level) continue;
      walked++;
      const mapId = level.location.mapTableData.mapId;
      for (const [bi, b] of level.dungeon.blocks.entries()) {
        for (const p of b.layout.placements) {
          if (p.action || !SEARCH_KINDS[searchableKind(p.modelIdNum)]?.lockable) continue;
          lockable++;
          const box = level.boxes.get(`${bi}:${p.position}`);
          const lock = searchLockValue(searchableKind(p.modelIdNum), `d${mapId}`, `${bi}:${p.position}`);
          if (box) assert.ok(box.lock === lock && box.aabb.min.length === 3, `${level.roomKey} ${bi}:${p.position}`);
        }
      }
      boxes += level.boxes.size;
      if (level.boxes.size) seen++;
      if (seen >= 2 || walked >= 60) break;
    }
  }
  assert.ok(seen > 0, `${boxes} locked of ${lockable} chests and crates in ${walked} dungeons`);
});
