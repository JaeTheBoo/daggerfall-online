// The game server owns a dungeon's loot (game-server/src/loot.js): it mints each body's and pile's terms, rolls each
// list on the client's own roll, judges every take by the room's own rules, and tells the grant feed of each piece.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebSocket } from 'ws';
import { mintToken } from '../../src/net/identityToken.js';
import { readGsClaim, readGsLoot, encodeFrame, GS_LOOT_WORDS_MAX, GS_LOOT_NUMBER_MAX, GS_FOES_MS } from '../../src/net/gsWire.js';
import { dungeonLevel } from '../../game-server/src/levels.js';
import { LOOT_REACH_SLACK_M, LOOT_FAULT_LOG_MS, LOOT_UP_M, LOOT_SHED_KEPT_MS } from '../../game-server/src/loot.js';
import { Room } from '../../game-server/src/rooms.js';
import { createGameServer, CLOSE_BAD_FRAME } from '../../game-server/src/gameServer.js';
import * as RL from '../../src/systems/roomLoot.js';
import { grantUid, grantUidKey } from '../../src/systems/loot/grantUid.js';
import { pieceWealth } from '../../server-account/src/judge.js';
import { isGoldPieces } from '../../src/systems/inventory.js';
import { CORPSE_ACTIVATION_DISTANCE } from '../../src/player/activate.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { rollerLevel } from '../../src/systems/loot/lootLevelGate.js';
import { stockSheet } from '../../game-server/src/character.js';
import { skip, files, CEMETERY, PARITY, CLOCK, STILL, REALM, seatAt, roomFoes, kill, take, takeBonus, put, claimOf, pieceOf, bodyWithLoot, fixture, keys, until } from './gsLootSeats.mjs';

/** A Bay dungeon as far from a city as one can stand, with monsters, class foes and piles. */
const FAR_ROOM = 'dungeon:m311916424.m';
const GRANT_KEYS = ['account', 'at', 'bonus', 'canon', 'ci', 'g', 'gold', 'item', 'p', 'room', 'uid', 'worth'];

test('loot: a grant\'s id is a pure hash of where the piece came from, who took it and, for a stack, what that place granted before', () => {
  assert.equal(grantUidKey('dungeon:5', 'corpse:1', 7, false, 2, null), 'dungeon:5|corpse:1#7|p2|null');
  assert.equal(grantUidKey('dungeon:5', 'loot:0', 7, true, 0, 'ch1'), 'dungeon:5|loot:0#7|b0|ch1');
  assert.equal(grantUidKey('dungeon:5', 'loot:0', 7, false, 0, 'ch1', 3), 'dungeon:5|loot:0#7|p0|ch1|3');
  const one = { room: 'dungeon:5', canon: 'corpse:1', g: 7, bonus: false, p: 2, ci: 'ch1' };
  assert.match(grantUid(one), /^[0-9a-f]{16}$/);
  assert.equal(grantUid(one), grantUid({ ...one }), 'the same take, the same id');
  assert.equal(grantUid({ ...one, before: null }), grantUid(one), 'a single piece names no count');
  for (const other of [{ ci: 'ch2' }, { ci: null }, { g: 8 }, { p: 3 }, { bonus: true }, { canon: 'corpse:2' }, { room: 'dungeon:6' }, { before: 0 }]) {
    assert.notEqual(grantUid({ ...one, ...other }), grantUid(one), JSON.stringify(other));
  }
  assert.notEqual(grantUid({ ...one, before: 0 }), grantUid({ ...one, before: 4 }), 'two takes of one stack, two ids');
});

test('loot wire: a claim frame is a room word on a container the server judges, its bonus claims bounded, and anything else is refused; a loot frame leaves a bad entry out', () => {
  const st = RL.roomState({ g: 5, lv: 3, n: 1, tm: 5 });
  const q = [{ id: 'seat0001:st:1', p: 0, n: 1, tm: 0 }];
  const ok = readGsClaim({ t: 'claim', w: RL.claimWord('corpse:3', st, 'abc', q, []) });
  assert.deepEqual([ok.k, ok.g, ok.lv, ok.q.length, ok.bq], ['corpse:3', 5, 3, 1, []]);
  const bq = [{ id: 'seat0001:st:2', bp: 1, n: 2, tm: 0, bh: 'x1' }];
  assert.deepEqual(readGsClaim({ w: { ...RL.claimWord('loot:0', st, 'abc', [], []), bq } }).bq, bq);
  assert.ok(readGsClaim({ w: RL.claimWord('enc:4', st, 'abc', [], []) }), 'a rest encounter\'s body');
  assert.ok(readGsClaim({ w: RL.claimWord('corpse:12345', st, 'abc', [], []) }), 'a body of a room with ten thousand foes or more');
  assert.ok(readGsClaim({ w: RL.claimWord(`enc:${GS_LOOT_NUMBER_MAX}`, st, 'abc', [], []) }), 'the last number a rest encounter takes');
  assert.equal(readGsClaim({ w: RL.claimWord(`enc:${GS_LOOT_NUMBER_MAX + 1}`, st, 'abc', [], []) }), null, 'and none past it');
  const word = RL.claimWord('corpse:3', st, 'abc', q, []);
  for (const bad of [null, {}, { w: null }, { w: { ...word, k: 'srch:0' } }, { w: { ...word, k: 'corpse:x' } }, { w: { ...word, k: 'corpse:123456' } }, { w: { ...word, k: 'corpse:01' } }, { w: { ...word, g: -1 } },
    { w: { ...word, bq: [{ ...bq[0], bp: -1 }] } }, { w: { ...word, bq: [{ ...bq[0], n: 0 }] } }, { w: { ...word, bq: [{ ...bq[0], bh: 'NOT-A-SIG' }] } },
    { w: { ...word, bq: Array.from({ length: RL.ROOM_CLAIMS_MAX + 1 }, (_, i) => ({ ...bq[0], id: `seat0001:st:${i}` })) } }, { w: { ...word, bq: 'x' } }]) {
    assert.equal(readGsClaim(bad), null, JSON.stringify(bad).slice(0, 80));
  }
  const words = [{ k: 'corpse:1', g: 5, lv: 3, tm: 5, s: [], si: [] }];
  const dagger = { group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 };
  const uid = '0123456789abcdef';
  const read = readGsLoot({ t: 'loot', l: words, b: [['loot:0', 5, [dagger]], ['corpse:1', 5, [dagger], 'x1']], u: [['seat0001:st:1', uid]] });
  assert.deepEqual(read.b.map((r) => [r.k, r.g, r.pieces.length, r.h]), [['loot:0', 5, 1, null], ['corpse:1', 5, 1, 'x1']], 'a bonus row, with the signature it was rolled with');
  assert.deepEqual(read.u, [['seat0001:st:1', uid]], 'and the ids of the pieces granted');
  assert.deepEqual(readGsLoot({ t: 'loot', l: [], u: [['seat0001:st:1', uid]] }).l, [], 'a frame of ids alone');
  for (const bad of [{ l: 'x' }, { l: Array(GS_LOOT_WORDS_MAX + 1).fill(words[0]) }, { l: words, b: 'x' }, { l: words, u: Array(GS_LOOT_WORDS_MAX + 1).fill(['seat0001:st:1', uid]) }, { l: words, u: 'x' }]) {
    assert.equal(readGsLoot(bad), null, JSON.stringify(bad).slice(0, 80));
  }
  // one bad entry is left out and the rest of the frame stands, so it never stops a room's loot
  const whole = { t: 'loot', l: words, b: [['loot:0', 5, [dagger]]], u: [['seat0001:st:1', uid]] };
  const good = readGsLoot(whole);
  const past = `enc:${GS_LOOT_NUMBER_MAX + 1}`;
  for (const [why, bad] of [
    ['a word on no container the server judges', { l: [{ k: 'srch:1' }, ...words] }],
    ['a word numbered past the bound', { l: [{ ...words[0], k: past }, ...words] }],
    ['a word that is no object', { l: [null, 7, ...words] }],
    ['a bonus row with no list', { b: [['loot:0', 5], ...whole.b] }],
    ['a bonus row with no generation', { b: [['loot:0', -1, []], ...whole.b] }],
    ['a bonus row with no piece', { b: [['loot:0', 5, [{ group: 'Nothing' }]], ...whole.b] }],
    ['a bonus row with a bad signature', { b: [['loot:0', 5, [dagger], 'NOT-A-SIG'], ...whole.b] }],
    ['a bonus row numbered past the bound', { b: [[past, 5, [dagger]], ...whole.b] }],
    ['an id that is no piece\'s', { u: [['seat0001:st:1', 'xyz'], ...whole.u] }],
    ['an id on no claim', { u: [['bad id', uid], ...whole.u] }],
  ]) assert.deepEqual(readGsLoot({ ...whole, ...bad }), good, `${why}: left out`);
});


