// The server's loot judges each claim in its seat's own name (game-server/src/loot.js). A seat's answers are keyed by
// its account and realm character, and its claim frames are metered. A stack's take leaves its count, and each grant
// has an id of its own. A seat's bonus waits for its record's read, goes to it alone, and rolls at a bounded level.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsLoot, readInputBatch, encodeFrame } from '../../src/net/gsWire.js';
import { standLootSeat, LOOT_CLAIMS_BURST, LOOT_CLAIMS_HZ, LOOT_LEDGER_KEPT, LOOT_LEDGER_SEATS } from '../../game-server/src/loot.js';
import * as RL from '../../src/systems/roomLoot.js';
import { grantUid } from '../../src/systems/loot/grantUid.js';
import { isGoldPieces } from '../../src/systems/inventory.js';
import { rollerLevel } from '../../src/systems/loot/lootLevelGate.js';
import { stockSheet } from '../../game-server/src/character.js';
import { MovementShadow, SETTLE_MS } from '../../game-server/src/shadow.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { skip, PARITY, CEMETERY, REALM, STILL, seatAt, roomFoes, kill, take, takeBonus, put, claimOf, bodyWithLoot } from './gsLootSeats.mjs';

const whose = (seat) => `${seat.account}|${seat.ci ?? ''}`;

test('loot: a claim is its seat\'s own - another seat saying the same id, under the same relay id or none, reaches nothing of the first\'s', { skip }, async () => {
  const grants = [];
  const { foes } = await roomFoes(CEMETERY, { onGrant: (g) => grants.push(g) });
  const a = seatAt([0, 0, 0], { account: 'acct000a', rid: 'seat000a', ci: 'char000a' });
  const b = seatAt([0, 0, 0], { account: 'acct000b', rid: null, ci: 'char000b' });
  const c = seatAt([0, 0, 0], { account: 'acct000c', rid: 'seat000a', ci: 'char000c' });
  foes.loot.players = new Map([a, b, c].map((s) => [s.account, s]));
  const canon = bodyWithLoot(foes, a, 2);
  for (const s of [b, c]) s.shadow.motor.pos = [...a.shadow.motor.pos];
  const base = foes.loot._base(foes.loot.boxes.get(canon));
  const n = (p) => RL.pieceCount(base.items[p]);
  const mine = take(a, 0, n(0));
  const frame = claimOf(foes, canon, { q: [mine] });
  assert.deepEqual(foes.loot.claim(a, frame), [[mine.id, n(0)]], 'A takes the first place');
  for (const s of [b, c]) assert.deepEqual(foes.loot.claim(s, frame), [[mine.id, 0]], `${s.account}: A's very claim, said again, is judged as its own: the place is gone`);
  const named = { id: RL.roomClaimId('seat000a', 'st', 9999), p: 1, n: n(1), tm: 0 };
  assert.deepEqual(foes.loot.claim(b, claimOf(foes, canon, { q: [named] })), [[named.id, n(1)]], 'an id naming A\'s relay id is B\'s claim all the same');
  assert.deepEqual(grants.map((g) => [g.account, g.p]), [['acct000a', 0], ['acct000b', 1]], 'each piece went to the seat that took it');
  assert.deepEqual(foes.loot.claim(a, frame), [[mine.id, n(0)]], 'A asks again: its own answer, untouched');
  assert.deepEqual(foes.loot.claim(a, frame), [], 'once');
  assert.deepEqual(foes.loot.claim(a, claimOf(foes, canon, { q: [named] })), [[named.id, 0]], 'B\'s id said by A is A\'s fresh claim');
});

