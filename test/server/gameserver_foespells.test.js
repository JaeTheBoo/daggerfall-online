// A foe's spell landed by the server on the seat it meets (game-server/src/seatMagic.js, spells.js _landed), under
// GS_FOE_SPELLS=server: the save, the damage and what lingers are the server's own, by the room's dice, and a seat
// the server holds paralysed or silenced is refused what its page's own rule would stop. Each spell here is one a foe
// casts, read from the game's files.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { skip, room, caster, castOf, fx } from './spellRoom.mjs';
import { SeatMagic, savedWards, LINGER_CODE, SPELL_WORD, FOE_SPELL_MODES } from '../../game-server/src/seatMagic.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { foeSpellsFromEnv } from '../../game-server/src/gameServer.js';
import { readGsHarm, readGsShot } from '../../src/net/gsWire.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { seatPlayer, seatLeave } from '../../game-server/src/seats.js';
import { dungeonLevel } from '../../game-server/src/levels.js';
import { files, PARITY } from './gsLootSeats.mjs';

const SHOCK = 8;
const SPELL_SHIELD = 22;
const SILENCE = 23;
const WIZARD_REND = 34;
const PARALYSIS = 50;
const SLEEP = 51;
const VAMPIRIC_TOUCH = 52;
const FREE_ACTION = 10;
/** The room's dice as a list, then high rolls: a high roll fails a save and a chance. */
const dice = (...list) => () => (list.length ? list.shift() : 0.99);
/** A room whose foes' spells the server lands, a seat in it and the foe beside it. */
async function served(spells = []) {
  const { foes, used: [f], book } = await room([[1.2, 0, 0]]);
  foes.spells.landsOnSeats();
  foes.nowMs = 1000;
  const seat = caster([0, 0, 0], spells.map((i) => book.get(i)));
  const L = foes.vitals.ledger(seat, 1000);
  return { foes, f, book, seat, L, magic: foes.spells.magic, last: () => seat.sent.at(-1) };
}

test('the setting: a foe’s spell is the page’s unless GS_FOE_SPELLS says the server, and no other word is taken', { skip }, async () => {
  assert.deepEqual([...FOE_SPELL_MODES], ['page', 'server']);
  assert.deepEqual([foeSpellsFromEnv(undefined), foeSpellsFromEnv(''), foeSpellsFromEnv('page'), foeSpellsFromEnv('server')], ['page', 'page', 'page', 'server']);
  assert.throws(() => foeSpellsFromEnv('on'), /GS_FOE_SPELLS must be one of page, server/);
  const { foes, used: [f], book } = await room([[1.2, 0, 0]]);
  assert.equal(foes.spells.magic, null, 'a room as it was');
  assert.ok(new RoomFoes({ level: foes.level, log: () => {}, foeSpells: 'server' }).spells.magic instanceof SeatMagic);
  assert.equal(new RoomFoes({ level: foes.level, log: () => {} }).spells.magic, null);
  // the page's way: the frame names the spell and nothing of its landing
  const seat = caster([0, 0, 0], []);
  foes.spells._harm(seat, f, book.get(SHOCK));
  assert.deepEqual(seat.sent, [{ t: 'harm', i: f.i, dmg: 0, sp: SHOCK, sl: f.entity.level }]);
});

