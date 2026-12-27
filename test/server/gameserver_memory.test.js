// The rooms' memory on disk (game-server/src/roomMemory.js): a restart of the game server, a deploy's or a crash's,
// forgets no dungeon. A room's first line is whole and the next say what changed; a new run reads the last run's
// files, hands each room to its worker and builds it as a dropped room's keep builds it. A torn file starts clean.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readdirSync, readFileSync, writeFileSync, rmSync, copyFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { WebSocket } from 'ws';
import { mintToken } from '../../src/net/identityToken.js';
import { encodeFrame, readGsLoot } from '../../src/net/gsWire.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { armsTop } from '../../src/net/siege/siegeRef.js';
import { dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { KeptRooms } from '../../game-server/src/roomKeep.js';
import { prepareRoomMemory, openRoomMemory, memoryFromEnv } from '../../game-server/src/roomMemory.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { workerOf } from '../../game-server/src/pool.js';
import { dungeonRespawnDue } from '../../src/systems/dungeon/dungeonRespawn.js';
import * as RL from '../../src/systems/roomLoot.js';
import { skip, files, PARITY, STILL, REALM, seeded, seatAt, roomFoes, kill, take, claimOf, keys, until } from './gsLootSeats.mjs';

const ARMS = /** @type {[number, 0|1]} */ ([armsTop(WEAPONS.Longsword, 3), 0]);
const folder = () => mkdtempSync(join(tmpdir(), 'gs-memory-'));

test('room memory: a missing folder starts clean with one line, and a torn file starts clean with one line and never throws', () => {
  const lines = [];
  const dir = join(folder(), 'rooms');
  assert.equal(prepareRoomMemory(dir, { count: 2, slotOf: () => 0, log: (l) => lines.push(l) }), 1, 'the first run is run 1');
  assert.deepEqual(lines, [`room memory: 0 rooms kept from the last run, in ${dir}`]);
  assert.deepEqual(readdirSync(dir).sort(), ['rooms.1.0.log', 'rooms.1.1.log'], 'a file for each worker');
  // a run whose files are torn: a line cut short, a line of noise, a change to a room never written whole
  const whole = JSON.stringify({ k: 'dungeon:m1', w: 10, u: Date.now() + 60_000, f: 1, l: 7, y: 20813, d: [[2, 5, 9, [1, 2, 3]]], b: [] });
  writeFileSync(join(dir, 'rooms.1.0.log'), `${whole}\n{"k":"dungeon:m2","w":1,"u":`);
  writeFileSync(join(dir, 'rooms.1.1.log'), 'not a line\n{"k":"dungeon:m3","w":5,"a":[1]}\n\u0000\u0000\n');
  lines.length = 0;
  const gen = prepareRoomMemory(dir, { count: 1, slotOf: () => 0, log: (l) => lines.push(l) });
  assert.equal(gen, 2);
  assert.deepEqual(lines, [`room memory: 1 rooms kept from the last run, 4 lines that did not read left out, in ${dir}`]);
  assert.deepEqual(readdirSync(dir), ['rooms.2.0.log'], 'the last run\'s files let go once the new one is written');
  const memory = openRoomMemory({ dir, gen, index: 0, log: (l) => lines.push(l) });
  assert.deepEqual(memory.keeps.map(([k, kept]) => [k, kept.level, kept.day, kept.dead]), [['dungeon:m1', 7, 20813, [[2, 5, 9, [1, 2, 3]]]]], 'the whole room read, and read again from the file it was written to');
  memory.close({ rooms: new Map() });
  // a file nothing reads at all
  writeFileSync(join(dir, 'rooms.2.0.log'), Buffer.from([0xff, 0xfe, 0x00, 0x7b, 0x0a, 0x7d]));
  lines.length = 0;
  assert.doesNotThrow(() => prepareRoomMemory(dir, { count: 1, slotOf: () => 0, log: (l) => lines.push(l) }));
  assert.equal(lines.length, 1);
  assert.match(lines[0], /^room memory: 0 rooms kept from the last run, 2 lines that did not read left out/);
  // unset is off, as the server was: the deploy names it on
  assert.equal(memoryFromEnv(undefined), 'off');
  assert.equal(memoryFromEnv(''), 'off');
  assert.equal(memoryFromEnv('on'), 'on');
  assert.equal(memoryFromEnv('off'), 'off');
  assert.throws(() => memoryFromEnv('yes'), /GS_MEMORY must be one of on, off/);
});

test('room memory: a start hands each room to the worker its key hashes to now, and a room past its time is let go', () => {
  const dir = folder();
  const now = Date.now();
  const line = (k, u) => `${JSON.stringify({ k, w: now - 1000, u, f: 1, l: 3, d: [], b: [] })}\n`;
  const keys = Array.from({ length: 12 }, (_, i) => `dungeon:m${1000 + i}`);
  writeFileSync(join(dir, 'rooms.4.0.log'), keys.slice(0, 6).map((k) => line(k, now + 60_000)).join(''));
  writeFileSync(join(dir, 'rooms.4.1.log'), keys.slice(6).map((k) => line(k, now + 60_000)).join('') + line('dungeon:m99', now - 1));
  const gen = prepareRoomMemory(dir, { count: 3, slotOf: (k) => workerOf(k, 3), log: () => {} });
  assert.equal(gen, 5);
  for (let i = 0; i < 3; i++) {
    const memory = openRoomMemory({ dir, gen, index: i });
    assert.deepEqual(memory.keeps.map(([k]) => k).sort(), keys.filter((k) => workerOf(k, 3) === i).sort(), `worker ${i}'s rooms`);
    memory.close({ rooms: new Map() });
  }
});

test('room memory: a dungeon\'s dead and its takes are written as they change, and a new run builds the room as its keep builds it, due at its time', { skip }, async () => {
  const dir = folder();
  const { foes, clock } = await roomFoes(PARITY);
  const wall = () => clock.t;
  const memory = openRoomMemory({ dir, gen: 1, index: 0, clock: wall });
  const table = new RoomTable({ placeOf: () => null, memory, kept: new KeptRooms({ clock: wall }) });
  const seat = seatAt([0, 0, 0]);
  const players = new Map([[seat.account, seat]]);
  foes.loot.players = players;
  const room = table.join(PARITY, { account: seat.account, close() {} });
  room.foes = foes;
  // the build's words went at its first flush; the first write is whole; a foe then falls and a pile's stack is taken in part
  memory.saw(foes);
  foes.loot.pending.clear();
  memory.tick(0, table);
  const first = memory.stats().bytes;
  assert.ok(first > 0, 'the room written whole');
  kill(foes, 0, seat, 1000);
  foes.nowMs = 1000;
  const pile = [...foes.loot.boxes.keys()].find((k) => k.startsWith('loot:') && RL.pieceCount(foes.loot._base(foes.loot.boxes.get(k)).items[0] ?? {}) > 1);
  assert.ok(pile, 'a pile with a stack (guard)');
  seat.shadow.motor.pos = [...foes.loot.boxes.get(pile).holder.pos];
  foes.loot.claim(seat, claimOf(foes, pile, { q: [take(seat, 0, 1)] }));
  memory.saw(foes);
  foes.loot.pending.clear();
  // the room's tick clock and the wall clock go on together
  clock.t += 2000;
  foes.nowMs = 3000;
  memory.tick(2000, table);
  const change = memory.stats().bytes - first;
  const written = readFileSync(join(dir, 'rooms.1.0.log'), 'utf8').trim().split('\n').map((l) => JSON.parse(l));
  assert.equal(written.length, 2, 'a whole line, then one of changes');
  assert.ok(written[0].b.length > 2, 'the whole line holds every pile (guard)');
  assert.deepEqual([written[1].f, written[1].d.map((d) => d[0]), written[1].b.map((b) => b.canon).sort()], [undefined, [0], ['corpse:0', pile].sort()], 'the second names only the foe that fell, its body and the pile taken from');
  // nothing changed: nothing written
  memory.tick(4000, table);
  assert.equal(memory.stats().bytes - first, change, 'a room that did not change writes nothing');
  // the process ends with no drain at all, as a crash ends it: a new run reads the file
  const terms = structuredClone(foes.loot.boxes.get(pile).terms);
  const body = foes.loot.boxes.get('corpse:0');
  const bodyTerms = structuredClone(body.terms);
  const deadAt = foes.foes[0].ai.feet.slice();
  clock.t += 5000;
  const again = openRoomMemory({ dir, gen: 1, index: 0, clock: wall });
  const [[key, kept]] = again.keeps;
  assert.equal(key, PARITY);
  const next = new RoomFoes({ level: dungeonLevel(files, PARITY), rolls: seeded(9), kept });
  next.loot.clock = wall;
  next.loot._admit = () => true;
  await next.stand(1);
  assert.equal(next.playerLevel, foes.playerLevel, 'it stands at the level it stood at');
  assert.ok(Number.isInteger(foes.rosterDay) && next.rosterDay === foes.rosterDay, 'and by the roll of the day it stood on');
  assert.deepEqual([next.foes[0].dead, next.foes[0].ai.feet], [true, deadAt], 'the dead foe lies where it fell');
  assert.equal(next.foes.filter((f) => f.dead).length, 1, 'the rest stand');
  assert.deepEqual(next.loot.boxes.get(pile).terms, terms, 'the pile on its terms');
  const full = RL.pieceCount(next.loot._base(next.loot.boxes.get(pile)).items[0]);
  assert.equal(next.loot.boxes.get(pile).state.counts.get(0), full - 1, 'the stack keeps what was taken');
  assert.deepEqual(next.loot.boxes.get('corpse:0')?.terms, bodyTerms, 'the body on its terms');
  // the death on the new run's clock, due at its own time: 1 s into the first run, 7 s of wall clock before
  next.step(500, new Map());
  const dead = next.foes[0];
  assert.equal(dungeonRespawnDue(dead.killedMs, 500 + next.respawnMs - 7000 - 1, next.respawnMs), false, 'not due before its time');
  assert.equal(dungeonRespawnDue(dead.killedMs, 500 + next.respawnMs - 7000, next.respawnMs), true, 'due at it');
  again.close({ rooms: new Map() });
});

test('room memory: a dropped room\'s keep is written, a let-go keep is forgotten, and a file four times what it keeps is written afresh', { skip }, async () => {
  const dir = folder();
  const { foes, clock } = await roomFoes(PARITY);
  const wall = () => clock.t;
  const memory = openRoomMemory({ dir, gen: 1, index: 0, clock: wall, compactBytes: 1 });
  const table = new RoomTable({ placeOf: () => null, memory, emptyKeepMs: 10, kept: new KeptRooms({ clock: wall }) });
  const player = { account: 'a', close() {} };
  const room = table.join(PARITY, player);
  room.foes = foes;
  room.step = () => {};
  memory.tick(0, table);
  const whole = memory.stats().wholeBytes;
  assert.ok(whole > 0, 'compacted to the room whole at once (compactBytes 1)');
  // a foe falls, and the room drops before its next second's write: the drop's keep says it
  const seat = seatAt([0, 0, 0]);
  foes.loot.players = new Map([[seat.account, seat]]);
  kill(foes, 0, seat, 10);
  foes.nowMs = 10;
  table.leave(PARITY, player, 0);
  table.step(100);
  assert.equal(table.size, 0, 'dropped');
  // a second memory opened on the file a live one writes would put a fresh file in its place: each read takes a copy
  const readCopy = () => {
    const at = folder();
    copyFileSync(join(dir, 'rooms.1.0.log'), join(at, 'rooms.1.0.log'));
    return openRoomMemory({ dir: at, gen: 1, index: 0, clock: wall });
  };
  const read = readCopy();
  assert.deepEqual(read.keeps.map(([k, kept]) => [k, kept.dead.map((d) => d[0])]), [[PARITY, [0]]], 'the drop\'s keep is on disk, with the foe that fell');
  read.close({ rooms: new Map() });
  memory.dropped('dungeon:m5', null);
  memory.dropped(PARITY, null);
  const gone = readCopy();
  assert.deepEqual(gone.keeps, [], 'a drop that kept nothing lets the record go');
  gone.close({ rooms: new Map() });
  assert.ok(!readFileSync(join(dir, 'rooms.1.0.log'), 'utf8').includes('dungeon:m5'), 'a room never written is not named');
  memory.close(table);
});

test('room memory: the table\'s step writes what changed once a second, a foe that stands again is written risen, and a room unchanged for half its respawn time says its time anew', { skip }, async () => {
  const dir = folder();
  const { foes, clock } = await roomFoes(PARITY);
  const wall = () => clock.t;
  const memory = openRoomMemory({ dir, gen: 1, index: 0, clock: wall });
  const table = new RoomTable({ placeOf: () => null, memory, kept: new KeptRooms({ clock: wall }) });
  const seat = seatAt([0, 0, 0]);
  foes.loot.players = new Map([[seat.account, seat]]);
  const room = table.join(PARITY, { account: seat.account, close() {} });
  room.foes = foes;
  room.step = () => {};
  const read = () => readFileSync(join(dir, 'rooms.1.0.log'), 'utf8').trim().split('\n').map((l) => JSON.parse(l));
  table.step(0);
  assert.equal(read().length, 1, 'the room whole at the first step');
  kill(foes, 0, seat, 10);
  foes.nowMs = 10;
  table.step(500);
  assert.equal(read().length, 1, 'nothing more before a second has gone');
  table.step(1000);
  assert.deepEqual(read().at(-1).d.map((d) => d[0]), [0], 'the death at the next second');
  foes.foes[0].dead = false;
  table.step(2000);
  assert.deepEqual(read().at(-1).a, [0], 'it stood again');
  // nothing changes for half the respawn time: the room says its time anew, so a start then does not let it go
  const u = read().at(-1).u;
  clock.t += foes.respawnMs / 2 + 1;
  table.step(3000);
  assert.ok(read().at(-1).u > u, 'its time said anew');
  memory.close(table);
  const back = openRoomMemory({ dir, gen: 1, index: 0, clock: wall });
  assert.deepEqual(back.keeps.map(([k, kept]) => [k, kept.dead]), [[PARITY, []]], 'a new run holds it standing');
  back.close({ rooms: new Map() });
});

test('room memory: a keep older than the one the memory read is not taken over it, and a newer one is', () => {
  const table = new RoomTable({ placeOf: () => null, kept: new KeptRooms({ clock: () => 0 }) });
  const read = { level: 9, until: 10_000, w: 2000, dead: [], boxes: [] };
  table.offer('dungeon:m1', read);
  table.offer('dungeon:m1', { ...read, level: 3, w: 1000 });
  assert.equal(table.kept.get('dungeon:m1').level, 9);
  table.offer('dungeon:m1', { ...read, level: 5, w: 3000 });
  assert.equal(table.kept.get('dungeon:m1').level, 5);
});

/** The class foes' levels and each pile's generation a seat whose token carries `claims` is told, on a worker. */
async function visit(gs, privateKey, claims) {
  const { subtle } = globalThis.crypto;
  const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs', ...claims }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
  const frames = [];
  const opened = new Promise((resolve, reject) => {
    ws.on('open', resolve);
    ws.on('error', reject);
  });
  ws.on('message', (d) => frames.push(JSON.parse(String(d))));
  await opened;
  ws.send(JSON.stringify({ t: 'hello', tok, room: PARITY, id: 'relay0001' }));
  assert.ok(await until(() => frames.some((m) => m.t === 'welcome'), 15_000), 'welcomed');
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [0, 0, 0], w: null, anchor: true, free: true, a: 0 }));
  const full = () => frames.find((m) => m.t === 'foes' && Number.isInteger(m.data?.lc))?.data;
  const piles = () => new Map(frames.filter((m) => m.t === 'loot').flatMap((m) => readGsLoot(m)?.l ?? []).filter((w) => w.k.startsWith('loot:')).map((w) => [w.k, w.g]));
  assert.ok(await until(() => full() && piles().size, 15_000), 'a full foes frame and the piles\' words came');
  const closed = new Promise((resolve) => ws.on('close', resolve));
  ws.close();
  await closed;
  return { levels: full().f.filter((r) => Number.isInteger(r.l)).map((r) => r.l), piles: piles() };
}