test('loot: a container keeps the latest of each seat\'s answers, for the latest seats; an id said twice in one frame is judged once', { skip }, async () => {
  const grants = [];
  const { foes } = await roomFoes(CEMETERY, { onGrant: (g) => grants.push(g) });
  const seat = seatAt([0, 0, 0]);
  foes.loot.players = new Map([[seat.account, seat]]);
  const canon = bodyWithLoot(foes, seat);
  const box = foes.loot.boxes.get(canon);
  const puts = Array.from({ length: LOOT_LEDGER_KEPT + RL.ROOM_CLAIMS_MAX }, () => put(seat));
  for (let at = 0; at < puts.length; at += RL.ROOM_CLAIMS_MAX) foes.loot.claim(seat, claimOf(foes, canon, { a: puts.slice(at, at + RL.ROOM_CLAIMS_MAX) }));
  assert.equal(box.ledger.get(whose(seat)).size, LOOT_LEDGER_KEPT, 'the latest of the seat\'s answers');
  assert.ok(box.state.answers.size <= RL.ROOM_ANSWERS_KEPT * 4, 'and the room\'s, by its own bound');
  const refused = foes.loot.refused.put;
  const last = puts.at(-1);
  assert.deepEqual(foes.loot.claim(seat, claimOf(foes, canon, { a: [last] })), [[last.id, 0]], 'a recent claim asked again: its answer');
  assert.equal(foes.loot.refused.put, refused, 'not judged again');
  assert.deepEqual(foes.loot.claim(seat, claimOf(foes, canon, { a: [last] })), [], 'and only once');
  assert.deepEqual(foes.loot.claim(seat, claimOf(foes, canon, { a: [puts[0]] })), [[puts[0].id, 0]], 'the oldest, let go, is judged again');
  assert.equal(foes.loot.refused.put, refused + 1);
  // the seats a container keeps answers for
  for (let k = 0; k < LOOT_LEDGER_SEATS; k++) {
    const other = seatAt(seat.shadow.motor.pos, { account: `acct${k}x`, rid: `seat${k}x`, ci: `char${k}x` });
    foes.loot.claim(other, claimOf(foes, canon, { a: [put(other)] }));
  }
  assert.equal(box.ledger.size, LOOT_LEDGER_SEATS);
  assert.equal(box.ledger.has(whose(seat)), false, 'the seat heard from longest ago goes first');
  // one id twice in one frame
  const once = take(seat, 0, 1);
  const twice = claimOf(foes, canon, { q: [once, once] });
  assert.ok(twice, 'the reader takes it (guard)');
  assert.deepEqual(foes.loot.claim(seat, twice), [[once.id, 1]], 'judged once');
  assert.equal(grants.length, 1, 'and granted once');
});

test('loot: a seat\'s claim frames are metered - a burst, then a few a second - and each seat\'s bank is its own', { skip }, async () => {
  const { foes, clock } = await roomFoes(CEMETERY, { metered: true });
  const a = seatAt([0, 0, 0]);
  const b = seatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002', ci: 'char0002' });
  foes.loot.players = new Map([a, b].map((s) => [s.account, s]));
  const canon = bodyWithLoot(foes, a);
  b.shadow.motor.pos = [...a.shadow.motor.pos];
  const say = (s) => foes.loot.claim(s, claimOf(foes, canon, { a: [put(s)] })).length;
  for (let k = 0; k < LOOT_CLAIMS_BURST; k++) assert.equal(say(a), 1, `frame ${k} of the burst`);
  const rate = foes.loot.refused.rate;
  const judged = foes.loot.refused.put;
  assert.equal(say(a), 0, 'past the burst: not judged');
  assert.deepEqual([foes.loot.refused.rate, foes.loot.refused.put], [rate + 1, judged], 'counted as the rate\'s');
  assert.equal(say(b), 1, 'another seat\'s bank is its own');
  clock.t += 1000 / LOOT_CLAIMS_HZ;
  assert.equal(say(a), 1, 'one frame refilled');
  assert.equal(say(a), 0);
  clock.t += 3_600_000;
  for (let k = 0; k < LOOT_CLAIMS_BURST; k++) say(a);
  assert.equal(say(a), 0, 'a long wait banks no more than the burst');
});