for (const past of [false, true]) {
  test(`loot: the server's list and signature are the client's, body by body and pile by pile, ${past ? 'with the dungeon past the Bay' : 'in a Bay dungeon'}`, { skip, timeout: 60_000 }, async () => {
    const server = await fixture('server', PARITY, past);
    const client = await fixture('client', PARITY, past, JSON.stringify(server));
    assert.equal(client.key, server.key);
    const rows = server.rows;
    assert.ok(rows.some((r) => r.rec && !r.rec.isClass) && rows.some((r) => r.rec?.isClass) && rows.some((r) => r.rec?.marks?.champion) && rows.some((r) => !r.rec), 'monsters, class foes, a champion and piles (guard)');
    assert.ok(rows.reduce((n, r) => n + r.items.length, 0) > rows.length, 'with pieces in them (guard)');
    for (const [i, row] of rows.entries()) {
      assert.equal(client.rows[i].name, row.name, row.canon);
      assert.equal(client.rows[i].h, row.h, `${row.canon}: one signature`);
      assert.deepEqual(client.rows[i].items, row.items, `${row.canon}: one list`);
    }
  });
}

test('loot: far from a city, where every drop, rarity and coin is multiplied, the server\'s lists are the client\'s still', { skip, timeout: 60_000 }, async () => {
  const strong = { PARITY_LEVEL: '30' };
  const server = await fixture('server', FAR_ROOM, false, '', strong);
  const client = await fixture('client', FAR_ROOM, false, JSON.stringify(server), strong);
  assert.ok(server.rows.some((row) => row.rec) && server.rows.some((row) => !row.rec), 'bodies and piles (guard)');
  assert.ok(server.rows.reduce((sum, row) => sum + row.items.length, 0) > server.rows.length, 'with pieces in them (guard)');
  assert.deepEqual(client.rows.map(({ canon, h, items }) => ({ canon, h, items })), server.rows.map(({ canon, h, items }) => ({ canon, h, items })));
});

test('loot: a pile\'s terms are minted when the layout stands and a body\'s when it dies - the wall clock\'s generation, the room\'s level over its seats, the fight\'s count - and a body that stands again takes its container with it', { skip }, async () => {
  const { foes, clock } = await roomFoes();
  const piles = [...foes.loot.boxes.keys()].filter((k) => k.startsWith('loot:'));
  assert.ok(piles.length >= 1, 'the cemetery has a pile (guard)');
  for (const k of piles) assert.deepEqual(foes.loot.boxes.get(k).terms, { g: CLOCK, lv: RL.roomBaseLevel(5), n: 1, tm: CLOCK });
  assert.equal(foes.loot.rolled, 0, 'nothing rolled until a seat opens or claims');
  const a = seatAt([0, 0, 0], { account: 'acct000a', rid: 'seat000a', level: 30 });
  const b = seatAt([0, 0, 0], { account: 'acct000b', rid: 'seat000b', level: 3 });
  foes.loot.players = new Map([[a.account, a], [b.account, b]]);
  clock.t += 5000;
  const f = foes.foes[0];
  foes._land(f, a, 1, 900);
  kill(foes, 0, b, 1000);
  assert.deepEqual(foes.loot.boxes.get('corpse:0').terms, { g: CLOCK + 5000, lv: RL.roomBaseLevel(30, [3]), n: 2, tm: CLOCK + 5000 });
  assert.equal(foes.loot.rolled, 0);
  const sent = foes.loot.flush(foes.loot.players);
  assert.equal(sent, 2, 'one frame to each seat');
  const read = readGsLoot(a.sent[0]);
  assert.deepEqual(read.l.map((w) => w.k).sort(), ['corpse:0', ...piles].sort());
  for (const w of read.l) assert.ok(RL.validRoomWord(w), `${w.k}: a room word the client lands`);
  assert.equal(read.l.find((w) => w.k === 'corpse:0').t, undefined, 'no respawn stamp: the server sweeps its own');
  // the body stands again: its container goes
  foes._rise(0);
  for (let n = 0; n < 200 && foes.foes[0] === f; n++) await new Promise((r) => setTimeout(r, 5));
  assert.notEqual(foes.foes[0], f, 'the foe stood again (guard)');
  assert.equal(foes.loot.boxes.has('corpse:0'), false);
});

