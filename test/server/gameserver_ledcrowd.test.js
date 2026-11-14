// A crowded cell of the open world (game-server/src/restEncounters.js recordsBySeat, foes.js seatFrame, rooms.js
// _tellFoes). A cell is thirteen kilometres wide and a town's whole crowd stands in one room of the server, so the
// room holds far more held foes than one frame carries, and each seat is told its own and the others' near its body.
// A walled room keeps one frame for every seat, and a frame's worth of encounters.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loadGameFiles, dungeonLevel, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { Room } from '../../game-server/src/rooms.js';
import { LED_ROOM_FOES_MAX, LED_TOLD_M, LED_ORPHAN_BODY_MS, ASKED_STANDING_MAX, LED_ASKED_STANDING_MAX } from '../../game-server/src/restEncounters.js';
import { SHARED_FOES_MAX, XF_STANDING, XF_WHOLE } from '../../src/systems/dungeon/roomEncounters.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const CELL = 'world:12,27';
const CEMETERY = 'dungeon:m131233';
const HERE = [10000, -3, 21800];
const RAT = 0;

const seatAt = (pos, account) => {
  const sent = [];
  return { rid: `rid-${account}`, account, ci: null, name: account, sheet: null, level: 5, shadow: { anchored: true, motor: { pos: [...pos] } }, send: (f) => sent.push(f), sent };
};
async function cell() {
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} });
  await foes.stand(5);
  return foes;
}
const ask = (n, p) => ({ n, t: RAT, p: [...p], y: null, gender: 'unspecified', passive: false, led: true });
const at = (dx, dz = 0) => [HERE[0] + dx, HERE[1], HERE[2] + dz];
const kill = (foes, seat, f) => {
  f.entity.health = 0.001;
  for (let t = 4000; !f.dead && t < 60_000; t += 1000) foes.hit(seat, { i: f.i, kind: 'melee', dmg: 0, xs: true }, t);
  assert.equal(f.dead, true);
};
/** The held foes `seat` is told by the room's frame at `nowMs`, by their numbers. */
const toldTo = (foes, seat, nowMs, full = true) => {
  const data = foes.frame(nowMs, full);
  return data ? (foes.seatFrame(data, seat)?.x ?? []).map((r) => r.i) : [];
};

test('a crowded cell: the room stands a foe for each of sixty seats, past what one frame carries, and each seat still has its own most', { skip: !files }, async () => {
  const room = await cell();
  assert.ok(LED_ROOM_FOES_MAX > SHARED_FOES_MAX * 8, 'a cell holds many frames’ worth');
  assert.equal(room.rest.most, LED_ROOM_FOES_MAX);
  const seats = Array.from({ length: 60 }, (_, k) => seatAt(at(k * 5), `acct-${k}`));
  for (const [k, seat] of seats.entries()) assert.ok(await room.askStand(seat, ask(1, at(k * 5)), 1000).stood, `seat ${k} has its foe`);
  assert.equal(room.rest.size, 60);
  // one seat's own most in a room with no walls is a raid's worth, asked over the seconds a raid stands in
  const one = seats[0];
  for (let n = 2; n <= LED_ASKED_STANDING_MAX; n++) assert.ok(await room.askStand(one, ask(n, at(0)), 1000 + n * 1000).stood, `its foe ${n}`);
  assert.equal(room.askStand(one, ask(99, at(0)), 100_000).refused, 'the asker has its most standing');
  // a walled room holds one frame's worth, as it did, and one seat's most there is a pack's
  const walled = new RoomFoes({ level: dungeonLevel(files, CEMETERY), log: () => {} });
  assert.equal(walled.rest.most, SHARED_FOES_MAX);
  assert.deepEqual([walled.rest.askedMost, ASKED_STANDING_MAX < LED_ASKED_STANDING_MAX], [ASKED_STANDING_MAX, true]);
});

test('a crowded cell: a seat is told its own held foes and the others’ within LED_TOLD_M, the nearest first, never more than a frame carries', { skip: !files }, async () => {
  const room = await cell();
  const me = seatAt(at(0), 'acct-me');
  const mine = await room.askStand(me, ask(1, at(2)), 1000).stood;
  const near = seatAt(at(40), 'acct-near');
  const theirs = await room.askStand(near, ask(1, at(40)), 1000).stood;
  const edge = seatAt(at(LED_TOLD_M - 1), 'acct-edge');
  const atEdge = await room.askStand(edge, ask(1, at(LED_TOLD_M - 1)), 1000).stood;
  const far = seatAt(at(LED_TOLD_M + 50), 'acct-far');
  const farFoe = await room.askStand(far, ask(1, at(LED_TOLD_M + 50)), 1000).stood;
  assert.deepEqual(toldTo(room, me, 2000), [mine.i, theirs.i, atEdge.i], 'my own, then the others by how near, and none past the range');
  assert.deepEqual(toldTo(room, far, 2100), [farFoe.i, atEdge.i], 'the far seat hears its own and the one in its range');
  // a seat the server has no body for hears its own alone
  const bodiless = seatAt(at(0), 'acct-near');
  bodiless.shadow.anchored = false;
  assert.deepEqual(toldTo(room, bodiless, 2200), [theirs.i]);
  // forty more seats crowd round me: my own first, then the nearest, a frame's worth in all
  const crowd = [];
  for (let k = 0; k < 40; k++) {
    const seat = seatAt(at(3 + k), `acct-c${k}`);
    crowd.push(await room.askStand(seat, ask(1, at(3 + k)), 1000).stood);
  }
  const told = toldTo(room, me, 3000);
  assert.equal(told.length, SHARED_FOES_MAX);
  assert.equal(told[0], mine.i);
  assert.deepEqual(told.slice(1, 6), crowd.slice(0, 5).map((f) => f.i), 'the nearest first');
  assert.equal(told.includes(atEdge.i), false, 'the farthest are the ones a full frame leaves out');
  // a frame that is not full carries only what changed: nothing moved, so nobody is sent anything
  assert.equal(room.frame(3100, false), null);
  mine.ai.feet[0] += 1;
  const data = room.frame(3200, false);
  assert.deepEqual(room.seatFrame(data, me).x.map((r) => r.i), [mine.i]);
  assert.equal(room.seatFrame(data, far), null, 'a seat with nothing to hear is sent no frame');
  assert.deepEqual(room.seatFrame(data, near).x.map((r) => r.i), [mine.i], 'and one near it hears it move');
});