test('a foe’s Shock: the server rolls the save and the damage, takes it off its count as a blow with a word and a seed, and the frame says it', { skip }, async () => {
  const { foes, f, book, seat, L, last } = await served();
  const full = L.hp;
  foes.rolls = dice();
  foes.spells._harm(seat, f, book.get(SHOCK));
  const hit = last();
  assert.deepEqual([hit.t, hit.i, hit.sp, hit.sl, hit.rf], ['harm', f.i, SHOCK, f.entity.level, undefined]);
  assert.ok(Number.isInteger(hit.dmg) && hit.dmg > 0, `the save failed: ${hit.dmg}`);
  assert.deepEqual([Number.isInteger(hit.w), Number.isInteger(hit.ev), hit.sv], [true, true, { o: 0, fx: [] }]);
  assert.equal(L.hp, full - hit.dmg, 'the count took what the frame says');
  assert.match(L.blows.at(-1).kind, /^spell of a /);
  assert.equal(readGsHarm(hit).sp, SHOCK, 'a frame the page reads');
  // the save made: nothing lands, and the frame carries no word
  foes.rolls = () => 0;
  foes.spells._harm(seat, f, book.get(SHOCK));
  assert.deepEqual([last().dmg, last().w, L.hp], [0, undefined, full - hit.dmg]);
  // a foe whose blows are scaled: the spell's landing scales it once, and the count takes that number
  f.entity.damageScale = 3;
  foes.rolls = dice();
  const before = L.hp;
  foes.spells._harm(seat, f, book.get(SHOCK));
  assert.ok(last().dmg > hit.dmg, 'scaled by its caster');
  assert.equal(L.hp, before - last().dmg, 'and not again by the count');
});

test('a foe’s Paralysis: the server holds the seat for the spell’s rounds, refuses its blow, and tells it when the hold ends', { skip }, async () => {
  const { foes, f, book, seat, magic, last } = await served();
  assert.equal(magic.paralysed(seat), false);
  // the chance rolls low and passes, the save rolls high and fails
  foes.rolls = dice(0, 0.99);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  const hit = last();
  assert.equal(hit.dmg, 0);
  assert.equal(hit.sv.o & SPELL_WORD.held, SPELL_WORD.held);
  assert.equal(hit.sv.fx.length, 1);
  const [code, rounds] = hit.sv.fx[0];
  assert.deepEqual([code, rounds > 0], [LINGER_CODE.paralyze, true]);
  assert.equal(magic.paralysed(seat), true);
  // its blow is refused while it is held, and a seat nothing holds swings as it did
  const struck = () => foes.hit(seat, { i: f.i, kind: 'melee', dmg: 0 }, (foes.nowMs += 2000));
  assert.equal(struck(), null);
  assert.equal(last().no, 1, 'the blow’s answer says it was refused');
  // and its shot, before its bow is so much as looked for
  const shot = readGsShot({ t: 'shot', n: 1, o: [0, 1.7, 0], d: [1, 0, 0], dr: 1000, w: [130, 0] });
  assert.equal(foes.shots.loose(seat, shot, foes.nowMs), null);
  assert.match(foes.shots.summary(seat), /1 refused \(1 for shooting while paralysed\)/);
  // the rounds run on the room's clock; the last one's end is told
  let at = foes.nowMs;
  for (let k = 0; k <= rounds + 1 && magic.paralysed(seat); k++) magic.step((at += ROUND_MS));
  assert.equal(magic.paralysed(seat), false);
  assert.deepEqual(seat.sent.filter((m) => m.t === 'fx').at(-1), { t: 'fx', l: [] });
  foes.nowMs = at;
  assert.notEqual(struck(), null, 'free, it swings');
  // the chance failed, or the save made: no hold
  foes.rolls = dice(0.99);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  assert.deepEqual([last().sv.o, last().sv.fx, magic.paralysed(seat)], [SPELL_WORD.failed, [], false]);
  foes.rolls = dice(0, 0);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  assert.deepEqual([last().sv.o, magic.paralysed(seat)], [SPELL_WORD.saved, false]);
});

test('a foe’s Silence: the seat’s cast is refused while the server holds it silenced', { skip }, async () => {
  const { foes, f, book, seat, magic, last } = await served([SHOCK]);
  foes.rolls = dice(0, 0.99);
  foes.spells._harm(seat, f, book.get(SILENCE));
  assert.deepEqual([last().sv.fx[0][0], magic.silenced(seat), magic.paralysed(seat)], [LINGER_CODE.silenced, true, false]);
  foes.rolls = dice();
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, book.get(SHOCK), f), 3000), { refused: 'silenced' });
  let at = 3000;
  for (let k = 0; k < 400 && magic.silenced(seat); k++) magic.step((at += ROUND_MS));
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, book.get(SHOCK), f, 2), at + 5000), { landed: 1 }, 'its rounds over, the cast lands');
});