test('loot: a stack is spent once its count is gone, and a bonus\'s count left stays the seat\'s; each grant from one place has an id of its own, and a single piece\'s names no count', { skip }, async () => {
  const grants = [];
  const { foes } = await roomFoes(PARITY, { onGrant: (g) => grants.push(structuredClone(g)) });
  const seat = seatAt([0, 0, 0], { renown: 45, sheet: stockSheet() });
  foes.loot.players = new Map([[seat.account, seat]]);
  for (const [i] of foes.foes.entries()) kill(foes, i, seat);
  let canon = null;
  let bp = -1;
  for (const [k, box] of foes.loot.boxes) {
    seat.shadow.motor.pos = [...box.holder.pos];
    foes.loot.claim(seat, claimOf(foes, k));
    bp = box.bonus.get(seat.ci)?.pieces.findIndex((piece) => RL.pieceCount(piece) > 2) ?? -1;
    if (bp >= 0) {
      canon = k;
      break;
    }
  }
  assert.ok(canon, 'a bonus that holds a stack (guard)');
  const box = foes.loot.boxes.get(canon);
  const own = box.bonus.get(seat.ci);
  const full = RL.pieceCount(own.pieces[bp]);
  const first = takeBonus(seat, bp, own.pieces, 1);
  assert.deepEqual(foes.loot.claim(seat, claimOf(foes, canon, { bq: [first] })), [[first.id, 1]], 'one of the stack');
  assert.deepEqual([own.spent.has(bp), own.left.get(bp)], [false, full - 1], 'the place stands, with its count left');
  // the same character back on a new seat: its row at its welcome, at the count left and the signature it was rolled with
  const back = seatAt(box.holder.pos, { ci: seat.ci, renown: 45, sheet: stockSheet() });
  foes.loot.players.set(back.account, back);
  foes.loot.welcome(back);
  foes.loot.flush(foes.loot.players);
  const row = back.sent.flatMap((f) => readGsLoot(f).b).find((r) => r.k === canon);
  assert.ok(row, 'a new seat of the character is sent its bonus at its welcome');
  assert.deepEqual([RL.pieceCount(row.pieces[bp]), row.h], [full - 1, own.h]);
  const rest = takeBonus(seat, bp, own.pieces, full);
  assert.deepEqual(foes.loot.claim(back, claimOf(foes, canon, { bq: [rest] })), [[rest.id, full - 1]], 'the rest of it, whatever the claim asks');
  assert.ok(own.spent.has(bp), 'now spent');
  const more = takeBonus(seat, bp, own.pieces, 1);
  assert.deepEqual(foes.loot.claim(back, claimOf(foes, canon, { bq: [more] })), [[more.id, 0]], 'and gone');
  const uid = (place, bonus, before) => grantUid({ room: foes.key, canon, g: box.terms.g, bonus, p: place, ci: seat.ci, ...(before === null ? {} : { before }) });
  const fromStack = grants.filter((g) => g.bonus && g.canon === canon && g.p === bp);
  assert.deepEqual(fromStack.map((g) => [g.item?.stackCount ?? g.gold, g.uid]), [[1, uid(bp, true, 0)], [full - 1, uid(bp, true, 1)]], 'two grants, two ids');
  // a pile's gold, a coin at a time; then a single piece
  const pile = [...foes.loot.boxes.keys()].find((k) => k.startsWith('loot:') && isGoldPieces(foes.loot._base(foes.loot.boxes.get(k)).items[0]));
  assert.ok(pile, 'a pile with gold (guard)');
  const pbox = foes.loot.boxes.get(pile);
  seat.shadow.motor.pos = [...pbox.holder.pos];
  const coins = [take(seat, 0, 1), take(seat, 0, 1)];
  assert.deepEqual(foes.loot.claim(seat, claimOf(foes, pile, { q: coins })), coins.map((c) => [c.id, 1]));
  const pileUid = (p, before) => grantUid({ room: foes.key, canon: pile, g: pbox.terms.g, bonus: false, p, ci: seat.ci, ...(before === null ? {} : { before }) });
  assert.deepEqual(grants.filter((g) => g.canon === pile).map((g) => [g.gold, g.uid]), [[1, pileUid(0, 0)], [1, pileUid(0, 1)]], 'each coin its own id');
  const lone = (it) => !isGoldPieces(it) && !Number.isInteger(it.stackCount);
  const [solo, sbox] = [...foes.loot.boxes].find(([, b]) => foes.loot._base(b).items.some(lone)) ?? [];
  assert.ok(solo, 'a container with a single piece (guard)');
  const single = foes.loot._base(sbox).items.findIndex(lone);
  seat.shadow.motor.pos = [...sbox.holder.pos];
  foes.loot.claim(seat, claimOf(foes, solo, { q: [take(seat, single, 1)] }));
  const soloUid = grantUid({ room: foes.key, canon: solo, g: sbox.terms.g, bonus: false, p: single, ci: seat.ci });
  assert.equal(grants.at(-1).uid, soloUid, 'a single piece\'s id is where it came from and who took it');
  assert.equal(new Set(grants.map((g) => g.uid)).size, grants.length, 'no two grants share an id');
});

