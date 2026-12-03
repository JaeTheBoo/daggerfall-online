// The list a client shows of a container the game server judges is the server's own (game-server/src/loot.js
// _introduce): a seat hears of a container with its base and its own bonus, ahead of or beside the container's word,
// a few rolls a flush. And a blow's answer goes to every seat as the blow is judged (game-server/src/foes.js struck).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsLoot, GS_LOOT_BASES_A_FRAME } from '../../src/net/gsWire.js';
import { LOOT_INTRO_ROLLS } from '../../game-server/src/loot.js';
import { Room } from '../../game-server/src/rooms.js';
import { seatFrame } from '../../game-server/src/seats.js';
import { LOOT_LIST_MAX } from '../../src/systems/loot/loot.js';
import * as RL from '../../src/systems/roomLoot.js';
import { skip, PARITY, seatAt, roomFoes, kill, take, claimOf, pieceOf } from './gsLootSeats.mjs';

/** A seat's loot frames as its client reads them, from frame `from` on. */
const framesOf = (seat, from = 0) => seat.sent.slice(from).filter((f) => f.t === 'loot').map((f) => readGsLoot(f));
/** A room's loot with `seats` in it. */
const seated = (foes, ...seats) => {
  const players = new Map(seats.map((s) => [s.account, s]));
  foes.loot.players = players;
  return players;
};

test('loot told: a welcomed seat hears of every container with the list the server rolled, ahead of its word or beside it, and its own bonus', { skip }, async () => {
  const { foes } = await roomFoes(PARITY);
  const seat = seatAt([0, 0, 0], { renown: 45 });
  const players = seated(foes, seat);
  for (const i of [0, 1, 2]) kill(foes, i, seat);
  seat.sent.length = 0;
  foes.loot.welcome(seat);
  foes.loot.flush(players);
  const frames = framesOf(seat);
  const keys = [...foes.loot.boxes.keys()].sort();
  assert.ok(keys.some((k) => k.startsWith('loot:')) && keys.some((k) => k.startsWith('corpse:')), 'piles and bodies (guard)');
  const told = new Set();
  for (const frame of frames) {
    for (const row of frame.s) told.add(row.k);
    for (const w of frame.l) assert.ok(told.has(w.k), `${w.k}: its list came before its word or with it`);
  }
  assert.deepEqual([...told].sort(), keys, 'every container told');
  for (const row of frames.flatMap((f) => f.s)) {
    const box = foes.loot.boxes.get(row.k);
    assert.deepEqual([row.g, row.h], [box.terms.g, box.base.h], `${row.k}: at its terms, by the server's signature`);
    assert.equal(RL.baseSignature(row.pieces), box.base.h, `${row.k}: the pieces the server rolled, as the client reads them`);
    assert.equal(row.pieces.length, box.base.items.length);
  }
  const words = frames.flatMap((f) => f.l);
  assert.deepEqual(words.map((w) => w.k).sort(), keys, 'each word once');
  for (const w of words) assert.equal(w.h, foes.loot.boxes.get(w.k).base.h, `${w.k}: its word says the list's signature`);
  assert.deepEqual(frames.flatMap((f) => f.b).map((r) => r.k).sort(), keys, 'and the seat\'s own bonus of each, unasked');
  assert.ok([...foes.loot.boxes.values()].every((box) => box.bonus.has('char0001')));
  // told once: a change says the word alone
  const from = seat.sent.length;
  const canon = keys.find((k) => k.startsWith('loot:') && foes.loot.boxes.get(k).base.items.length);
  seat.shadow.motor.pos = [...foes.loot.boxes.get(canon).holder.pos];
  foes.loot.claim(seat, claimOf(foes, canon, { q: [take(seat, pieceOf(foes, canon).p)] }));
  foes.loot.flush(players);
  const after = framesOf(seat, from);
  assert.deepEqual([after.flatMap((f) => f.s).length, after.flatMap((f) => f.l).map((w) => w.k)], [0, [canon]], 'a take says the word, never the list again');
});

