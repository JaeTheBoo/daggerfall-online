// A dungeon room the server drops keeps its dead and its loot (game-server/src/roomKeep.js): the next build of the
// room, in this thread or on another worker, stands at the kept level with the dead where they fell, each body and
// pile on its kept terms and takes, and each character's bonus places spent. The keep lasts the respawn time.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebSocket } from 'ws';
import { mintToken } from '../../src/net/identityToken.js';
import { encodeFrame, readGsLoot } from '../../src/net/gsWire.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { armsTop } from '../../src/net/siege/siegeRef.js';
import { dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { RoomTable, EMPTY_KEEP_MS } from '../../game-server/src/rooms.js';
import { KeptRooms, keepRoom, restoreDead } from '../../game-server/src/roomKeep.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { dungeonRespawnDue } from '../../src/systems/dungeon/dungeonRespawn.js';
import { stockSheet } from '../../game-server/src/character.js';
import * as RL from '../../src/systems/roomLoot.js';
import { skip, files, PARITY, STILL, REALM, seeded, seatAt, roomFoes, kill, take, takeBonus, claimOf, keys, until } from './gsLootSeats.mjs';

/** The arms a judge signs for a character whose best blade is an Elven Longsword. */
const ARMS = /** @type {[number, 0|1]} */ ([armsTop(WEAPONS.Longsword, 3), 0]);

test('loot keep: the keeps are bounded, the least recently used let go first, and each lasts until its time', () => {
  const clock = { t: 1000 };
  const kept = new KeptRooms({ max: 2, clock: () => clock.t });
  const keep = (n) => ({ until: 2000, n });
  kept.put('a', keep(1));
  kept.put('b', keep(2));
  assert.equal(kept.get('a').n, 1, 'a, used');
  kept.put('c', keep(3));
  assert.deepEqual([kept.get('b'), kept.get('a')?.n, kept.get('c')?.n], [null, 1, 3], 'b, used longest ago, let go');
  kept.put('a', null);
  assert.equal(kept.get('a'), null, 'a room\'s keep let go');
  clock.t = 2000;
  assert.equal(kept.get('c'), null, 'past its time');
  assert.equal(kept.size, 0);
  assert.equal(keepRoom(null), null, 'a room with no foes keeps nothing');
  assert.equal(keepRoom({ laidOut: false }), null, 'nor one whose layout never stood');
  const built = [{ t: 5, dead: false, entity: { health: 9 }, ai: { feet: [1, 2, 3], moving: true } }];
  restoreDead(built, { dead: [[0, 6, 0, [7, 8, 9]]] });
  assert.equal(built[0].dead, false, 'a body of another species at its place is not restored');
});

test('loot keep: a dropped room\'s next build stands at its level, its dead dead where they fell and due on time, its bodies and piles on their terms and takes, and its bonus places spent', { skip }, async () => {
  const level = dungeonLevel(files, PARITY);
  const { foes, clock } = await roomFoes(PARITY);
  const seat = seatAt([0, 0, 0], { renown: 45, sheet: stockSheet() });
  const players = new Map([[seat.account, seat]]);
  foes.loot.players = players;
  // every foe falls but one, at the room's first second
  const LIVE = 2;
  for (const [i] of foes.foes.entries()) if (i !== LIVE) kill(foes, i, seat, 1000);
  // a body's place taken, a pile's gold taken a coin, a bonus place taken whole and a bonus stack in part
  const body = [...foes.loot.boxes.keys()].find((k) => k.startsWith('corpse:') && foes.loot._base(foes.loot.boxes.get(k)).items.length);
  seat.shadow.motor.pos = [...foes.loot.boxes.get(body).holder.pos];
  foes.loot.claim(seat, claimOf(foes, body, { q: [take(seat, 0, RL.pieceCount(foes.loot._base(foes.loot.boxes.get(body)).items[0]))] }));
  const pile = [...foes.loot.boxes.keys()].find((k) => k.startsWith('loot:') && RL.pieceCount(foes.loot._base(foes.loot.boxes.get(k)).items[0] ?? {}) > 1);
  assert.ok(pile, 'a pile with a stack (guard)');
  seat.shadow.motor.pos = [...foes.loot.boxes.get(pile).holder.pos];
  foes.loot.claim(seat, claimOf(foes, pile, { q: [take(seat, 0, 1)] }));
  let whole = null;
  let part = null;
  for (const [k, box] of foes.loot.boxes) {
    seat.shadow.motor.pos = [...box.holder.pos];
    foes.loot.claim(seat, claimOf(foes, k));
    const own = box.bonus.get(seat.ci);
    if (!own) continue;
    const at = own.pieces.findIndex((piece) => RL.pieceCount(piece) > 1);
    if (!part && at >= 0) {
      foes.loot.claim(seat, claimOf(foes, k, { bq: [takeBonus(seat, at, own.pieces, 1)] }));
      part = { canon: k, bp: at, left: RL.pieceCount(own.pieces[at]) - 1 };
    } else if (!whole && own.pieces.length) {
      foes.loot.claim(seat, claimOf(foes, k, { bq: [takeBonus(seat, 0, own.pieces, RL.pieceCount(own.pieces[0]))] }));
      whole = { canon: k, bp: 0 };
    }
    if (whole && part) break;
  }
  assert.ok(whole && part, 'a bonus place taken whole and a stack in part (guard)');
  const was = Object.fromEntries([body, pile, whole.canon, part.canon].map((k) => [k, structuredClone(foes.loot.boxes.get(k).terms)]));
  const fell = new Map(foes.foes.filter((f) => f.dead).map((f) => [f.i, [...f.ai.feet]]));
  // the room runs on half a minute, and drops a minute after its last seat left
  clock.t += 30_000;
  foes.nowMs = 31_000;
  const handed = [];
  const table = new RoomTable({ placeOf: () => level, onKeep: (key, kept) => handed.push([key, kept]), kept: new KeptRooms({ clock: () => clock.t }) });
  const player = { account: seat.account, close() {} };
  const room = table.join(PARITY, player);
  room.foes = foes;
  table.leave(PARITY, player, 0);
  table.step(EMPTY_KEEP_MS);
  assert.equal(table.size, 0, 'dropped');
  assert.deepEqual(handed.map(([key]) => key), [PARITY], 'its keep handed on');
  assert.deepEqual(structuredClone(handed[0][1]), handed[0][1], 'a keep a worker can post');
  // the next build, five seconds on
  clock.t += 5000;
  const again = table.join(PARITY, player);
  assert.ok(again.kept, 'the new room takes the keep');
  const next = new RoomFoes({ level, rolls: seeded(9), kept: again.kept });
  next.loot.clock = () => clock.t;
  next.loot._admit = () => true;
  await next.stand(1);
  assert.equal(next.playerLevel, foes.playerLevel, 'at the level it stood at, not the joiner\'s');
  for (const f of next.foes) {
    if (f.i === LIVE) assert.equal(f.dead, false, 'the living stand');
    else assert.deepEqual([f.dead, f.entity.health, f.ai.feet], [true, 0, fell.get(f.i)], `foe ${f.i}: dead where it fell`);
  }
  for (const [k, terms] of Object.entries(was)) assert.deepEqual(next.loot.boxes.get(k)?.terms, terms, `${k}: its terms`);
  assert.ok(next.loot.boxes.get(body).state.taken.has(0), 'the body\'s place taken');
  const full = RL.pieceCount(next.loot._base(next.loot.boxes.get(pile)).items[0]);
  assert.equal(next.loot.boxes.get(pile).state.counts.get(0), full - 1, 'the pile\'s count left');
  // the death's stamp on the new thread's clock, due at its time
  next.step(200, new Map());
  const dead = next.foes.find((f) => f.dead);
  const since = 30_000 + 5000;
  assert.equal(dead.killedMs, 200 - since, 'its death as long ago as it was');
  assert.equal(dungeonRespawnDue(dead.killedMs, 200 + next.respawnMs - since - 1, next.respawnMs), false, 'not due before its time');
  assert.equal(dungeonRespawnDue(dead.killedMs, 200 + next.respawnMs - since, next.respawnMs), true, 'due at it');
  // the character back: what it spent is spent, what is left is left
  const back = seatAt([0, 0, 0], { renown: 45, sheet: stockSheet() });
  next.loot.players = new Map([[back.account, back]]);
  next.loot.welcome(back);
  for (const k of [whole.canon, part.canon]) {
    back.shadow.motor.pos = [...next.loot.boxes.get(k).holder.pos];
    next.loot.claim(back, claimOf(next, k));
  }
  const own = next.loot.boxes.get(whole.canon).bonus.get(back.ci);
  const twice = takeBonus(back, whole.bp, own.pieces);
  back.shadow.motor.pos = [...next.loot.boxes.get(whole.canon).holder.pos];
  assert.deepEqual(next.loot.claim(back, claimOf(next, whole.canon, { bq: [twice] })), [[twice.id, 0]], 'a bonus place taken before the drop is spent');
  assert.equal(next.loot.boxes.get(part.canon).bonus.get(back.ci).left.get(part.bp), part.left, 'a stack keeps its count left');
  next.loot.flush(next.loot.players);
  const words = new Map(back.sent.flatMap((f) => readGsLoot(f).l).map((w) => [w.k, RL.validRoomWord(w)]));
  assert.ok(words.get(body)?.x.includes(0), 'the welcome says the body\'s take');
});

test('loot keep: a pile emptied before its room dropped gets new terms at the first sweep past the respawn time, as in a room that never dropped', { skip }, async () => {
  const emptied = async () => {
    const { foes, clock } = await roomFoes(PARITY);
    const seat = seatAt([0, 0, 0]);
    foes.loot.players = new Map([[seat.account, seat]]);
    const canon = [...foes.loot.boxes.keys()].find((k) => k.startsWith('loot:') && foes.loot._base(foes.loot.boxes.get(k)).items.length);
    const box = foes.loot.boxes.get(canon);
    seat.shadow.motor.pos = [...box.holder.pos];
    const base = foes.loot._base(box);
    foes.loot.claim(seat, claimOf(foes, canon, { q: base.items.flatMap((it, p) => (it ? [take(seat, p, RL.pieceCount(it))] : [])) }));
    assert.ok(RL.roomEmptied(box.state, base.items.length), 'the pile is emptied (guard)');
    return { foes, clock, canon };
  };
  const g = (foes, canon) => foes.loot.boxes.get(canon).terms.g;
  const live = await emptied();
  const was = g(live.foes, live.canon);
  live.clock.t += live.foes.respawnMs;
  live.foes.loot.sweep();
  assert.notEqual(g(live.foes, live.canon), was, 'a room that never dropped');
  const dropped = await emptied();
  const { foes, clock } = await roomFoes(PARITY, { kept: keepRoom(dropped.foes) });
  const kept = g(foes, dropped.canon);
  assert.equal(foes.loot.boxes.get(dropped.canon).base, null, 'built from its keep, the pile\'s base not yet rolled (guard)');
  clock.t = dropped.clock.t + foes.respawnMs - 1;
  foes.loot.sweep();
  assert.equal(g(foes, dropped.canon), kept, 'not before its time');
  clock.t += 1;
  foes.loot.sweep();
  assert.notEqual(g(foes, dropped.canon), kept, 'a room built from its keep, at its time');
  assert.equal(foes.loot.boxes.get(dropped.canon).takenAt, null, 'its new terms untaken');
  const lines = [];
  const broken = await roomFoes(PARITY, { kept: keepRoom(dropped.foes), log: (line) => lines.push(line) });
  broken.foes.loot._base = () => {
    throw new Error('a broken base');
  };
  const still = g(broken.foes, dropped.canon);
  broken.clock.t = dropped.clock.t + broken.foes.respawnMs;
  broken.foes.loot.sweep();
  assert.equal(g(broken.foes, dropped.canon), still, 'a roll that throws mints nothing');
  assert.ok(lines.some((line) => line.includes(`threw in the base of ${dropped.canon}`)), 'the log hears of it, and the sweep goes on');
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

test('game server: a room a worker dropped is kept on the main thread, and its next build on a new worker stands at the kept level with the kept piles', { skip, timeout: 120_000 }, async () => {
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, log: () => {}, foes: true, workers: 1, setup: { arena2: process.env.ARENA2_PATH, emptyKeepMs: 100 }, reportMs: 1e9 });
  try {
    const first = await visit(gs, privateKey, { ...REALM, cl: 20, wa: ARMS });
    assert.ok(first.levels.length && Math.min(...first.levels) >= 20, `the room stood at 20: ${first.levels}`);
    // the room drops a tick or two past its keep, and its worker posts the keep
    await new Promise((r) => setTimeout(r, 2000));
    const old = gs.pool.workers[0];
    await old.terminate();
    assert.ok(await until(() => gs.pool.workers[0] && gs.pool.workers[0] !== old, 30_000), 'a new worker started');
    const second = await visit(gs, privateKey, { ...REALM, cl: 1, wa: ARMS });
    assert.ok(second.levels.length && Math.min(...second.levels) >= 20, `a level 1 seat finds the kept room at 20: ${second.levels}`);
    assert.ok(first.piles.size > 1, 'the room has piles (guard)');
    assert.deepEqual([...second.piles].sort(), [...first.piles].sort(), 'each pile on its kept terms');
  } finally {
    await gs.close();
  }
});