test('loot: a seat\'s character is its token\'s realm character, and its bonus waits for its record\'s read', async () => {
  const realm = { ...REALM, lv: 45 };
  const spent = new Map([['x|y', [1]]]);
  const stood = (who, read, asked = true) => {
    const seat = { level: 3 };
    standLootSeat(seat, { who, read, asked });
    return seat;
  };
  const turn = () => new Promise((r) => setImmediate(r));
  let s = stood(realm, { record: { lootSpent: spent, level: 9 }, hidden: null });
  assert.deepEqual([s.ci, s.renown, s.lootSpent, s.lootRead], [REALM.ci, 45, spent, true], 'a record read');
  s = stood(realm, { record: null, hidden: null });
  assert.deepEqual([s.ci, s.lootSpent, s.lootRead], [REALM.ci, null, true], 'no save yet: its character all the same, and nothing spent');
  for (const [who, why] of [[{ ...realm, rc: 0 }, 'not a realm character'], [{ ...realm, ci: 'char0001' }, 'no realm id'], [{ ...realm, ci: 7 }, 'not a string'], [{ lv: 45 }, 'none']]) {
    assert.equal(stood(who, { record: null, hidden: null }).ci, null, why);
  }
  assert.equal(stood(realm, null).lootRead, false, 'the account service not reached');
  assert.equal(stood(realm, { record: null, hidden: null, refused: true }).lootRead, false, 'a read refused');
  assert.equal(stood(realm, null, false).lootRead, true, 'no account service: no record to wait for');
  assert.equal(stood(realm, { record: null, hidden: null }).lootServed, true, 'a record read: the welcome says the server rolls its bonus');
  assert.equal(stood(realm, { record: null, hidden: null, late: new Promise(() => {}) }).lootServed, true, 'a read still coming may yet answer');
  assert.equal(stood(realm, { record: null, hidden: null, refused: true }).lootServed, false, 'a read refused: no bonus to roll');
  assert.equal(stood(realm, null).lootServed, false, 'nor the account service not reached');
  assert.equal(stood({ lv: 45 }, { record: null, hidden: null }).lootServed, false, 'nor a seat with no realm character');
  // a read handed in late answers when it comes, unless it was refused or the seat left
  const later = () => {
    let answer = () => {};
    const late = new Promise((r) => (answer = r));
    return { late, answer };
  };
  let read = later();
  s = stood(realm, { record: null, hidden: null, late: read.late });
  assert.equal(s.lootRead, false, 'waits');
  read.answer({ record: { lootSpent: spent, level: 12 }, hidden: null });
  await turn();
  assert.deepEqual([s.lootRead, s.lootSpent, s.level], [true, spent, 12], 'answered');
  read = later();
  s = stood(realm, { record: null, hidden: null, late: read.late });
  read.answer({ record: null, hidden: null, refused: true });
  await turn();
  assert.equal(s.lootRead, false, 'refused late');
  read = later();
  s = stood(realm, { record: null, hidden: null, late: read.late });
  s.left = true;
  read.answer({ record: { lootSpent: spent }, hidden: null });
  await turn();
  assert.equal(s.lootRead, false, 'the seat left first');
});

