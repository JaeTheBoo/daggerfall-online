// Under the relay's eventKills=server a world event's ledger credits the game server's kills alone, and the relay
// hands each kill to the cell the kill's room names (server/src/eventKills.js). A town raid's or a staff event's foe
// is stood in the event's cell; one chased over the cell's edge and felled in the next is told with the room it was
// stood in (game-server/src/restEncounters.js, seatEvents.js), so the event's ledger still counts it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { readGsStand } from '../../src/net/gsWire.js';
import { eventKillOf, EVENT_ROLE_PACK, EVENT_ROLE_CHIEF } from '../../src/net/eventKillLaw.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const skip = !files;
const TOWN = 'world:12,27';
const NEXT = 'world:13,27';
const HERE = [10000, -3, 21800];
const RAT = 0;
const RAID = '3:7:600';

async function cellRoom(key) {
  const foes = new RoomFoes({ level: fieldLevel(files, key), log: () => {} });
  await foes.stand(5);
  return foes;
}
/** A realm character's seat in room `key`: each seat of it goes on with the one set of carries in `store`. */
function seatIn(key, store, told) {
  const seat = { rid: `rid-${key}`, account: 'acct-me', ci: `r${'0a'.repeat(10)}`, roomKey: key, name: 'Me', sheet: null, level: 5, shadow: { anchored: true, motor: { pos: [...HERE] } }, send: () => {} };
  openSeatEvents(seat, (ev) => told.push(ev), store);
  return seat;
}
const ask = (n, more = {}) => readGsStand({ t: 'stand', n, m: RAT, p: [...HERE], ld: 1, ...more });
const kill = (foes, seat, f) => {
  f.entity.health = 0.001;
  for (let t = 4000; !f.dead && t < 60_000; t += 1000) foes.hit(seat, { i: f.i, kind: 'melee', dmg: 0, xs: true }, t);
  assert.equal(f.dead, true);
};

test('settings, event kills: a raider and a raid’s leader chased over the cell’s edge and felled in the next cell are told with the town’s cell, where the ledger is', { skip }, async () => {
  const store = new Map();
  const told = [];
  const town = await cellRoom(TOWN);
  const here = seatIn(TOWN, store, told);
  await town.askStand(here, ask(1, { ek: RAID }), 1000).stood;
  await town.askStand(here, ask(2, { ek: RAID, z: 1, rl: 1 }), 1000).stood;
  // the player walks over the edge with both at its heels: its seat leaves the town and joins the next cell
  assert.equal(town.ledLeft(here, true), 2);
  const next = await cellRoom(NEXT);
  const there = seatIn(NEXT, store, told);
  const raider = await next.askStand(there, ask(1, { ek: RAID }), 2000).stood;
  const leader = await next.askStand(there, ask(2, { ek: RAID, z: 1, rl: 1 }), 2000).stood;
  assert.deepEqual([raider.evt, leader.evt.r], [{ k: RAID, r: EVENT_ROLE_PACK }, EVENT_ROLE_CHIEF], 'carried with their tags');
  kill(next, there, raider);
  kill(next, there, leader);
  const kills = told.filter((ev) => ev.k === 'kill');
  assert.deepEqual(kills.map((ev) => [ev.e, ev.r, ev.q]), [[RAID, EVENT_ROLE_PACK, TOWN], [RAID, EVENT_ROLE_CHIEF, TOWN]], 'the town’s cell holds the raid’s ledger');
  assert.ok(kills.every((ev) => eventKillOf({ s: 1, ...ev })), 'the door takes each');
  // a foe stood in the next cell is that cell's
  const own = await next.askStand(there, ask(3, { ek: RAID }), 3000).stood;
  kill(next, there, own);
  assert.equal(told.filter((ev) => ev.k === 'kill').at(-1).q, NEXT);
});
