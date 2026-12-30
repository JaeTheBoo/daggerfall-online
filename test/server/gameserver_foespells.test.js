// A foe's spell landed by the server on the seat it meets (game-server/src/seatMagic.js, spells.js _landed), under
// GS_FOE_SPELLS=server: the save, the damage and what lingers are the server's own, by the room's dice, and a seat
// the server holds paralysed or silenced is refused what its page's own rule would stop. Each spell here is one a foe
// casts, read from the game's files.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { skip, room, caster, castOf, fx } from './spellRoom.mjs';
import { SeatMagic, savedWards, heldWards, bottlesOf, LINGER_CODE, SPELL_WORD, FOE_SPELL_MODES, holdGraceMs, HOLD_GRACE_TRIP_MS, HOLD_GRACE_MAX_MS } from '../../game-server/src/seatMagic.js';
import { HOLD_MARGIN_MS } from '../../game-server/src/windups.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potionRecipes.js';
import { overridePotionRecipes } from '../../src/systems/potions.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { readGsVit } from '../../src/net/gsWire.js';
import { PATH_BY_ID, PATH_NUMBERS } from '../../src/systems/arcanePaths.js';
import { signatureSpell } from '../../src/systems/signatureSpells.js';
import { signatureSelfWard } from '../../src/systems/arcanePowers.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { equipItem, unequipItem } from '../../src/systems/equip.js';
import { chanceValue, isSpellResistanceEffect } from '../../src/systems/effects.js';
import { EFFECT_FLAGS } from '../../src/systems/spellcast.js';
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
const TOXIC_CLOUD = 29;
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
  const { spells: served } = new RoomFoes({ level: foes.level, log: () => {}, foeSpells: 'server' });
  assert.deepEqual([foes.spells.landsFoes, served.landsFoes], [false, true]);
  // either way the room keeps what a seat's own casts, gifts and bottles lay on it
  assert.deepEqual([foes.spells.magic instanceof SeatMagic, served.magic instanceof SeatMagic], [true, true]);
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

test('a seat that joins again in a hold is told at once what lingers on it, and the hold’s end comes to it', { skip }, async () => {
  const { foes, f, book, seat, magic } = await served();
  // what lingers is its account's, so a seat that joins again for the account finds it
  seat.account = 'acct-held';
  foes.rolls = dice(0, 0.99);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  const [, rounds] = seat.sent.at(-1).sv.fx[0];
  seat.left = true;
  const again = { ...seat, left: false, sent: [], send: (m) => again.sent.push(m) };
  magic.welcomed(again);
  assert.deepEqual(again.sent, [{ t: 'fx', l: [[LINGER_CODE.paralyze, rounds]] }]);
  magic.welcomed({ ...again, account: 'acct-none', send: () => assert.fail('nothing lingers on a seat no spell reached') });
  // the rounds' words follow the seat that is here
  const before = seat.sent.length;
  let at = foes.nowMs;
  for (let k = 0; k <= rounds + 1 && magic.paralysed(again); k++) magic.step((at += ROUND_MS));
  assert.deepEqual([again.sent.at(-1), seat.sent.length], [{ t: 'fx', l: [] }, before]);
  magic.welcomed({ ...again, send: () => assert.fail('nothing lingers any more') });
});