test('loot: a seat with no realm character is rolled no bonus and sent none; one whose read has not answered waits - every container it was told of held, its bonus claims refused - and is served each once it has', { skip }, async () => {
  const { foes } = await roomFoes(PARITY);
  const anon = seatAt([0, 0, 0], { account: 'acct0009', rid: 'seat0009', ci: null, renown: 45 });
  const slow = seatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002', ci: 'char0002', renown: 45, lootRead: false });
  foes.loot.players = new Map([anon, slow].map((s) => [s.account, s]));
  for (const [i] of foes.foes.entries()) kill(foes, i, anon);
  for (const [k, box] of foes.loot.boxes) {
    anon.shadow.motor.pos = [...box.holder.pos];
    foes.loot.claim(anon, claimOf(foes, k));
    const bare = { ...takeBonus(anon, 0, []), bh: undefined };
    assert.deepEqual(foes.loot.claim(anon, claimOf(foes, k, { bq: [bare] })), [[bare.id, 0]], `${k}: a bonus claim with no character is refused`);
  }
  assert.ok([...foes.loot.boxes.values()].every((box) => box.bonus.size === 0), 'no bonus rolled for a seat with no realm character');
  foes.loot.flush(foes.loot.players);
  assert.deepEqual(anon.sent.flatMap((f) => readGsLoot(f).b), [], 'and none sent');
  // a container where the slow seat's character, once read, has a bonus
  const twin = { ...slow, lootRead: true };
  const canon = [...foes.loot.boxes.keys()].find((k) => foes.loot._bonus(foes.loot.boxes.get(k), twin).pieces.length);
  assert.ok(canon, 'a container with a bonus for the character (guard)');
  for (const box of foes.loot.boxes.values()) box.bonus.clear();
  const box = foes.loot.boxes.get(canon);
  slow.shadow.motor.pos = [...box.holder.pos];
  slow.sent.length = 0;
  foes.loot.claim(slow, claimOf(foes, canon));
  const told = [...foes.loot.boxes.keys()].sort();
  assert.deepEqual([box.bonus.size, [...(foes.loot.waiting.get(slow) ?? [])].sort()], [0, told], 'the open waits beside every container the seat was told of, and rolls nothing');
  const unread = foes.loot.refused.unread;
  const early = takeBonus(slow, 0, []);
  assert.deepEqual(foes.loot.claim(slow, claimOf(foes, canon, { bq: [early] })), [[early.id, 0]], 'a bonus claim before the read is refused');
  assert.equal(foes.loot.refused.unread, unread + 1);
  foes.loot.flush(foes.loot.players);
  assert.deepEqual(slow.sent.flatMap((f) => readGsLoot(f).b), [], 'nothing sent before the read');
  slow.lootRead = true;
  foes.loot.flush(foes.loot.players);
  const rows = slow.sent.flatMap((f) => readGsLoot(f).b);
  const served = told.map((k) => [k, foes.loot.boxes.get(k).bonus.get('char0002').h]);
  assert.deepEqual(rows.map((r) => [r.k, r.h]).sort(), served.sort(), 'served once read: the bonus of each container it was told of');
  assert.ok(rows.some((r) => r.k === canon), 'the one it opened among them');
  assert.equal(foes.loot.waiting.size, 0);
});

test('loot: a bonus rolls at the seat\'s level held to the room\'s bounds - past the top at the top, and none or below one at one', { skip }, async () => {
  const { foes } = await roomFoes(PARITY);
  const seat = seatAt([0, 0, 0], { renown: 45 });
  foes.loot.players = new Map([[seat.account, seat]]);
  const levels = new Set();
  const sheet = stockSheet();
  seat.sheet = new Proxy(sheet, {
    get: (target, name) => {
      levels.add(rollerLevel());
      const value = Reflect.get(target, name);
      return typeof value === 'function' ? value.bind(target) : value;
    },
  });
  for (const [i] of foes.foes.entries()) kill(foes, i, seat);
  const body = [...foes.loot.boxes.keys()].find((k) => {
    levels.clear();
    foes.loot._bonus(foes.loot.boxes.get(k), seat);
    return k.startsWith('corpse:') && levels.size;
  });
  assert.ok(body, 'a body whose bonus reads the sheet (guard)');
  const box = foes.loot.boxes.get(body);
  for (const [level, want] of [[1e9, RL.ROOM_LEVEL_MAX], [Number.NaN, 1], [-5, 1], [null, 1], [7.9, 7]]) {
    box.bonus.delete(seat.ci);
    levels.clear();
    seat.level = level;
    foes.loot._bonus(box, seat);
    assert.deepEqual([...levels], [want], `a seat at ${level}`);
  }
});