test('Wizard Rend takes magicka, Sleep drains fatigue each round, and a Vampiric Touch gives its caster what it took', { skip }, async () => {
  const { foes, f, book, seat, L, magic, last } = await served();
  foes.rolls = dice();
  foes.spells._harm(seat, f, book.get(WIZARD_REND));
  assert.ok(last().sv.m > 0, 'the magicka it took is said');
  assert.equal(last().sv.o & SPELL_WORD.failed, SPELL_WORD.failed, 'its paralysis failed its chance on a high roll');
  // Sleep lingers, and each of the room's rounds says what it drained
  foes.spells._harm(seat, f, book.get(SLEEP));
  assert.equal(last().sv.fx.find((x) => x[0] === LINGER_CODE.continuousDamageFatigue)?.[1] > 0, true);
  seat.sent.length = 0;
  // the room's own step runs the rounds
  foes.spells.step(foes.nowMs + ROUND_MS, 0.05);
  const round = seat.sent.find((m) => m.t === 'fx');
  assert.ok(round?.f > 0 && Array.isArray(round.l), JSON.stringify(seat.sent));
  // a Transfer: the seat's count falls, and the foe's health rises on the server
  f.entity.health = 3;
  const before = L.hp;
  foes.spells._harm(seat, f, book.get(VAMPIRIC_TOUCH));
  assert.ok(last().dmg > 0 && L.hp === before - last().dmg);
  assert.ok(f.entity.health > 3, 'its caster healed');
});

test('a spell the server reflects turns on its foe at once, with no word asked of the page', { skip }, async () => {
  const { foes, f, book, seat, L, last } = await served();
  const s = foes.spells._seat(seat, foes.nowMs);
  s.mirror = { chance: 100, until: Infinity };
  const [mine, theirs] = [L.hp, f.entity.health];
  foes.rolls = dice(0);
  foes.spells._harm(seat, f, book.get(SHOCK));
  assert.deepEqual([last().dmg, last().sv, last().rf, s.sent.length], [0, { o: SPELL_WORD.reflected, fx: [] }, undefined, 0]);
  assert.equal(L.hp, mine);
  assert.ok(f.entity.health < theirs, 'the shock landed on its caster');
});

test('the wards the server sees: a self cast it judged keeps a spell off, Free Action lets no hold stand, a Dispel Magic ends what it holds', { skip }, async () => {
  const { foes, f, book, seat, L, magic, last } = await served();
  // a Spell Shield the seat cast on itself: a low roll is under its chance, and the shock is resisted
  magic.selfCast(seat, book.get(SPELL_SHIELD), 20, foes.nowMs);
  assert.ok(magic.of(seat, foes.nowMs).target.activeEffects.some((a) => a.kind === 'spellResistance' && a.chance > 0));
  const hp = L.hp;
  foes.rolls = dice(0);
  foes.spells._harm(seat, f, book.get(SHOCK));
  assert.deepEqual([last().dmg, last().sv.o, L.hp], [0, SPELL_WORD.resisted, hp]);
  // paralysed, then a Free Action: the entry runs on and holds nothing
  foes.rolls = dice(0.99, 0, 0.99);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  assert.equal(magic.paralysed(seat), true);
  magic.selfCast(seat, book.get(FREE_ACTION), 20, foes.nowMs);
  assert.equal(magic.paralysed(seat), false);
  assert.deepEqual(last(), { t: 'fx', l: [] }, 'a hold a ward keeps off is not said to the page');
  // a Dispel Magic ends every effect the server holds for the seat, and the seat is told
  magic.selfCast(seat, { rangeType: 0, effects: [fx(6, 0)] }, 20, foes.nowMs);
  assert.deepEqual([magic.of(seat, foes.nowMs).target.activeEffects, last()], [[], { t: 'fx', l: [] }]);
  // a spell with nothing of these in it leaves the target alone
  magic.selfCast(seat, book.get(SHOCK), 20, foes.nowMs);
  assert.deepEqual(magic.of(seat, foes.nowMs).target.activeEffects, []);
  // held again, and a Cure Paralyzation the seat casts on itself ends the hold
  foes.rolls = dice(0, 0.99);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  assert.equal(magic.paralysed(seat), true);
  foes.rolls = dice(0);
  magic.selfCast(seat, { name: 'Cure', rangeType: 0, effects: [fx(3, 2)] }, 20, foes.nowMs);
  assert.deepEqual([magic.paralysed(seat), last()], [false, { t: 'fx', l: [] }]);
});