test('loot: a take within reach on the terms the server said is granted by the room\'s rule, and every refusal says why', { skip }, async () => {
  const { foes } = await roomFoes();
  const seat = seatAt([0, 0, 0]);
  const other = seatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002', ci: 'char0002' });
  foes.loot.players = new Map([seat, other].map((s) => [s.account, s]));
  const canon = bodyWithLoot(foes, seat);
  const box = foes.loot.boxes.get(canon);
  const { p, n } = pieceOf(foes, canon);
  const verdict = (read, as = seat) => foes.loot.claim(as, read);
  // the refusals first, none of which takes anything
  assert.deepEqual(verdict({ ...claimOf(foes, canon), k: 'corpse:999' }), [], 'unborn');
  // a take on a container the room does not hold is told why at the next flush, each claim once; an open is told nothing
  foes.loot.flush(foes.loot.players);
  for (const s of [seat, other]) s.sent.length = 0;
  const lost = take(seat, p, n);
  assert.deepEqual(verdict({ ...claimOf(foes, canon, { q: [lost, lost] }), k: 'corpse:999' }), []);
  foes.loot.flush(foes.loot.players);
  assert.deepEqual(seat.sent.flatMap((f) => readGsLoot(f).n), [[lost.id, 'unborn']], 'its page settles the take now, and never says it again');
  assert.equal(other.sent.some((f) => readGsLoot(f).n.length), false, 'and nobody else hears of it');
  const refuse = (why, read, as = seat) => {
    const was = foes.loot.refused[why];
    const out = verdict(read, as);
    assert.deepEqual(out.map(([, g]) => g), read.q.map(() => 0), `${why}: refused`);
    assert.equal(foes.loot.refused[why], was + read.q.length, `${why}: counted`);
  };
  refuse('stale', claimOf(foes, canon, { q: [take(seat, p, n)], terms: { ...box.terms, g: box.terms.g - 1 } }));
  refuse('skew', claimOf(foes, canon, { q: [take(seat, p, n)], h: 'zz' }));
  const at = seat.shadow.motor.pos;
  seat.shadow.motor.pos = [at[0] + CORPSE_ACTIVATION_DISTANCE + LOOT_REACH_SLACK_M + 1, at[1], at[2]];
  refuse('far', claimOf(foes, canon, { q: [take(seat, p, n)] }));
  seat.shadow.motor.pos = at;
  seat.shadow.anchored = false;
  refuse('dead', claimOf(foes, canon, { q: [take(seat, p, n)] }));
  seat.shadow.anchored = true;
  const sight = foes.loot._sight;
  const lines = [];
  foes.loot._sight = (from, to) => (lines.push([from, to]), false);
  refuse('wall', claimOf(foes, canon, { q: [take(seat, p, n)] }));
  foes.loot._sight = sight;
  const [from, to] = lines[0];
  const lies = box.holder.pos;
  assert.deepEqual(from, [at[0], at[1] + 1, at[2]], 'the line starts at the claimer\'s chest');
  assert.deepEqual(to, [lies[0], lies[1] + 0.5, lies[2]], 'and ends half a metre over where the body lies');
  const putting = put(seat);
  const before = foes.loot.refused.put;
  assert.deepEqual(verdict(claimOf(foes, canon, { a: [putting] })), [[putting.id, 0]], 'a put is refused');
  assert.equal(foes.loot.refused.put, before + 1);
  assert.equal(box.state.taken.size + box.state.counts.size, 0, 'nothing taken (guard)');
  // the take
  const mine = take(seat, p, n);
  const frame = claimOf(foes, canon, { q: [mine] });
  assert.deepEqual(verdict(frame), [[mine.id, n]], 'granted');
  assert.ok(box.state.taken.has(p), 'the place is gone');
  const again = take(seat, p, n);
  assert.deepEqual(verdict(claimOf(foes, canon, { q: [again] })), [[again.id, 0]], 'a place gone is gone');
  // a claim asked again is answered from the ledger, once
  assert.deepEqual(verdict(frame), [[mine.id, n]], 'the ledger\'s answer');
  assert.deepEqual(verdict(frame), [], 'and only once');
  // the take rides the container's next word to every seat, and its verdicts to the claimer alone
  seat.sent.length = 0;
  foes.loot.flush(foes.loot.players);
  const said = (s) => s.sent.flatMap((f) => readGsLoot(f).l).filter((x) => x.k === canon).map((w) => RL.validRoomWord(w));
  for (const s of [seat, other]) assert.ok(said(s).length && said(s).every((st) => st.x.includes(p)), `${s.account}: the take`);
  assert.ok(said(seat).some((st) => st.y.some(([id, g]) => id === mine.id && g === n)), 'the claimer hears its verdict');
  assert.deepEqual(said(other).flatMap((st) => st.y), [], 'and no other seat hears it');
  assert.equal(foes.loot.flush(foes.loot.players), 0, 'nothing waiting: nothing sent');
});

