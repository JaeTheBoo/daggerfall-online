// What a client must agree on with the server's loot (game-server/src/loot.js). The room's champion and elite marks
// ride the foes stream, so a client built at another level rolls each body's list as the server does. A pile is
// reached from where a client sees it. And a foe's kit is the same on the server as on an online page.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { floorLanding } from '../../src/player/enterExit.js';
import { TREASURE_ACTIVATION_DISTANCE } from '../../src/player/activate.js';
import { dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import * as RL from '../../src/systems/roomLoot.js';
import { skip, files, PARITY, CLOCK, seeded, seatAt, roomFoes, kill, take, claimOf, fixture } from './gsLootSeats.mjs';

/** A dungeon whose elite pick differs between a seat at level 1 and one at level 20, among foes of one kind. */
const MARKS_ROOM = 'dungeon:m114723151';
const MARKS = { PARITY_LEVEL: '1', PARITY_CLIENT_LEVEL: '20', PARITY_BODIES: '18,19' };

test('loot: the room\'s marks ride the foes stream - each foe\'s on its first record and on every full frame - and its bodies\' loot is rolled with them', { skip }, async () => {
  const { foes } = await roomFoes(PARITY, { level: 9 });
  const champion = foes.foes.find((f) => foes.loot.markOf(f).champion !== null);
  assert.ok(champion, 'the room marks a champion (guard)');
  const first = foes._record(champion, 1000, false);
  assert.deepEqual([first.z, first.cp], [0, foes.loot.markOf(champion).champion], 'its first record says its marks');
  champion.ai.feet[0] += 1;
  const moved = foes._record(champion, 1050, false);
  assert.ok(moved && moved.z === undefined && moved.cp === undefined, 'a later record does not');
  const full = foes._record(champion, 1100, true);
  assert.deepEqual([full.z, full.cp], [0, first.cp], 'a full frame says them again');
  const { foes: low } = await roomFoes(MARKS_ROOM, { level: 1 });
  const elite = low.foes[18];
  assert.equal(low._record(elite, 1000, false).z, 1, 'an elite\'s record says so');
  assert.equal(low._record(low.foes[19], 1000, false).z, 0, 'and a plain foe\'s that it is none');
  const seat = seatAt([0, 0, 0], { level: 1 });
  low.loot.players = new Map([[seat.account, seat]]);
  kill(low, 18, seat);
  const holder = low.loot.boxes.get('corpse:18').holder.foe;
  assert.equal(low.loot.markOf(holder).elite, true, 'the body holds the mark it streamed');
});

for (const past of [false, true]) {
  test(`loot: a client built at another level takes the room's marks off the stream, and each body's list and signature are the server's, ${past ? 'with the dungeon past the Bay' : 'in a Bay dungeon'}`, { skip, timeout: 60_000 }, async () => {
    const server = await fixture('server', MARKS_ROOM, past, '', MARKS);
    const client = await fixture('client', MARKS_ROOM, past, JSON.stringify(server), MARKS);
    assert.ok(server.rows.some((r) => r.rec.mark.z === 1), 'the server streams an elite (guard)');
    assert.ok(client.rows.every((r, i) => r.marks[0] !== (server.rows[i].rec.mark.z === 1)), 'which the client\'s own pick at its level differs from on each (guard)');
    assert.ok(client.rows.every((r, i) => r.own !== server.rows[i].h), 'and its own marks roll other lists (guard)');
    for (const [i, row] of server.rows.entries()) {
      assert.equal(client.rows[i].h, row.h, `${row.canon}: one signature`);
      assert.deepEqual(client.rows[i].items, row.items, `${row.canon}: one list`);
    }
    if (past) return;
    // the client's take, named by its own signature, is granted
    const { foes } = await roomFoes(MARKS_ROOM, { level: 1 });
    const seat = seatAt([0, 0, 0], { level: 1 });
    foes.loot.players = new Map([[seat.account, seat]]);
    for (const [i, row] of server.rows.entries()) {
      kill(foes, Number(row.canon.slice(7)), seat);
      assert.deepEqual(foes.loot.boxes.get(row.canon).terms, row.terms, `${row.canon}: the fixture's terms (guard)`);
      const n = RL.pieceCount(row.items[0]);
      const mine = take(seat, 0, n);
      assert.deepEqual(foes.loot.claim(seat, claimOf(foes, row.canon, { q: [mine], h: client.rows[i].h })), [[mine.id, n]], `${row.canon}: granted`);
    }
  });
}

/** Seven piles the room's sight line once refused from every spot a client saw them from. */
const SEEN_PILES = [
  ['dungeon:m649114294', 0],
  ['dungeon:m58884086', 4],
  ['dungeon:m1504827544.m', 3],
  ['dungeon:m603027729', 1],
  ['dungeon:m943166774', 14],
  ['dungeon:m495160730.m', 6],
  ['dungeon:m183708722.m', 1],
];
/** A client's eye over its feet, as it sees a pile to open it. */
const EYE_M = 1.6;

test('loot: a pile is reached from every spot a client sees it from, its line drawn chest-high to over the pile', { skip, timeout: 120_000 }, async () => {
  const clear = (collider, from, to) => {
    const d = to.map((x, i) => x - from[i]);
    const len = Math.hypot(...d);
    return !(collider.raycast(from, d.map((x) => x / len), len) < len - 0.05);
  };
  for (const [key, n] of SEEN_PILES) {
    const level = dungeonLevel(files, key);
    assert.ok(level, `${key} builds (guard)`);
    const foes = new RoomFoes({ level, rolls: seeded() });
    foes.loot.clock = () => CLOCK;
    await foes.stand(8);
    const box = foes.loot.boxes.get(`loot:${n}`);
    const at = box.holder.pos;
    const seat = seatAt([0, 0, 0], { level: 8 });
    let seen = 0;
    const refused = [];
    for (const r of [1.2, 2, 2.8]) {
      for (let k = 0; k < 12; k++) {
        const a = (k * Math.PI) / 6;
        const feet = floorLanding(level.collider, [at[0] + Math.sin(a) * r, at[1] + 1.5, at[2] + Math.cos(a) * r]);
        if (!feet || !Number.isFinite(feet[1]) || Math.abs(feet[1] - at[1]) > 2.5) continue;
        const eye = [feet[0], feet[1] + EYE_M, feet[2]];
        if (Math.hypot(...at.map((x, i) => x - eye[i])) > TREASURE_ACTIVATION_DISTANCE || !clear(level.collider, eye, at)) continue;
        seen++;
        seat.shadow.motor.pos = feet;
        const why = foes.loot.refusal(seat, box);
        if (why) refused.push(`${feet.map((x) => x.toFixed(2))}: ${why}`);
      }
    }
    assert.ok(seen > 0, `${key} loot:${n}: a client sees it from somewhere (guard)`);
    assert.deepEqual(refused, [], `${key} loot:${n}: reached from the ${seen} spots a client sees it from`);
  }
});

test('loot: a few foes\' kit on the server is an online client\'s - Foraging and the Items mod are installed on both', { skip, timeout: 60_000 }, async () => {
  const server = await fixture('kit', PARITY, false, '', { PARITY_SIDE: 'server' });
  const client = await fixture('kit', PARITY, false, '', { PARITY_SIDE: 'client' });
  assert.ok(server.rows.length > 2 && server.rows.some((r) => r.items.length), 'foes with a kit (guard)');
  assert.deepEqual(client.rows, server.rows);
});