test('a gem ends a hold early and takes magicka that no cast cost: the page is told of both, and the last cast stands', { skip }, async () => {
  const { foes, f, book, seat, magic, last, L } = await served();
  assert.equal(magic.heldFor(seat, foes.nowMs), 0);
  foes.rolls = dice(0, 0.99);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  assert.equal(magic.heldFor(seat, foes.nowMs + 1500), 1500);
  magic.cured(seat, foes.nowMs + 1500);
  assert.deepEqual([magic.paralysed(seat), last()], [false, { t: 'fx', l: [] }]);
  L.m.lastCost = 12;
  magic.drained(seat, 7, foes.nowMs + 1500);
  assert.deepEqual([last().t, last().m, L.m.lastCost], ['fx', 7, 12]);
  const { length } = seat.sent;
  magic.drained(seat, 0, foes.nowMs + 1500);
  assert.equal(seat.sent.length, length, 'nothing taken, nothing said');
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

test('a foe’s Paralysis on a held seat renews the hold only past its save, and never holds a class Immune to Paralysis', { skip }, async () => {
  const { foes, f, book, seat, magic, last } = await served();
  const cast = (chanceRoll, saveRoll) => {
    foes.rolls = dice(chanceRoll, saveRoll);
    foes.spells._harm(seat, f, book.get(PARALYSIS));
    return last().sv;
  };
  const [[, whole]] = cast(0, 0.99).fx;
  let at = foes.nowMs;
  for (let round = 0; round < 2; round++) magic.step((at += ROUND_MS));
  foes.nowMs = at;
  const saved = cast(0, 0);
  const [[, left]] = saved.fx;
  assert.equal(saved.o & SPELL_WORD.saved, SPELL_WORD.saved);
  assert.ok(left < whole, `${left} of ${whole} rounds: the save made, the hold runs on as it was`);
  assert.equal(cast(0, 0.99).fx[0][1], whole, 'the save failed: the hold is whole again');

  const immune = await served();
  immune.seat.sheet.career = { ...immune.seat.sheet.career, immunityFlags: EFFECT_FLAGS.Paralysis };
  immune.foes.rolls = dice(0, 0.99);
  immune.foes.spells._harm(immune.seat, immune.f, immune.book.get(PARALYSIS));
  assert.deepEqual([immune.last().sv.fx, immune.last().sv.o, immune.magic.paralysed(immune.seat)], [[], 0, false]);
});

test('a foe’s poison spell takes nothing off a class Immune to Poison, and its share off any other', { skip }, async () => {
  for (const [immunityFlags, harmed] of [[0, true], [EFFECT_FLAGS.Poison, false]]) {
    const { foes, f, book, seat, L, last } = await served();
    seat.sheet.career = { ...seat.sheet.career, immunityFlags };
    const full = L.hp;
    foes.rolls = dice();
    foes.spells._harm(seat, f, book.get(TOXIC_CLOUD));
    assert.deepEqual([last().dmg > 0, L.hp < full], [harmed, harmed]);
  }
});

test('a hold’s grace: the seat’s steps are its own for its round trip and a batch after the hold lands, never longer than the most, once a hold', { skip }, async () => {
  // the seat's measured round trip and one batch's margin; a fair line's for a seat with no measure; never past the most
  assert.equal(holdGraceMs({ lagMs: 120 }), 120 + HOLD_MARGIN_MS);
  assert.equal(holdGraceMs({ lagMs: 0 }), HOLD_MARGIN_MS, 'a seat beside the server has a measure of nought, and still a batch on its way');
  assert.equal(holdGraceMs({}), HOLD_GRACE_TRIP_MS + HOLD_MARGIN_MS);
  assert.deepEqual([holdGraceMs({ lagMs: HOLD_GRACE_MAX_MS }), holdGraceMs({ lagMs: 60_000 })], [HOLD_GRACE_MAX_MS, HOLD_GRACE_MAX_MS], 'all a forged lag buys');
  assert.ok(HOLD_GRACE_TRIP_MS + HOLD_MARGIN_MS < HOLD_GRACE_MAX_MS && HOLD_GRACE_MAX_MS <= 400);
  const { foes, f, book, seat, magic } = await served();
  seat.lagMs = 100;
  const grace = holdGraceMs(seat);
  assert.equal(magic.stilled(seat, foes.nowMs), false, 'a seat nothing holds is stilled at no time');
  const land = (at) => {
    foes.nowMs = at;
    foes.rolls = dice(0, 0.99);
    foes.spells._harm(seat, f, book.get(PARALYSIS));
    assert.equal(magic.paralysed(seat), true);
  };
  const stilledAt = (...times) => times.map((at) => magic.stilled(seat, at));
  land(5000);
  assert.deepEqual(stilledAt(4000, 5000, 5000 + grace, 5000 + grace + 1, 60_000), [false, false, false, true, true], 'the steps that came by the grace’s end, and none after');
  assert.equal(magic.stilled(seat), true, 'a step with no time has no grace');
  // a second Paralysis on a seat already held begins nothing: the page stands already
  land(9000);
  assert.deepEqual(stilledAt(9000, 9000 + grace), [true, true]);
  // the hold over, the next hold has its own grace, by the round trip measured then
  let at = 9000;
  for (let k = 0; k < 400 && magic.paralysed(seat); k++) magic.step((at += ROUND_MS));
  assert.deepEqual([magic.paralysed(seat), magic.stilled(seat, at + 1)], [false, false]);
  seat.lagMs = 20;
  land(at + 10_000);
  assert.deepEqual(stilledAt(at + 10_000 + 20 + HOLD_MARGIN_MS, at + 10_000 + 20 + HOLD_MARGIN_MS + 1), [false, true]);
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
  const seated = (account, foeSpells) => seatPlayer({ rooms, conn, roomKey: PARITY, who: { s: account, n: account, cl: 5, wa: [1, 0] }, hello: { tok: 't', vt: 1 }, log: () => {}, clock: () => 1000, foes: true, vitals: 'enforce', ...(foeSpells ? { foeSpells, heldSwings: 'log' } : {}) });
  const seat = seated('acct-held', 'server');
  await seat.welcomed;
  const room = rooms.get(PARITY);
  await room.foes.ready;
  const magic = room.foes.spells.magic;
  assert.ok(magic instanceof SeatMagic, 'the setting reached the room');
  assert.equal(room.foes.heldSwings, 'log', 'and so did the held foes\' clock\'s');
  assert.equal(seat.shadow.held(), false);
  const f = room.foes.foes.find((x) => !x.dead);
  room.foes.rolls = dice(0, 0.99);
  room.foes.spells._harm(seat, f, room.foes.spells.book.get(PARALYSIS));
  assert.deepEqual([magic.paralysed(seat), seat.shadow.held()], [true, true]);
  // the body asks by a step's arrival: inside the hold's grace the step is the page's own
  const landed = room.foes.nowMs;
  assert.deepEqual([seat.shadow.held(landed + holdGraceMs(seat)), seat.shadow.held(landed + holdGraceMs(seat) + 1)], [false, true]);
  magic.died(seat, 2000);
  assert.equal(seat.shadow.held(), false);
  seatLeave(rooms, seat, 3000, () => {});
  // a room whose pages land a foe's spell: none is landed here, and nothing holds the body
  const other = new RoomTable({ placeOf: (key) => dungeonLevel(files, key), log: () => {} });
  const plain = seatPlayer({ rooms: other, conn, roomKey: PARITY, who: { s: 'acct-plain', n: 'plain', cl: 5, wa: [1, 0] }, hello: { tok: 't', vt: 1 }, log: () => {}, clock: () => 1000, foes: true, vitals: 'enforce' });
  await plain.welcomed;
  assert.deepEqual([other.get(PARITY).foes.spells.landsFoes, plain.shadow.held(), other.get(PARITY).foes.heldSwings], [false, false, 'page']);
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

/** A ring that casts the stock spell `index` while it is worn. */
const ringOf = (index) => Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), { enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenHeld, param: index }] });