test('loot: a refused take tells its seat why and the log where the server holds the two; a container seen from the eyes, low or by a side is reached', { skip }, async () => {
  const logged = [];
  const { foes } = await roomFoes(CEMETERY, { log: (line) => logged.push(line) });
  const seat = seatAt([0, 0, 0]);
  foes.loot.players = new Map([[seat.account, seat]]);
  const canon = bodyWithLoot(foes, seat);
  const box = foes.loot.boxes.get(canon);
  const { p, n } = pieceOf(foes, canon);
  const lies = box.holder.pos;
  // a metre off along x, so the container's sides lie along z
  const at = [lies[0] - 1, lies[1], lies[2]];
  seat.shadow.motor.pos = [...at];
  const said = (v) => `${v[0].toFixed(2)} ${v[1].toFixed(2)} ${v[2].toFixed(2)}`;
  // the lines: the chest and the eyes, to the sight point, a point under it and one to each side
  const clear = foes.loot._clear;
  const tried = [];
  const round = (v) => Math.round(v * 100) / 100;
  let open = () => false;
  foes.loot._clear = (from, to) => (tried.push([round(from[1] - at[1]), round(to[1] - lies[1]), round(to[2] - lies[2])]), open(from, to));
  const walled = take(seat, p, n);
  assert.deepEqual(foes.loot.claim(seat, claimOf(foes, canon, { q: [walled] })), [[walled.id, 0]], 'a wall on every line');
  const marks = [0.5, 0.15].flatMap((up) => [0, 0.3, -0.3, 0.5, -0.5].map((side) => [up, side]));
  assert.deepEqual(tried, [1, 1.7].flatMap((from) => marks.map(([up, side]) => [from, up, side])), 'the chest to each mark, the sight point first, then the eyes to each');
  open = (from, to) => from[1] - at[1] > 1.5 && to[1] - lies[1] > 0.3 && to[2] === lies[2];
  assert.equal(foes.loot.refusal(seat, box), null, 'seen from the eyes alone');
  open = (from, to) => to[1] - lies[1] < 0.3;
  assert.equal(foes.loot.refusal(seat, box), null, 'seen low, over a kerb');
  open = (from, to) => to[2] - lies[2] > 0.2;
  assert.equal(foes.loot.refusal(seat, box), null, 'one side of it seen past a post');
  open = (from, to) => to[2] - lies[2] < -0.2;
  assert.equal(foes.loot.refusal(seat, box), null, 'and the other');
  open = () => false;
  assert.equal(foes.loot.refusal(seat, box), 'wall', 'and a wall between the two stands on every line');
  foes.loot._clear = clear;
  // out of reach, and a refusal that does not turn on where the seat stands
  seat.shadow.motor.pos = [lies[0] + CORPSE_ACTIVATION_DISTANCE + LOOT_REACH_SLACK_M + 1, lies[1], lies[2]];
  const far = take(seat, p, n);
  foes.loot.claim(seat, claimOf(foes, canon, { q: [far] }));
  const farAt = [...seat.shadow.motor.pos];
  seat.shadow.motor.pos = at;
  const stale = take(seat, p, n);
  foes.loot.claim(seat, claimOf(foes, canon, { q: [stale], terms: { ...box.terms, g: box.terms.g - 1 } }));
  const lineOf = (id) => logged.find((line) => line.includes(`refused ${id} on ${canon}`));
  assert.ok(lineOf(walled.id).endsWith(`: wall (body at ${said(at)}, it at ${said(lies)})`), lineOf(walled.id));
  assert.ok(lineOf(far.id).endsWith(`: far (body at ${said(farAt)}, it at ${said(lies)})`), lineOf(far.id));
  assert.ok(lineOf(stale.id).endsWith(': stale'), 'no place on a refusal that does not turn on one');
  // the seat's next frame says why, each claim by its own id, and to no one else
  const other = seatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002', ci: 'char0002' });
  foes.loot.players.set(other.account, other);
  seat.sent.length = 0;
  foes.loot.flush(foes.loot.players);
  assert.deepEqual(seat.sent.flatMap((f) => readGsLoot(f).n), [[walled.id, 'wall'], [far.id, 'far'], [stale.id, 'stale']]);
  assert.deepEqual(other.sent.flatMap((f) => readGsLoot(f).n), [], 'another seat hears none of it');
  seat.sent.length = 0;
  foes.loot.flush(foes.loot.players);
  assert.deepEqual(seat.sent.flatMap((f) => readGsLoot(f).n), [], 'said once');
  // more than a frame holds: the rest ride frames of their own, ahead of the words
  const many = Array.from({ length: GS_LOOT_WORDS_MAX + 3 }, (_, i) => [`seat0001:st:${900 + i}`, 'far']);
  seat.sent.length = 0;
  foes.loot._send(seat, [], [], [], [], many);
  assert.deepEqual(seat.sent.map((f) => f.n.length), [GS_LOOT_WORDS_MAX, 3]);
  assert.deepEqual(seat.sent.flatMap((f) => readGsLoot(f).n), many);
});

test('loot: a random pile stands on the floor under its marker, as a page stands it, and a player on the floor whose eyes see it takes from it', { skip }, async () => {
  const { foes } = await roomFoes(PARITY);
  const collider = foes.level.collider;
  const seat = seatAt([0, 0, 0]);
  const stands = (feet, box) => ((seat.shadow.motor.pos = feet), foes.loot.refusal(seat, box));
  let random = 0;
  let mended = 0;
  for (const [canon, box] of foes.loot.boxes) {
    const pile = box.holder.pile;
    if (!pile) continue;
    if (pile.isFixed) {
      assert.deepEqual(box.holder.pos, pile.pos, `${canon}: a fixed pile stands at its marker`);
      continue;
    }
    random++;
    const feet = floorLanding(collider, [pile.pos[0], pile.pos[1] + 0.2, pile.pos[2]]);
    assert.deepEqual(box.holder.pos, feet, `${canon}: on the floor under its marker`);
    assert.ok(feet[1] < pile.pos[1] - 0.3, `${canon}: the marker hangs over it (guard)`);
    // every standing spot within reach, half a metre apart
    for (let dz = -3; dz <= 3; dz += 0.5) {
      for (let dx = -3; dx <= 3; dx += 0.5) {
        const on = Math.hypot(dx, dz) <= 3 ? floorLanding(collider, [feet[0] + dx, feet[1] + 1.8, feet[2] + dz]) : null;
        if (!on || Math.abs(on[1] - feet[1]) > 2) continue;
        // what the eyes see of it, and the one line the server once drew: the chest to half a metre over the marker
        const eyes = [on[0], on[1] + 1.7, on[2]];
        const flat = Math.hypot(dx, dz) || 1;
        const side = [(dz / flat) * 0.3, 0, (-dx / flat) * 0.3];
        const marks = [[0, 0.5, 0], [0, 0.15, 0], [side[0], 0.5, side[2]], [-side[0], 0.5, -side[2]]];
        const seen = marks.some((m) => foes.loot._clear(eyes, [feet[0] + m[0], feet[1] + m[1], feet[2] + m[2]]));
        const once = foes.loot._clear([on[0], on[1] + 1, on[2]], [pile.pos[0], pile.pos[1] + 0.5, pile.pos[2]]);
        if (!seen) continue;
        assert.equal(stands(on, box), null, `${canon}: from ${dx}, ${dz} the eyes see it, so it is reached`);
        if (!once) mended++;
      }
    }
  }
  assert.ok(random >= 3, 'the dungeon\'s random piles (guard)');
  assert.ok(mended >= 5, `spots where the one line to the marker met stone and the eyes saw the pile (guard: the defect), ${mended}`);
});