test('a ward the record saved counts no further than the record itself casts, and its rounds run from the welcome', { skip }, async () => {
  const { book } = await room([[1.2, 0, 0]]);
  const sheet = caster([0, 0, 0], []).sheet;
  sheet.activeEffects = [{ kind: 'spellResistance', chance: 100, roundsRemaining: 500 }, { kind: 'paralyze', roundsRemaining: 9 }, { kind: 'freeAction', roundsRemaining: 500, permanent: true }];
  assert.deepEqual(savedWards(sheet, 0, 0, book, ROUND_MS), [], 'a record that casts no ward keeps none, whatever its save says');
  sheet.spells = [book.get(SPELL_SHIELD)];
  const [ward, ...rest] = savedWards(sheet, 0, 0, book, ROUND_MS);
  assert.deepEqual([rest.length, ward.kind, ward.saved], [0, 'spellResistance', true]);
  assert.ok(ward.chance > 0 && ward.chance < 100 && ward.roundsRemaining > 0 && ward.roundsRemaining < 500, JSON.stringify(ward));
  // some rounds on: fewer left; past its rounds: gone
  assert.equal(savedWards(sheet, 0, 2 * ROUND_MS, book, ROUND_MS)[0].roundsRemaining, ward.roundsRemaining - 2);
  assert.deepEqual(savedWards(sheet, 0, ward.roundsRemaining * ROUND_MS, book, ROUND_MS), []);
  // a new sheet, a record read again: what a foe's spell left stays, and the saved wards are read from the new one
  const { foes, f, seat, magic } = await served();
  foes.rolls = dice(0, 0.99);
  foes.spells._harm(seat, f, foes.spells.book.get(PARALYSIS));
  const again = caster([0, 0, 0], [book.get(SPELL_SHIELD)]).sheet;
  again.activeEffects = [{ kind: 'spellResistance', chance: 100, roundsRemaining: 500 }];
  seat.sheet = again;
  const kinds = magic.of(seat, foes.nowMs).target.activeEffects.map((a) => a.kind).sort();
  assert.deepEqual(kinds, ['paralyze', 'spellResistance']);
  assert.equal(magic.paralysed(seat), true);
  // read once more: the last sheet's saved ward does not stand beside the new sheet's
  const third = caster([0, 0, 0], [book.get(SPELL_SHIELD)]).sheet;
  third.activeEffects = [{ kind: 'spellResistance', chance: 100, roundsRemaining: 500 }];
  seat.sheet = third;
  assert.deepEqual(magic.of(seat, foes.nowMs).target.activeEffects.map((a) => a.kind).sort(), ['paralyze', 'spellResistance']);
});