test('a worn piece that casts a ward while held keeps a foe’s spell off while it is worn, and not once it is taken off', { skip }, async () => {
  const { foes, f, book, seat, L, magic, last } = await served();
  const free = ringOf(FREE_ACTION);
  seat.sheet.items.push(free);
  assert.deepEqual(heldWards(seat.sheet, book), [], 'carried and not worn: nothing');
  const other = caster([0, 0, 0], []).sheet;
  const used = Object.assign(ringOf(FREE_ACTION), { enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenUsed, param: FREE_ACTION }] });
  other.items.push(used);
  equipItem(other, used);
  assert.deepEqual(heldWards(other, book), [], 'a worn piece that casts only when used holds no ward');
  equipItem(seat.sheet, free);
  assert.deepEqual(heldWards(seat.sheet, book).map((a) => [a.kind, a.permanent, a.held]), [['freeAction', true, true]]);
  foes.rolls = dice(0, 0.99);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  assert.deepEqual([magic.paralysed(seat), last().sv.fx], [false, []], 'a ring of Free Action: no hold stands');
  // taken off: the next one holds
  unequipItem(seat.sheet, free);
  foes.rolls = dice(0, 0.99);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  assert.equal(magic.paralysed(seat), true);
  // put on again: by the next round the hold is off, and the page is told
  equipItem(seat.sheet, free);
  magic.step(foes.nowMs + ROUND_MS);
  assert.deepEqual([magic.paralysed(seat), seat.sent.filter((m) => m.t === 'fx').at(-1)], [false, { t: 'fx', l: [] }]);
  // a ring of Spell Shield resists at its spell's chance at the record's level, and a Dispel Magic does not take it off
  const shield = ringOf(SPELL_SHIELD);
  seat.sheet.items.push(shield);
  equipItem(seat.sheet, shield);
  const chance = chanceValue(book.get(SPELL_SHIELD).effects.find((e) => e.type >= 0 && isSpellResistanceEffect(e)), seat.sheet.level);
  assert.deepEqual(heldWards(seat.sheet, book).find((a) => a.kind === 'spellResistance'), { kind: 'spellResistance', chance, permanent: true, held: true });
  magic.selfCast(seat, { rangeType: 0, effects: [fx(6, 0)] }, 20, foes.nowMs);
  const hp = L.hp;
  foes.rolls = dice(0);
  foes.spells._harm(seat, f, book.get(SHOCK));
  assert.deepEqual([last().dmg, last().sv.o, L.hp], [0, SPELL_WORD.resisted, hp]);
  // a seat that left wears nothing the server keeps: once nothing lingers it is forgotten
  seat.left = true;
  let at = foes.nowMs + ROUND_MS;
  for (let k = 0; k < 400 && magic.seats.size; k++) magic.step((at += ROUND_MS));
  assert.equal(magic.seats.size, 0);
});