test('loot: each seat\'s bonus is its own - rolled at its character, Renown and level, sent to it alone, and judged against its own bonus; a place its record spent is spent', { skip }, async () => {
  const { foes } = await roomFoes(PARITY);
  const a = seatAt([0, 0, 0], { account: 'acct000a', rid: 'seat000a', ci: 'char000a', level: 30, renown: 45 });
  const b = seatAt([0, 0, 0], { account: 'acct000b', rid: 'seat000b', ci: 'char000b', level: 3, renown: 45 });
  foes.loot.players = new Map([[a.account, a], [b.account, b]]);
  for (const [i] of foes.foes.entries()) kill(foes, i, a);
  b.shadow.motor.pos = [...a.shadow.motor.pos];
  const open = (seat, canon) => foes.loot.claim(seat, claimOf(foes, canon));
  let canon = null;
  for (const k of foes.loot.boxes.keys()) {
    const at = foes.loot.boxes.get(k).holder.pos;
    for (const s of [a, b]) s.shadow.motor.pos = [...at];
    open(a, k);
    open(b, k);
    const box = foes.loot.boxes.get(k);
    const [ownA, ownB] = ['char000a', 'char000b'].map((who) => box.bonus.get(who).pieces);
    if (ownA.length && ownB.length && RL.baseSignature(ownA) !== RL.baseSignature(ownB)) {
      canon = k;
      break;
    }
  }
  assert.ok(canon, 'a container where both seats have a bonus, and the two differ (guard)');
  const box = foes.loot.boxes.get(canon);
  const mineA = box.bonus.get('char000a').pieces;
  const mineB = box.bonus.get('char000b').pieces;
  for (const s of [a, b]) s.sent.length = 0;
  foes.loot.flush(foes.loot.players);
  const rows = (s) => s.sent.flatMap((f) => readGsLoot(f).b).filter((r) => r.k === canon);
  assert.deepEqual(rows(a).map((r) => [r.g, r.pieces.length]), [[box.terms.g, mineA.length]], 'A gets its own bonus');
  assert.deepEqual(rows(b).map((r) => [r.g, r.pieces.length]), [[box.terms.g, mineB.length]], 'and B its own');
  assert.equal(RL.baseSignature(rows(a)[0].pieces), RL.baseSignature(mineA));
  assert.equal(RL.baseSignature(rows(b)[0].pieces), RL.baseSignature(mineB));
  // A takes its bonus place; B cannot take A's bonus as its own
  const ca = takeBonus(a, 0, mineA, RL.pieceCount(mineA[0]));
  assert.deepEqual(foes.loot.claim(a, claimOf(foes, canon, { bq: [ca] })), [[ca.id, RL.pieceCount(mineA[0])]], 'A\'s bonus place, granted');
  const cb = takeBonus(b, 0, mineA);
  const refused = foes.loot.refused.bonus;
  assert.deepEqual(foes.loot.claim(b, claimOf(foes, canon, { bq: [cb] })), [[cb.id, 0]], 'B claiming A\'s bonus is refused');
  const past = takeBonus(b, mineB.length, mineB);
  assert.deepEqual(foes.loot.claim(b, claimOf(foes, canon, { bq: [past] })), [[past.id, 0]], 'a place B\'s bonus does not hold');
  assert.equal(foes.loot.refused.bonus, refused + 2);
  const twice = takeBonus(a, 0, mineA);
  assert.deepEqual(foes.loot.claim(a, claimOf(foes, canon, { bq: [twice] })), [[twice.id, 0]], 'a bonus place is taken once');
  // a seat whose record spent a place of its bonus here, on a later visit
  const c = seatAt([0, 0, 0], { account: 'acct000c', rid: 'seat000c', ci: 'char000c', level: 30, renown: 45 });
  foes.loot.players.set(c.account, c);
  const held = [...foes.loot.boxes.keys()].find((k) => {
    c.shadow.motor.pos = [...foes.loot.boxes.get(k).holder.pos];
    open(c, k);
    return foes.loot.boxes.get(k).bonus.get('char000c').pieces.length;
  });
  assert.ok(held, 'a container with a bonus for C (guard)');
  const cbox = foes.loot.boxes.get(held);
  cbox.bonus.delete('char000c');
  c.lootSpent = new Map([[`${foes.loot._base(cbox).name}|char000c`, [0]]]);
  open(c, held);
  const mineC = cbox.bonus.get('char000c').pieces;
  const cc = takeBonus(c, 0, mineC);
  assert.deepEqual(foes.loot.claim(c, claimOf(foes, held, { bq: [cc] })), [[cc.id, 0]], 'the record spent it');
  // an open from afar rolls and sends nothing
  const d = seatAt([1e4, 0, 0], { account: 'acct000d', rid: 'seat000d', ci: 'char000d' });
  foes.loot.players.set(d.account, d);
  const far = foes.loot.refused.far;
  open(d, canon);
  assert.equal(box.bonus.has('char000d'), false, 'an open from afar rolls no bonus');
  assert.equal(foes.loot.refused.far, far + 1, 'and is counted');
  // a body's bonus reads the sheet at the seat's own level, the one the level gate reads
  const body = [...foes.loot.boxes.keys()].find((k) => {
    c.shadow.motor.pos = [...foes.loot.boxes.get(k).holder.pos];
    open(c, k);
    return k.startsWith('corpse:') && foes.loot.boxes.get(k).bonus.get('char000c').pieces.length;
  });
  assert.ok(body, 'a body with a bonus for C (guard)');
  const bbox = foes.loot.boxes.get(body);
  const levels = new Set();
  const sheet = stockSheet();
  c.sheet = new Proxy(sheet, {
    get: (target, name) => {
      levels.add(rollerLevel());
      const value = Reflect.get(target, name);
      return typeof value === 'function' ? value.bind(target) : value;
    },
  });
  c.level = 23;
  c.shadow.motor.pos = [...bbox.holder.pos];
  bbox.bonus.delete('char000c');
  open(c, body);
  assert.ok(levels.size, 'the roll read the sheet (guard)');
  assert.deepEqual([...levels], [23], 'the bonus is rolled at the seat\'s level');
});