test('a crowded cell: a full frame never says its list is whole, a seat’s bodies come after its standing foes, and a body is told to its asker', { skip: !files }, async () => {
  const room = await cell();
  const me = seatAt(at(0), 'acct-me');
  const first = await room.askStand(me, ask(1, at(1)), 1000).stood;
  const second = await room.askStand(me, ask(2, at(2)), 1000).stood;
  kill(room, me, first);
  assert.equal(first.told ?? false, false, 'no frame has told its death yet');
  const full = room.frame(70_000, true);
  assert.deepEqual([full.xf, full.lc, 'x' in full], [XF_STANDING, 0, false], 'the room’s own frame lists no held foe');
  assert.deepEqual(room.seatFrame(full, me).x.map((r) => [r.i, r.d]), [[second.i, 0], [first.i, 1]], 'the standing first');
  assert.equal(first.told, true);
  // a walled room's full frame is one list for every seat, whole while nothing was shed
  const walled = new RoomFoes({ level: dungeonLevel(files, CEMETERY), log: () => {} });
  await walled.stand(5);
  const there = walled.frame(1000, true);
  assert.deepEqual([there.xf, Array.isArray(there.x), walled.seatFrame(there, me) === there], [XF_WHOLE, true, true]);
  // a blow's answer in the cell is the room's frame as it is
  const answer = { n: 1, k: room.key, f: [] };
  assert.equal(room.seatFrame(answer, me), answer);
});

test('a crowded cell: a body lies on after its asker’s seat leaves, for it to come back to, and goes after LED_ORPHAN_BODY_MS', { skip: !files }, async () => {
  const room = await cell();
  const me = seatAt(at(0), 'acct-me');
  const other = seatAt(at(10), 'acct-other');
  const rat = await room.askStand(me, ask(1, at(1)), 1000).stood;
  const stays = await room.askStand(other, ask(1, at(10)), 1000).stood;
  kill(room, me, rat);
  const fell = rat.killedMs;
  const canon = `enc:${rat.i}`;
  assert.equal(room.loot.boxes.has(canon), true, 'the body has its container (guard)');
  room.frame(fell + 100, true);
  // I leave and another seat stays: my body lies on
  me.left = true;
  room.ledLeft(me, false);
  assert.deepEqual([...room.rest.byId.keys()], [rat.i, stays.i]);
  room.frame(fell + LED_ORPHAN_BODY_MS - 1, true);
  assert.equal(room.rest.byId.has(rat.i), true, 'not before its time');
  room.frame(fell + LED_ORPHAN_BODY_MS, true);
  assert.deepEqual([...room.rest.byId.keys()], [stays.i], 'the body nobody is here for is gone');
  // its container is kept a while: a page that still shows the body takes what it shows
  assert.deepEqual([Number.isFinite(rat.shedWall), stays.shedWall], [true, undefined]);
  room.loot.sweep();
  assert.equal(room.loot.boxes.has(canon), true);
  // a body whose asker is still here lies as long as its page keeps it
  kill(room, other, stays);
  room.frame(stays.killedMs + LED_ORPHAN_BODY_MS * 3, true);
  assert.equal(room.rest.byId.has(stays.i), true);
});

test('a crowded cell: the room sends each welcomed seat its own frame, and a walled room’s seats the one frame', { skip: !files }, async () => {
  const foes = await cell();
  const room = new Room(CELL);
  room.foes = foes;
  const me = seatAt(at(0), 'acct-me');
  const far = seatAt(at(LED_TOLD_M * 3), 'acct-far');
  const unseated = { account: 'acct-new', send: () => assert.fail('a seat not welcomed is sent nothing') };
  for (const seat of [me, far, unseated]) room.players.set(seat.account, seat);
  const mine = await foes.askStand(me, ask(1, at(1)), 1000).stood;
  me.sent.length = far.sent.length = 0;
  room._tellFoes(foes.frame(5000, false));
  assert.deepEqual(me.sent.map((m) => [m.t, m.data.x.map((r) => r.i)]), [['foes', [mine.i]]]);
  assert.deepEqual(far.sent, [], 'nothing changed near the far seat');
  room._tellFoes(foes.frame(7000, true));
  assert.deepEqual(far.sent.map((m) => [m.t, m.data.x, m.data.xf]), [['foes', [], XF_STANDING]], 'a full frame goes to every seat');
  // a room whose foes give no frame for a seat sends the one frame
  const plain = new Room('dungeon:m1');
  plain.foes = { struck: () => ({ n: 1, f: [] }) };
  const seat = seatAt(at(0), 'acct-plain');
  plain.players.set(seat.account, seat);
  plain.answer();
  assert.deepEqual(seat.sent, [{ t: 'foes', data: { n: 1, f: [] } }]);
});