test('loot told: a container minted again is told again, a body as it falls, and a seat with no character gets the list and no bonus', { skip }, async () => {
  const { foes, clock } = await roomFoes(PARITY);
  const seat = seatAt([0, 0, 0]);
  const anon = seatAt([0, 0, 0], { account: 'acct0009', rid: 'seat0009', ci: null });
  const players = seated(foes, seat, anon);
  foes.loot.welcome(seat);
  foes.loot.welcome(anon);
  foes.loot.flush(players);
  assert.deepEqual(framesOf(anon).flatMap((f) => f.b), [], 'no bonus for a seat with no realm character');
  assert.deepEqual(framesOf(anon).flatMap((f) => f.s).map((r) => r.k).sort(), [...foes.loot.boxes.keys()].sort(), 'and every list');
  let from = seat.sent.length;
  kill(foes, 0, seat);
  foes.loot.flush(players);
  let frames = framesOf(seat, from);
  assert.deepEqual([frames.length, frames[0].s.map((r) => r.k), frames[0].l.map((w) => w.k)], [1, ['corpse:0'], ['corpse:0']], 'a body\'s list rides the frame of its word');
  // a pile minted again: its new generation's list
  const pile = [...foes.loot.boxes.keys()].find((k) => k.startsWith('loot:'));
  const was = foes.loot.boxes.get(pile).terms.g;
  clock.t += 60_000;
  foes.loot._mint(pile, foes.loot.boxes.get(pile).holder, 1);
  from = seat.sent.length;
  foes.loot.flush(players);
  frames = framesOf(seat, from);
  const row = frames.flatMap((f) => f.s).find((r) => r.k === pile);
  assert.ok(row && row.g !== was && row.g === foes.loot.boxes.get(pile).terms.g, 'told at its new terms');
  assert.equal(seat.lootKnown.get(pile), row.g);
});

test('loot told: a flush rolls a bounded number of lists and the rest wait their turn, their words and verdicts held with them; a list too long for a frame goes unsaid and its word alone', { skip }, async () => {
  const { foes } = await roomFoes(PARITY);
  const seat = seatAt([0, 0, 0]);
  const players = seated(foes, seat);
  for (const [i] of foes.foes.entries()) kill(foes, i, seat);
  const keys = [...foes.loot.boxes.keys()];
  assert.ok(keys.length >= 4, 'containers to tell (guard)');
  assert.ok(LOOT_INTRO_ROLLS >= 2, 'a container\'s base and bonus fit one flush');
  const words = keys.map((k) => foes.loot.word(foes.loot.boxes.get(k)));
  const verdict = [['seat0001:st:900', 0]];
  words[keys.length - 1] = { ...words[keys.length - 1], y: verdict };
  // a budget of three rolls: one container's base and bonus, then the next's
  let told = foes.loot._introduce(seat, words, { left: 3 });
  assert.deepEqual(told.bases.map((r) => r[0]), keys.slice(0, 2), 'two told on three rolls: the second began inside the budget');
  assert.deepEqual(told.words.map((w) => w.k), keys.slice(0, 2), 'their words with them, and no other');
  assert.deepEqual([...foes.loot.intro.get(seat).keys()], keys.slice(2), 'the rest wait');
  told = foes.loot._introduce(seat, [], { left: 0 });
  assert.deepEqual([told.bases.length, told.words.length], [0, 0], 'none on a spent budget');
  told = foes.loot._introduce(seat, [], { left: 1e9 });
  assert.deepEqual(told.bases.map((r) => r[0]), keys.slice(2), 'and the rest at their turn');
  assert.deepEqual(told.words.at(-1).y, verdict, 'a verdict that waited goes with its container\'s word');
  assert.equal(foes.loot.intro.has(seat), false, 'nothing left waiting');
  // what waits is told by a later flush, though nothing else in the room changed
  const idle = seatAt([0, 0, 0], { account: 'acct0005', rid: 'seat0005', ci: null });
  const room = seated(foes, idle);
  foes.loot.flush(room);
  foes.loot.intro.set(idle, new Map([[keys[0], []]]));
  assert.equal(foes.loot.flush(room), 1, 'a flush with nothing new but a seat that waits');
  assert.deepEqual(readGsLoot(idle.sent.at(-1)).s.map((r) => r.k), [keys[0]]);
  assert.equal(foes.loot.flush(room), 0, 'and none once it is told');
  // rolled already, a container costs nothing: a second seat is told them all on no budget
  const next = seatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002', ci: null });
  told = foes.loot._introduce(next, keys.map((k) => foes.loot.word(foes.loot.boxes.get(k))), { left: 0 });
  assert.equal(told.bases.length, keys.length);
  // the frames: the lists past a frame's share go ahead, and the last few ride the first frame of words
  const many = Array.from({ length: GS_LOOT_BASES_A_FRAME + 3 }, (_, i) => [`loot:${i}`, 1, [], 'x']);
  const sent = seatAt([0, 0, 0]);
  foes.loot._send(sent, [{ k: 'loot:0' }], [], [], many);
  assert.deepEqual(sent.sent.map((f) => [f.l.length, f.s.length]), [[0, GS_LOOT_BASES_A_FRAME], [1, 3]]);
  // a list past what a frame carries
  const long = foes.loot.boxes.get(keys[0]);
  long.base = { ...long.base, items: Array.from({ length: LOOT_LIST_MAX + 1 }, () => ({ ...long.base.items[0] })) };
  const late = seatAt([0, 0, 0], { account: 'acct0003', rid: 'seat0003', ci: null });
  told = foes.loot._introduce(late, [foes.loot.word(long)], { left: 9 });
  assert.deepEqual([told.bases.length, told.words.map((w) => w.k)], [0, [keys[0]]], 'its word alone');
});