test('a party mate’s gift stands on the receiver’s target: its Cure Paralyzation ends a hold, its Free Action lets none stand, and it never merges with the seat’s own', { skip }, async () => {
  const { foes, f, book, seat, magic, last } = await served();
  const mate = caster([0, 0, 1], [], 'seat0002');
  foes.bodies = [{ seat, feet: seat.shadow.motor.pos }, { seat: mate, feet: mate.shadow.motor.pos }];
  foes.rolls = dice(0, 0.99);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  assert.equal(magic.paralysed(seat), true);
  foes.rolls = dice(0);
  assert.equal(foes.spells._ally(mate, { name: 'Cure', rangeType: 1, effects: [fx(3, 2)] }, 20, seat.rid, foes.nowMs), true);
  assert.deepEqual([magic.paralysed(seat), last()], [false, { t: 'fx', l: [] }], 'the mate’s cure ends the hold, and the page is told');
  assert.equal(magic.seats.size, 1, 'the gift is the receiver’s, not its caster’s');
  // the mate's Free Action: the next Paralysis holds nothing
  foes.spells._ally(mate, { ...book.get(FREE_ACTION), rangeType: 1 }, 20, seat.rid, foes.nowMs);
  foes.rolls = dice(0, 0.99);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  assert.equal(magic.paralysed(seat), false);
  // the seat's own Spell Shield and the mate's stand apart, as on the page
  magic.selfCast(seat, book.get(SPELL_SHIELD), 5, foes.nowMs);
  foes.spells._ally(mate, { ...book.get(SPELL_SHIELD), rangeType: 1 }, 20, seat.rid, foes.nowMs);
  const wards = magic.of(seat, foes.nowMs).target.activeEffects.filter((a) => a.kind === 'spellResistance');
  assert.deepEqual(wards.map((a) => !!a.bundleAlly), [false, true]);
  // nobody by that id in the room: nothing
  assert.equal(foes.spells._ally(mate, { name: 'Cure', rangeType: 1, effects: [fx(3, 2)] }, 20, 'seat0009', foes.nowMs), false);
});

test('a saved Spell Absorption reads the numbers of the one its record casts, whatever the save says', { skip }, async () => {
  const { book } = await room([[1.2, 0, 0]]);
  const sponge = { name: 'Sponge', rangeType: 0, custom: true, effects: [fx(20, -1, { chanceBase: 30, chancePerLevel: 2, chanceMod: 1, durationBase: 40 })] };
  const sheet = caster([0, 0, 0], [sponge]).sheet;
  sheet.activeEffects = [{ kind: 'spellAbsorption', chanceBase: 100, chancePerLevel: 100, chanceMod: 1, roundsRemaining: 9 }];
  const [ward, ...rest] = savedWards(sheet, 0, 0, book, ROUND_MS);
  assert.deepEqual([rest.length, ward], [0, { kind: 'spellAbsorption', roundsRemaining: 9, saved: true, chanceBase: 30, chanceMod: 1, chancePerLevel: 2 }]);
  sheet.spells = [];
  assert.deepEqual(savedWards(sheet, 0, 0, book, ROUND_MS), [], 'a record that casts none keeps none');
});

const recipeOf = (name) => potionRecipeKey(POTION_RECIPES.find((r) => r.name === name).ingredients);
/** `n` bottles of the potion `name`, as a pack carries them. */
const bottle = (name, n = 1) => ({ group: 'UselessItems1', templateIndex: TEMPLATES.Glass_Bottle, stackCount: n, potionRecipeKey: recipeOf(name) });
/** A sheet like the seat's, its pack holding `items`: a record read again. */
const sheetWith = (seat, items) => Object.assign(Object.create(Object.getPrototypeOf(seat.sheet)), seat.sheet, { items });
const FREE = recipeOf('freeAction');