test('loot: each granted take goes to the grant feed at once, with exactly the record\'s fields, the piece the seat receives stamped with the grant\'s id', { skip }, async () => {
  const grants = [];
  const { foes } = await roomFoes(CEMETERY, { onGrant: (g) => grants.push(structuredClone(g)) });
  const seat = seatAt([0, 0, 0], { ci: 'char0001', renown: 45, level: 30 });
  const anon = seatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002', ci: null });
  foes.loot.players = new Map([[seat.account, seat], [anon.account, anon]]);
  const canon = bodyWithLoot(foes, seat, 2);
  anon.shadow.motor.pos = [...seat.shadow.motor.pos];
  const base = foes.loot._base(foes.loot.boxes.get(canon));
  const box = foes.loot.boxes.get(canon);
  for (const [p, piece] of base.items.entries()) foes.loot.claim(p % 2 ? anon : seat, claimOf(foes, canon, { q: [take(p % 2 ? anon : seat, p, RL.pieceCount(piece))] }));
  foes.loot.claim(seat, claimOf(foes, canon));
  const bonus = box.bonus.get('char0001').pieces;
  if (bonus.length) foes.loot.claim(seat, claimOf(foes, canon, { bq: [takeBonus(seat, 0, bonus, RL.pieceCount(bonus[0]))] }));
  assert.equal(grants.length, base.items.length + (bonus.length ? 1 : 0), 'one record a granted take');
  foes.loot.flush(foes.loot.players);
  const told = (s) => new Map(s.sent.flatMap((f) => readGsLoot(f).u));
  for (const g of grants) {
    assert.deepEqual(Object.keys(g).sort(), GRANT_KEYS);
    const piece = g.bonus ? bonus[g.p] : base.items[g.p];
    assert.equal(g.account, g.p % 2 && !g.bonus ? 'acct0002' : 'acct0001');
    assert.equal(g.ci, g.p % 2 && !g.bonus ? null : 'char0001', 'a seat with no realm character has none');
    assert.deepEqual([g.room, g.canon, g.g, g.at], [foes.key, canon, box.terms.g, CLOCK]);
    const stack = isGoldPieces(piece) || Number.isInteger(piece.stackCount);
    assert.equal(g.uid, grantUid({ room: g.room, canon, g: g.g, bonus: g.bonus, p: g.p, ci: g.ci, ...(stack ? { before: 0 } : {}) }), 'a stack\'s id names what its place granted before');
    assert.ok([...told(g.account === 'acct0001' ? seat : anon).values()].includes(g.uid), 'the claimer is told the id');
    assert.equal([...told(g.account === 'acct0001' ? anon : seat).values()].includes(g.uid), false, 'and no other seat');
    assert.match(g.room, /^[A-Za-z0-9_.,:+-]{1,80}$/);
    assert.match(g.canon, /^[a-z]{1,16}:[A-Za-z0-9_.-]{1,40}$/);
    assert.ok(JSON.stringify(g).length < 8192, 'under 8 KB');
    if (isGoldPieces(piece)) {
      assert.deepEqual([g.item, g.gold, g.worth], [null, piece.stackCount, piece.stackCount], 'gold is no piece');
    } else {
      assert.equal(g.gold, 0);
      assert.equal(g.item.uid, g.uid, 'the piece carries the grant\'s id');
      assert.deepEqual({ ...g.item, uid: undefined }, { ...piece, uid: undefined }, 'the very piece the seat receives');
      assert.equal(g.worth, pieceWealth(g.item), 'at the budget\'s price');
    }
  }
  assert.ok(grants.some((g) => g.ci === null) && grants.some((g) => g.ci === 'char0001'), 'both seats took (guard)');
});

test('loot: a seat welcomed gets every container\'s word; an emptied pile comes back at the dungeon\'s respawn time and a rest encounter\'s body goes with it', { skip }, async () => {
  const { foes, clock } = await roomFoes();
  const seat = seatAt([0, 0, 0]);
  foes.loot.players = new Map([[seat.account, seat]]);
  foes.loot.flush(foes.loot.players);
  const late = seatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002' });
  foes.loot.players.set(late.account, late);
  foes.loot.welcome(late);
  seat.sent.length = 0;
  assert.equal(foes.loot.flush(foes.loot.players), 1, 'one frame, to the newcomer');
  assert.deepEqual(readGsLoot(late.sent[0]).l.map((w) => w.k).sort(), [...foes.loot.boxes.keys()].sort());
  assert.equal(seat.sent.length, 0);
  // the pile emptied, then its hour
  const pile = [...foes.loot.boxes.keys()].find((k) => k.startsWith('loot:') && foes.loot._base(foes.loot.boxes.get(k)).items.length);
  assert.ok(pile, 'a pile with pieces (guard)');
  const box = foes.loot.boxes.get(pile);
  seat.shadow.motor.pos = [...box.holder.pos];
  const base = foes.loot._base(box);
  foes.loot.claim(seat, claimOf(foes, pile, { q: base.items.map((it, p) => take(seat, p, RL.pieceCount(it))) }));
  assert.ok(RL.roomEmptied(box.state, base.items.length), 'emptied (guard)');
  clock.t += foes.respawnMs - 1;
  foes.loot.sweep();
  assert.equal(foes.loot.boxes.get(pile), box, 'not before its time');
  clock.t += 1;
  foes.loot.sweep();
  assert.equal(foes.loot.boxes.get(pile).terms.g, clock.t, 'minted again');
  // a rest encounter's body, which the room let go
  const enc = { enc: true, i: 3, t: foes.foes[0].t, entity: foes.foes[0].entity, src: {}, ai: { feet: [0, 0, 0] } };
  foes.loot.fell(enc, 1000);
  assert.equal(foes.loot.boxes.get('enc:3').terms.g, clock.t, 'minted at its death');
  foes.loot.sweep();
  assert.equal(foes.loot.boxes.has('enc:3'), false, 'gone with its foe');
  // one the room let go for its count alone keeps its container while its page may show the body
  const shed = { ...enc, i: 4, shedWall: clock.t };
  foes.loot.fell(shed, 1000);
  clock.t += LOOT_SHED_KEPT_MS - 1;
  foes.loot.sweep();
  assert.equal(foes.loot.boxes.get('enc:4')?.holder.foe, shed, 'kept: what its page shows is there to take');
  const third = seatAt([0, 0, 0], { account: 'acct0003', rid: 'seat0003' });
  foes.loot.players.set(third.account, third);
  foes.loot.welcome(third);
  foes.loot.flush(foes.loot.players);
  const heard = third.sent.flatMap((f) => readGsLoot(f).l).map((w) => w.k);
  assert.deepEqual([heard.includes('enc:4'), heard.includes(pile)], [false, true], 'a seat that joins hears of the piles, and nothing of that body');
  clock.t += 1;
  foes.loot.sweep();
  assert.equal(foes.loot.boxes.has('enc:4'), false, 'and gone when that while is over');
});

test('loot: a flyer killed in the air lies where the client lays its corpse, on the floor under it, and is looted from there', { skip }, async () => {
  const { foes } = await roomFoes(PARITY);
  const collider = foes.level.collider;
  const above = (f) => collider.raycast([f.ai.feet[0], f.ai.feet[1] + 0.1, f.ai.feet[2]], [0, 1, 0], 30);
  const f = foes.foes.find((x) => (ENEMY_BASICS[x.t]?.behaviour ?? '') === 'Flying' && above(x) > LOOT_UP_M + 2);
  assert.ok(f, 'a flyer with room over it (guard)');
  const [x, y, z] = f.ai.feet;
  const floor = floorLanding(collider, [x, y + 0.1, z]);
  f.ai.feet[1] = floor[1] + LOOT_UP_M + 1;
  const seat = seatAt(floor);
  foes.loot.players = new Map([[seat.account, seat]]);
  foes._land(f, seat, 1e9, 1000);
  const box = foes.loot.boxes.get(`corpse:${f.i}`);
  assert.deepEqual(box.holder.pos.map((v) => +v.toFixed(3)), floor.map((v) => +v.toFixed(3)), 'the body on the floor, not in the air');
  seat.shadow.motor.pos = [...floor];
  assert.equal(foes.loot.refusal(seat, box), null, 'and a seat stood on the floor reaches it');
  const far = foes.loot.refused.far;
  foes.loot.claim(seat, claimOf(foes, box.canon));
  assert.equal(foes.loot.refused.far, far, 'its open is no reach refused');
});