test('loot told: a base that will not roll is a fault the log hears, its word goes alone and the rest are told', { skip }, async () => {
  const lines = [];
  const { foes } = await roomFoes(PARITY, { log: (line) => lines.push(line) });
  const seat = seatAt([0, 0, 0]);
  const players = seated(foes, seat);
  const [bad, ...rest] = [...foes.loot.boxes.keys()];
  const base = foes.loot._base.bind(foes.loot);
  foes.loot._base = (box) => {
    if (box.canon === bad) throw new Error('a broken roll');
    return base(box);
  };
  foes.loot.welcome(seat);
  foes.loot.flush(players);
  const frames = framesOf(seat);
  assert.deepEqual(frames.flatMap((f) => f.s).map((r) => r.k).sort(), rest.sort(), 'every list but the one that threw');
  assert.deepEqual(frames.flatMap((f) => f.l).map((w) => w.k).sort(), [bad, ...rest].sort(), 'and every word');
  assert.ok(lines.some((line) => line.includes(`threw in the list of ${bad}`)), lines.join('\n'));
  assert.equal(foes.loot.intro.size, 0, 'none left to throw again');
});

test('foes: a blow\'s answer goes to every seat as the blow is judged, the struck foe\'s record alone, and the stream\'s next turn does not say it again', { skip }, async () => {
  const { foes } = await roomFoes(PARITY);
  const seat = seatAt([0, 0, 0]);
  const other = seatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002', ci: 'char0002' });
  const room = new Room(PARITY, null);
  room.foes = foes;
  room.players = new Map([seat, other].map((s) => [s.account, s]));
  const rooms = { get: () => room };
  for (const s of [seat, other]) s.roomKey = PARITY;
  room.stepFoes(1000);
  for (const s of [seat, other]) s.sent.length = 0;
  const f = foes.foes.find((x) => !x.dead);
  const before = f.entity.health;
  foes._land(f, seat, 3, 1000);
  assert.equal(foes.hurt.has(f), true);
  seatFrame(rooms, seat, JSON.stringify({ t: 'rt', n: 1 }));
  for (const s of [seat, other]) {
    const frames = s.sent.filter((m) => m.t === 'foes');
    assert.equal(frames.length, 1, 'one frame, at once');
    assert.deepEqual(frames[0].data.f.map((r) => [r.i, r.h]), [[f.i, before - 3]], 'the struck foe, at the health the blow left');
  }
  assert.equal(foes.hurt.size, 0);
  seatFrame(rooms, seat, JSON.stringify({ t: 'rt', n: 2 }));
  assert.equal(seat.sent.filter((m) => m.t === 'foes').length, 1, 'no blow, no answer');
  assert.equal(foes.frame(1000, false)?.f.some((r) => r.i === f.i) ?? false, false, 'and the stream\'s turn has nothing new of it');
  // a blow that took nothing answers nothing; a rest encounter's foe waits for the stream
  foes._land(f, seat, 0, 1000);
  assert.equal(foes.hurt.size, 0);
  foes._land({ ...f, enc: true, entity: { health: 9 }, ai: f.ai }, seat, 1, 1000);
  assert.equal(foes.hurt.size, 0);
});