test('a bottle the record held: its ward stands once the seat says it drank it, whichever comes first, the word or the newer sheet', { skip }, async () => {
  const { foes, f, book, seat, magic } = await served();
  const lines = [];
  magic.log = (line) => lines.push(line);
  const held = () => {
    foes.rolls = dice(0, 0.99);
    foes.spells._harm(seat, f, book.get(PARALYSIS));
    const is = magic.paralysed(seat);
    magic.died(seat, foes.nowMs);
    return is;
  };
  seat.sheet = sheetWith(seat, [bottle('freeAction', 2), bottle('healing', 5)]);
  assert.deepEqual([...bottlesOf(seat.sheet)], [[FREE, 2], [recipeOf('healing'), 5]]);
  magic.of(seat, foes.nowMs);
  assert.equal(held(), true, 'a bottle in the pack wards nothing');
  // the word first: taken on trust, and matched when the newer sheet shows the bottle gone
  assert.equal(magic.drank(seat, FREE, foes.nowMs), true);
  assert.equal(held(), false, 'a Free Action potion: no hold stands');
  seat.sheet = sheetWith(seat, [bottle('freeAction', 1), bottle('healing', 5)]);
  const M = magic.of(seat, foes.nowMs);
  assert.deepEqual([M.owed.get(FREE), M.gone.get(FREE)], [0, 0]);
  // the newer sheet first: the bottle that left is the one the word names
  seat.sheet = sheetWith(seat, [bottle('healing', 5)]);
  magic.of(seat, foes.nowMs);
  assert.equal(M.gone.get(FREE), 1);
  assert.equal(magic.drank(seat, FREE, foes.nowMs), true);
  // no bottle left, none gone unsaid: refused, and logged once
  assert.deepEqual([magic.drank(seat, FREE, foes.nowMs), magic.drank(seat, FREE, foes.nowMs)], [false, false]);
  assert.deepEqual(lines.length, 1);
  assert.match(lines[0], /drank a potion its record does not hold/);
  // one bottle never drunk is one ward, not a ward each time it is named
  seat.sheet = sheetWith(seat, [bottle('freeAction', 1)]);
  assert.deepEqual([magic.drank(seat, FREE, foes.nowMs), magic.drank(seat, FREE, foes.nowMs)], [true, false]);
  // a recipe no potion has is nothing
  assert.equal(magic.drank(seat, 12345, foes.nowMs), false);
});

test('a potion the room granted may be drunk before the record shows it, once; and a resistance potion keeps its element off', { skip }, async () => {
  const { foes, f, book, seat, L, magic, last } = await served();
  assert.equal(magic.drank(seat, recipeOf('resistShock'), foes.nowMs), false, 'none held, none granted');
  foes.vitals.granted(seat, 1);
  assert.equal(magic.of(seat, foes.nowMs).spare, 1);
  assert.deepEqual([magic.drank(seat, recipeOf('resistShock'), foes.nowMs), magic.drank(seat, recipeOf('resistShock'), foes.nowMs)], [true, false]);
  assert.ok(magic.of(seat, foes.nowMs).target.activeEffects.some((a) => a.kind === 'elementalResistance' && a.element === 3 && a.chance > 0));
  // a low roll is under its chance: the shock is kept off
  const hp = L.hp;
  foes.rolls = dice(0);
  foes.spells._harm(seat, f, book.get(SHOCK));
  assert.deepEqual([last().dmg, L.hp], [0, hp]);
  // a granted bottle the record now shows is no longer spare
  foes.vitals.granted(seat, 2);
  seat.sheet = sheetWith(seat, [bottle('freeAction', 1)]);
  assert.equal(magic.of(seat, foes.nowMs).spare, 1);
});