test('game server: a room standing on a worker when the server stops is the room the next server\'s worker builds', { skip, timeout: 120_000 }, async () => {
  const { privateKey, publicKey } = await keys();
  const memory = folder();
  const lines = [];
  const open = () => createGameServer({ port: 0, publicKey, log: (l) => lines.push(l), foes: true, workers: 1, setup: { arena2: process.env.ARENA2_PATH, memory }, reportMs: 1e9 });
  const gs = await open();
  let first = null;
  try {
    first = await visit(gs, privateKey, { ...REALM, cl: 20, wa: ARMS });
    assert.ok(first.levels.length && Math.min(...first.levels) >= 20, `the room stood at 20: ${first.levels}`);
  } finally {
    // the room still stands (it drops a minute after its last seat left): the stop's drain writes it
    await gs.close();
  }
  const next = await open();
  try {
    assert.ok(lines.includes(`room memory: 1 rooms kept from the last run, in ${memory}`), lines.filter((l) => l.startsWith('room memory')).join('\n'));
    const second = await visit(next, privateKey, { ...REALM, cl: 1, wa: ARMS });
    assert.ok(second.levels.length && Math.min(...second.levels) >= 20, `a level 1 seat finds the kept room at 20: ${second.levels}`);
    assert.ok(first.piles.size > 1, 'the room has piles (guard)');
    assert.deepEqual([...second.piles].sort(), [...first.piles].sort(), 'each pile on its kept terms');
  } finally {
    await next.close();
    rmSync(memory, { recursive: true, force: true });
  }
});