test(`loot: a seat is judged where the server trusts its body - one just placed or jumped is refused until it has stood ${SETTLE_MS} ms, and under the law a placement with no cause is put back`, { skip }, async () => {
  const grants = [];
  const { foes } = await roomFoes(PARITY, { onGrant: (g) => grants.push(g) });
  const flags = [];
  const seat = seatAt([0, 0, 0]);
  seat.shadow = new MovementShadow({ level: foes.level, stats: { speed: 50, running: 30, swimming: 30 }, report: (f) => flags.push(f), enforce: true });
  foes.loot.players = new Map([[seat.account, seat]]);
  const collider = foes.level.collider;
  let now = 1000;
  const say = (pos, anchor = false) => {
    seat.shadow.push(readInputBatch({ t: 'in', f: [encodeFrame(1 / 60, STILL, 0, 0)], p: [...pos], ...(anchor ? { anchor: true } : {}) }));
    seat.shadow.step((now += 50));
  };
  const stand = (pos) => {
    for (const end = now + SETTLE_MS; now < end; ) say(pos);
  };
  const start = floorLanding(collider, seat.shadow._wayIn());
  const canon = [...foes.loot.boxes.keys()].find((k) => {
    const box = foes.loot.boxes.get(k);
    return box.holder.pile && foes.loot._base(box).items.length >= 2 && foes.loot.refusal({ shadow: { anchored: true, motor: { pos: start } } }, box) === 'far';
  });
  assert.ok(canon, 'a pile of two pieces or more, out of reach of the way in (guard)');
  const pile = foes.loot.boxes.get(canon);
  const at = floorLanding(collider, [pile.holder.pos[0], pile.holder.pos[1] + 0.1, pile.holder.pos[2]]);
  const placed = foes.loot.refused.placed;
  const base = foes.loot._base(pile);
  const [first, second] = base.items.flatMap((it, p) => (it ? [p] : []));
  const claim = (p) => foes.loot.claim(seat, claimOf(foes, canon, { q: [take(seat, p, RL.pieceCount(base.items[p]))] }))[0][1];
  // its first placement at the way in, then one the server ordered at the pile (placeCause.js grant)
  say(start);
  stand(start);
  seat.shadow.causes.grant(at, now);
  say(at, true);
  assert.equal(claim(first), 0, 'placed at the pile: refused until it has stood there');
  stand(at);
  assert.ok(claim(first) > 0, 'stood there its time: granted');
  say(start, true);
  stand(start);
  say(at, true);
  assert.equal(claim(second), 0, 'back at the pile, where it stood before: refused');
  say(start, true);
  assert.equal(foes.loot.refused.placed, placed + 2, 'each refusal counted');
  say(at, true);
  stand(at);
  assert.ok(claim(second) > 0, 'a jump that stands its time at the pile, in the open, is trusted');
  assert.equal(grants.length, 2);
  assert.deepEqual(flags, [], 'each placement had its cause');
  // a body whose first word is that it stands at the pile is put back at the way in, and takes nothing
  seat.shadow = new MovementShadow({ level: foes.level, stats: { speed: 50, running: 30, swimming: 30 }, report: (f) => flags.push(f), enforce: true });
  seat.shadow.placeLaw = 'on';
  say(at);
  assert.deepEqual(flags.map((f) => f.why), ['placed']);
  assert.ok(foes.loot.refusal(seat, pile), 'refused');
});