test('loot: a word that throws leaves its container unsaid and the rest said; a flush that throws leaves nothing owed and the foes stream goes on; the log hears once a while', { skip }, async () => {
  const lines = [];
  const { foes, clock } = await roomFoes(PARITY, { log: (line) => lines.push(line) });
  const seat = seatAt([0, 0, 0]);
  const players = new Map([[seat.account, seat]]);
  foes.loot.players = players;
  foes.loot.welcome(seat);
  const [bad, ...rest] = [...foes.loot.boxes.keys()];
  assert.ok(bad && rest.length, 'containers to say (guard)');
  const word = foes.loot.word.bind(foes.loot);
  foes.loot.word = (box) => {
    if (box.canon === bad) throw new Error('a broken word');
    return word(box);
  };
  const threw = () => lines.filter((line) => line.startsWith(`loot: ${foes.key} threw in `));
  assert.equal(foes.loot.flush(players), 1, 'the welcome goes');
  assert.deepEqual(readGsLoot(seat.sent.at(-1)).l.map((w) => w.k).sort(), rest.sort(), 'with every word but the one that threw');
  assert.ok(threw()[0].includes(`threw in the word of ${bad} (1 since it last said): Error: a broken word`), threw()[0]);
  for (const canon of foes.loot.boxes.keys()) foes.loot.pending.add(canon);
  assert.equal(foes.loot.flush(players), 1, 'the changed words go, but the one');
  assert.equal(foes.loot.pending.size, 0, 'and none is left to throw again');
  assert.equal(threw().length, 1, 'the log heard once');
  clock.t += LOOT_FAULT_LOG_MS;
  foes.loot.pending.add(bad);
  foes.loot.flush(players);
  assert.match(threw()[1], /\(([2-9]|\d\d+) since it last said\)/, 'and again a while on, with the throws since');
  // a flush that throws whole: what it owed goes, and the room's foes frame still streams
  foes.loot._flush = () => {
    throw new Error('a broken flush');
  };
  foes.loot.pending.add(rest[0]);
  const room = new Room(PARITY, null);
  room.foes = foes;
  room.players = players;
  const sent = seat.sent.length;
  room.stepFoes(5000);
  assert.ok(seat.sent.slice(sent).some((m) => m.t === 'foes'), 'the foes frame went');
  assert.equal(foes.loot.pending.size, 0, 'nothing owed');
  clock.t += LOOT_FAULT_LOG_MS;
  room.stepFoes(5000 + GS_FOES_MS);
  assert.match(threw().at(-1), /threw in its flush \(\d+ since it last said\): Error: a broken flush/);
});

test('loot: the cost - a tick with every container rolled and open costs what one with none opened does: with nothing waiting, the flush sends nothing and builds no word', { skip }, async (t) => {
  /** A room whose foes all fell beside one seat; `open` has the seat open every container, rolling each list. */
  const roomOf = async (open) => {
    const { foes } = await roomFoes();
    const seat = seatAt([0, 0, 0]);
    const players = new Map([[seat.account, seat]]);
    foes.loot.players = players;
    for (const [i] of foes.foes.entries()) kill(foes, i, seat);
    if (open) {
      for (const k of foes.loot.boxes.keys()) {
        seat.shadow.motor.pos = [...foes.loot.boxes.get(k).holder.pos];
        foes.loot.claim(seat, claimOf(foes, k));
      }
    }
    const tick = (ms) => {
      foes.step(ms, players);
      foes.loot.flush(players);
    };
    tick(1000);
    return { foes, seat, tick };
  };
  const rooms = { open: await roomOf(true), shut: await roomOf(false) };
  const { foes, seat } = rooms.open;
  assert.ok([...foes.loot.boxes.values()].every((box) => box.base && box.bonus.size === 1), 'every base and bonus rolled (guard)');
  assert.ok([...rooms.shut.foes.loot.boxes.values()].every((box) => box.base), 'and in the other, where none was opened: a seat is told each list as it hears of it (guard)');
  const run = ({ tick }, n, from) => {
    const t0 = process.hrtime.bigint();
    for (let k = 0; k < n; k++) tick(from + k * 50);
    return Number(process.hrtime.bigint() - t0) / n / 1000;
  };
  for (const room of Object.values(rooms)) run(room, 1000, 1500);
  let words = 0;
  const word = foes.loot.word.bind(foes.loot);
  foes.loot.word = (...args) => (words++, word(...args));
  const sent = seat.sent.length;
  const us = { open: 0, shut: 0 };
  for (let round = 0; round < 4; round++) for (const [name, room] of Object.entries(rooms)) us[name] += run(room, 1000, 100_000 + round * 60_000) / 4;
  assert.equal(words, 0, 'no word built on a quiet tick');
  assert.equal(seat.sent.length, sent, 'no loot frame sent');
  t.diagnostic(`a tick, ${foes.loot.boxes.size} containers rolled and open: ${us.open.toFixed(2)} us; none opened: ${us.shut.toFixed(2)} us`);
});

