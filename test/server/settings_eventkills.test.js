// Under the relay's eventKills=server a world event's ledger credits the game server's kills alone, and the relay
// hands each kill to the cell the kill's room names (server/src/eventKills.js). A town raid's or a staff event's foe
// is stood in the event's cell; one chased over the cell's edge and felled in the next is told with the room it was
// stood in (game-server/src/restEncounters.js, seatEvents.js), so the event's ledger still counts it. A Delve's foe
// is stood in a dungeon, whose room the relay names apart from the server's key for its foes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loadGameFiles, fieldLevel, dungeonLevel, createLevelSource } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { readGsStand } from '../../src/net/gsWire.js';
import { eventKillOf, EVENT_ROLE_PACK, EVENT_ROLE_CHIEF, EVENT_ROLE_NAMED } from '../../src/net/eventKillLaw.js';
import { delveKillTag } from '../../src/net/delve/delveLaw.js';
import { delvePlaceOf } from '../../server/src/delveKills.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const skip = !files;
const TOWN = 'world:12,27';
const NEXT = 'world:13,27';
const CEMETERY = 'dungeon:m131233';
// the Ruins of Tower Aleld, a lair in Skyrim
const LAIR = 'dungeon:m873022787';
const HERE = [10000, -3, 21800];
const RAT = 0;
const RAID = '3:7:600';

async function cellRoom(key) {
  const foes = new RoomFoes({ level: fieldLevel(files, key), log: () => {} });
  await foes.stand(5);
  return foes;
}
/** A realm character's seat in room `key`: each seat of it goes on with the one set of carries in `store`. */
function seatIn(key, store, told, at = HERE) {
  const seat = { rid: `rid-${key}`, account: 'acct-me', ci: `r${'0a'.repeat(10)}`, roomKey: key, name: 'Me', sheet: null, level: 5, shadow: { anchored: true, motor: { pos: [...at] } }, send: () => {} };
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

const DUNGEONS = [
  ['in the Bay', CEMETERY, () => dungeonLevel(files, CEMETERY)],
  ['past the Bay', LAIR, () => createLevelSource(ARENA2, undefined, { reach: 'all', loaded: files })(LAIR)],
];
for (const [where, key, levelOf] of DUNGEONS) {
  test(`settings, event kills: a Delve’s captain and a wave’s foe felled in a dungeon ${where} are told with the dungeon’s room, which the event door calls`, { skip }, async () => {
    const store = new Map();
    const told = [];
    const hall = new RoomFoes({ level: await levelOf(), log: () => {} });
    await hall.stand(5);
    assert.notEqual(hall.key, key, 'the server keys a dungeon’s foes apart from the relay’s room');
    const spot = [...hall.foes[0].ai.feet];
    const seat = seatIn(key, store, told, spot);
    const captain = await hall.askStand(seat, ask(1, { p: spot, z: 1, bt: 1, ek: delveKillTag(4242, 0, 0, 0), er: 1 }), 1000).stood;
    const pack = await hall.askStand(seat, ask(2, { p: spot, ek: delveKillTag(4242, 0, 1, 2) }), 1000).stood;
    kill(hall, seat, captain);
    kill(hall, seat, pack);
    const kills = told.filter((ev) => ev.k === 'kill');
    assert.deepEqual(kills.map((ev) => [ev.r, ev.q]), [[EVENT_ROLE_NAMED, key], [EVENT_ROLE_PACK, key]], 'the captain named, both in the dungeon’s room');
    assert.deepEqual(kills.map((ev) => delvePlaceOf(ev.q, ev.e)), [key, `${key}#2`], 'the door calls the room in each tag’s layer');
  });
}