test('a report carries each bottle’s recipe, and the count hands it to the seat’s magic', { skip }, async () => {
  const report = (extra) => readGsVit({ t: 'vit', n: 1, w: 0, h: 40, hm: 100, ...extra });
  assert.deepEqual([report({}).p, report({ p: [FREE, -7] }).p], [[], [FREE, -7]]);
  for (const bad of [[0], [1.5], ['a'], Array(9).fill(FREE), [2 ** 31], 'x']) assert.equal(report({ p: bad }), null, JSON.stringify(bad));
  const { foes, f, book, seat, magic } = await served();
  seat.sheet = sheetWith(seat, [bottle('freeAction', 1)]);
  const L = foes.vitals.ledger(seat, 1000);
  assert.equal(foes.vitals.report(seat, readGsVit({ t: 'vit', n: L.n + 1, w: 0, h: L.hp, hm: L.max, p: [FREE] }), 1000).refused, undefined);
  foes.rolls = dice(0, 0.99);
  foes.spells._harm(seat, f, book.get(PARALYSIS));
  assert.equal(magic.paralysed(seat), false);
  // a report follows the sheet: one with no bottle in it still shows the magic the pack
  const other = caster([0, 0, 1], [], 'seat0002');
  other.sheet = sheetWith(other, [bottle('freeAction', 3)]);
  const O = foes.vitals.ledger(other, 1000);
  foes.vitals.report(other, readGsVit({ t: 'vit', n: O.n + 1, w: 0, h: O.hp, hm: O.max }), 1000);
  assert.equal([...magic.seats.values()].find((M) => M.seat === other)?.bottles.get(FREE), 3);
});

test('the Hierophant’s signature self cast lands its rider’s Spell Resistance on the server’s target too, and no other path’s or spell’s does', { skip }, async () => {
  const { foes, f, book, seat, L, magic, last } = await served();
  const sanctify = signatureSpell('hierophant');
  assert.equal(sanctify.rangeType, 0, 'a self cast');
  const [a, b] = PATH_BY_ID.hierophant.schools;
  const skills = new Array(35).fill(50);
  skills[a] = skills[b] = 100;
  Object.assign(seat.sheet, { servedPlayer: true, _online: true, arcanePath: 'hierophant', masteredSkills: [a, b], skills });
  const ward = signatureSelfWard(seat.sheet, sanctify);
  assert.deepEqual([ward.effects.length, ward.effects[0].type], [1, 22]);
  assert.equal(signatureSelfWard(seat.sheet, book.get(SPELL_SHIELD)), null, 'no rider on a spell that is not the signature');
  assert.equal(signatureSelfWard({ ...seat.sheet, arcanePath: 'battlemage' }, sanctify), null, 'nor for a path that is not its own');
  assert.equal(signatureSelfWard(seat.sheet, { ...sanctify, rangeType: 1 }), null, 'nor on a cast at another');
  magic.selfCast(seat, sanctify, 5, foes.nowMs);
  const mine = magic.of(seat, foes.nowMs).target.activeEffects.filter((x) => x.kind === 'spellResistance');
  assert.deepEqual(mine.map((x) => [x.chance, x.roundsRemaining > 0]), [[PATH_NUMBERS.sanctify.chance, true]]);
  const hp = L.hp;
  foes.rolls = dice(0);
  foes.spells._harm(seat, f, book.get(SHOCK));
  assert.deepEqual([last().dmg, last().sv.o, L.hp], [0, SPELL_WORD.resisted, hp]);
  // a mate's gift of the same spell, or a bottle, carries no rider
  const other = caster([0, 0, 1], [], 'seat0002');
  Object.assign(other.sheet, { servedPlayer: true, _online: true, arcanePath: 'hierophant', masteredSkills: [a, b], skills });
  magic.selfCast(other, sanctify, 5, foes.nowMs, true);
  assert.deepEqual(magic.of(other, foes.nowMs).target.activeEffects.filter((x) => x.kind === 'spellResistance'), []);
});

test('a bottle lands with no chance roll, as its page lands one: a recipe whose cure carries no chance still cures', { skip }, async () => {
  const { foes, f, book, seat, magic } = await served();
  overridePotionRecipes([{ name: 'loosening', displayName: 'Loosening', ingredients: [9001, 9002], effect: '3,2', settings: { chanceBase: 0, chancePerLevel: 0, chanceMod: 1 } }]);
  try {
    const key = potionRecipeKey([9001, 9002]);
    seat.sheet = sheetWith(seat, [{ ...bottle('healing'), potionRecipeKey: key }]);
    foes.rolls = dice(0, 0.99);
    foes.spells._harm(seat, f, book.get(PARALYSIS));
    assert.equal(magic.paralysed(seat), true);
    foes.rolls = dice();
    assert.equal(magic.drank(seat, key, foes.nowMs), true);
    assert.equal(magic.paralysed(seat), false);
  } finally {
    overridePotionRecipes([]);
  }
});