test('a death ends what a foe’s spell left on the seat, its wards stay, and its page is told', { skip }, async () => {
  const { foes, f, book, seat, L, magic, last } = await served();
  magic.selfCast(seat, book.get(SPELL_SHIELD), 20, foes.nowMs);
  foes.rolls = dice(0.99, 0, 0.99, 0.99, 0, 0.99);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  foes.spells._harm(seat, f, book.get(SILENCE));
  assert.deepEqual([magic.paralysed(seat), magic.silenced(seat)], [true, true]);
  // the page's own word of its death is a death on the count
  foes.vitals._die(L, foes.nowMs, 'its own', true);
  assert.deepEqual([magic.paralysed(seat), magic.silenced(seat), last()], [false, false, { t: 'fx', l: [] }]);
  assert.deepEqual(magic.of(seat, foes.nowMs).target.activeEffects.map((a) => a.kind), ['spellResistance']);
  // a seat that holds nothing is told nothing
  const sent = seat.sent.length;
  magic.died(seat, foes.nowMs);
  magic.died(caster([0, 0, 0], [], 'seat0002'), foes.nowMs);
  assert.equal(seat.sent.length, sent);
});

test('a seat of a room that lands its foes’ spells: its body is held while the server holds it paralysed', { skip, timeout: 120_000 }, async () => {
  const rooms = new RoomTable({ placeOf: (key) => dungeonLevel(files, key), log: () => {} });
  const conn = { send: () => {}, close: () => {}, open: () => true };
  const seated = (account, foeSpells) => seatPlayer({ rooms, conn, roomKey: PARITY, who: { s: account, n: account, cl: 5, wa: [1, 0] }, hello: { tok: 't', vt: 1 }, log: () => {}, clock: () => 1000, foes: true, vitals: 'enforce', ...(foeSpells ? { foeSpells } : {}) });
  const seat = seated('acct-held', 'server');
  await seat.welcomed;
  const room = rooms.get(PARITY);
  await room.foes.ready;
  const magic = room.foes.spells.magic;
  assert.ok(magic instanceof SeatMagic, 'the setting reached the room');
  assert.equal(seat.shadow.held(), false);
  const f = room.foes.foes.find((x) => !x.dead);
  room.foes.rolls = dice(0, 0.99);
  room.foes.spells._harm(seat, f, room.foes.spells.book.get(PARALYSIS));
  assert.deepEqual([magic.paralysed(seat), seat.shadow.held()], [true, true]);
  magic.died(seat, 2000);
  assert.equal(seat.shadow.held(), false);
  seatLeave(rooms, seat, 3000, () => {});
  // a room as it was: no magic, and a body nothing holds
  const other = new RoomTable({ placeOf: (key) => dungeonLevel(files, key), log: () => {} });
  const plain = seatPlayer({ rooms: other, conn, roomKey: PARITY, who: { s: 'acct-plain', n: 'plain', cl: 5, wa: [1, 0] }, hello: { tok: 't', vt: 1 }, log: () => {}, clock: () => 1000, foes: true, vitals: 'enforce' });
  await plain.welcomed;
  assert.deepEqual([other.get(PARITY).foes.spells.magic, plain.shadow.held()], [null, false]);
  seatLeave(other, plain, 3000, () => {});
});

test('a ward the seat casts on itself, judged by the server, stands on the target a foe’s spell lands on', { skip }, async () => {
  const { foes, f, book, seat, L, magic, last } = await served([SPELL_SHIELD]);
  foes.rolls = dice(0);
  const said = foes.spells.cast(seat, castOf(seat, book.get(SPELL_SHIELD), f), 3000);
  assert.equal(said?.refused, undefined, JSON.stringify(said));
  assert.ok(magic.of(seat, 3000).target.activeEffects.some((a) => a.kind === 'spellResistance' && a.chance > 0));
  const hp = L.hp;
  foes.rolls = dice(0);
  foes.spells._harm(seat, f, book.get(SHOCK));
  assert.deepEqual([last().dmg, last().sv.o, L.hp], [0, SPELL_WORD.resisted, hp]);
});