test('game server: the welcome names the dungeon whose loot it judges, a body\'s word streams, a claim up the socket is granted to the feed, and a bad claim closes the socket', { skip }, async (t) => {
  const { subtle } = globalThis.crypto;
  const { privateKey, publicKey } = await keys();
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => dungeonLevel(files, CEMETERY), log: () => {}, foes: true });
  t.after(() => gs.close());
  const grants = [];
  gs.rooms.onGrant = (g) => grants.push(g);
  const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs', ...REALM }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  // A busy machine can open the socket before an await returns, so every listener goes on before the next await.
  const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
  const frames = [];
  const closed = new Promise((resolve) => ws.on('close', (code) => resolve(code)));
  const welcomed = new Promise((resolve, reject) => {
    ws.on('message', (d) => {
      const m = JSON.parse(String(d));
      frames.push(m);
      if (m.t === 'welcome') resolve(m);
    });
    closed.then((code) => reject(new Error(`the socket closed with ${code} before the welcome`)));
  });
  ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room: CEMETERY, id: 'relay0001' })));
  const welcome = await welcomed;
  const room = gs.rooms.get(CEMETERY);
  await room.foes.ready;
  assert.equal(welcome.loot, room.foes.key);
  assert.equal(welcome.lb, 1, 'and that it rolls this seat a bonus');
  const seat = room.players.get('acct-one');
  assert.equal(seat.ci, REALM.ci, 'the token\'s realm character, whether a record came or not');
  // a seat with no realm character is told the server rolls it no bonus
  const plain = await mintToken({ s: 'acct-two', n: 'Plain', k: 'linked', ad: 'gs' }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const other = new WebSocket(`ws://localhost:${gs.port}/play`);
  const otherWelcome = new Promise((resolve) => other.on('message', (d) => JSON.parse(String(d)).t === 'welcome' && resolve(JSON.parse(String(d)))));
  other.on('open', () => other.send(JSON.stringify({ t: 'hello', tok: plain, room: CEMETERY, id: 'relay0002' })));
  const second = await otherWelcome;
  assert.deepEqual([second.loot, second.lb], [room.foes.key, undefined], 'no bonus for a seat with no realm character');
  other.close();
  const spot = [...room.foes.foes[0].ai.feet];
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [spot[0] + 1, spot[1], spot[2]], w: null, anchor: true, free: true, a: 0 }));
  assert.ok(await until(() => seat.shadow?.anchored), 'the body stands');
  // its first placement is trusted once the body has stood there a while, its batches checked
  const stillThere = JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], j: [], p: [spot[0] + 1, spot[1], spot[2]], w: null, a: 0 });
  const steady = setInterval(() => ws.send(stillThere), 50);
  const settled = await until(() => !seat.shadow.unsettled);
  clearInterval(steady);
  assert.ok(settled, 'and is trusted');
  // foes fall where the first stood, beside the seat, until a body holds a piece
  let canon = null;
  for (const f of room.foes.foes) {
    for (let k = 0; k < 3; k++) f.ai.feet[k] = spot[k];
    room.foes._land(f, seat, 1e9, Date.now());
    const box = room.foes.loot.boxes.get(`corpse:${f.i}`);
    if (box && room.foes.loot._base(box).items.length) {
      canon = box.canon;
      break;
    }
  }
  assert.ok(canon, 'a body with a piece (guard)');
  const said = () => frames.filter((m) => m.t === 'loot').flatMap((m) => readGsLoot(m)?.l ?? []).filter((w) => w.k === canon);
  assert.ok(await until(() => said().length), 'the body\'s word streamed');
  const base = room.foes.loot._base(room.foes.loot.boxes.get(canon));
  const p = base.items.findIndex(Boolean);
  const claim = { id: RL.roomClaimId('relay0001', 'st', 1), p, n: RL.pieceCount(base.items[p]), tm: 0 };
  ws.send(JSON.stringify({ t: 'claim', w: RL.claimWord(canon, RL.roomState(RL.validRoomWord(said()[0])), base.h, [claim], []) }));
  assert.ok(await until(() => said().some((w) => (w.y ?? []).some(([id, g]) => id === claim.id && g === claim.n))), 'the verdict streamed');
  assert.deepEqual(grants.map((g) => [g.account, g.ci, g.canon, g.p]), [['acct-one', REALM.ci, canon, p]], 'and went to the feed');
  assert.ok(frames.some((m) => m.t === 'loot' && (readGsLoot(m)?.u ?? []).some(([id, uid]) => id === claim.id && uid === grants[0].uid)), 'its piece\'s id came with it');
  ws.send(JSON.stringify({ t: 'claim', w: { k: 'srch:0' } }));
  assert.equal(await closed, CLOSE_BAD_FRAME);
});

test('game server: the welcome says the server rolls a seat a bonus only when its record\'s read answered or may yet', { skip }, async (t) => {
  const { subtle } = globalThis.crypto;
  const { privateKey, publicKey } = await keys();
  const tok = await mintToken({ s: 'acct-one', n: 'Tester', k: 'linked', ad: 'gs', ...REALM }, privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const welcomeOf = async (seatOf) => {
    const gs = await createGameServer({ port: 0, publicKey, placeOf: () => dungeonLevel(files, CEMETERY), seatOf, log: () => {}, foes: true });
    t.after(() => gs.close());
    const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
    const welcome = new Promise((resolve) => ws.on('message', (d) => JSON.parse(String(d)).t === 'welcome' && resolve(JSON.parse(String(d)))));
    ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room: CEMETERY, id: 'relay0001' })));
    const m = await welcome;
    ws.close();
    return [typeof m.loot === 'string', m.lb];
  };
  assert.deepEqual(await welcomeOf(async () => ({ record: null, hidden: null })), [true, 1], 'its read answered');
  assert.deepEqual(await welcomeOf(async () => ({ record: null, hidden: null, late: new Promise(() => {}) })), [true, 1], 'its read still coming');
  assert.deepEqual(await welcomeOf(async () => ({ record: null, hidden: null, refused: true })), [true, undefined], 'its read refused: no bonus is rolled it');
  assert.deepEqual(await welcomeOf(async () => null), [true, undefined], 'nor for a seat whose account service did not answer');
});

test('loot: a plain body of a grown pack is bare as often as its pack\'s share says, by the roll its page reads, and a marked one never is', { skip }, async () => {
  const { foes } = await roomFoes(PARITY);
  const seat = seatAt([0, 0, 0]);
  foes.loot.players = new Map([[seat.account, seat]]);
  let bare = 0, plain = 0;
  for (const [i, f] of foes.foes.entries()) {
    const titled = i % 5 === 0;
    f.entity.packPay = 0.75;
    if (titled) f.entity.champion ??= 'swift';
    else for (const mark of ['champion', 'eliteFoe', 'revenant']) delete f.entity[mark];
    kill(foes, i, seat);
    const box = foes.loot.boxes.get(`corpse:${i}`);
    const roll = RL.packLootRoll(RL.roomContainerName(foes.key, `corpse:${i}`, box.terms.g));
    assert.equal(!!box.bare, !titled && roll >= 0.75, `corpse:${i}`);
    if (titled) continue;
    plain++;
    if (!box.bare) continue;
    bare++;
    const base = foes.loot._base(box);
    assert.equal(box.state.taken.size, base.items.length, 'every place of it is gone');
    assert.equal(foes.loot._bonus(box, seat), null, 'and it gives no bonus');
  }
  assert.ok(bare > 0 && bare < plain, `some of ${plain} plain bodies are bare: ${bare}`);
});
