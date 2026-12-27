// What a seat's enchanted gear and its Soul Trap do on the game server's foes: a weapon's Cast When Strikes spell when
// the server lands its blow or its shot, an item's Cast When Used spell from the `cast` that names the piece (the
// record's, or one the room granted since), and the Soul Trap a seat laid on a foe that dies, named on the foe's record
// for that seat's client alone.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readGsCast, readGsShot, usedPart, spellKey, GS_PACK_MAX, GS_SPELL_INDEX_MAX } from '../../src/net/gsWire.js';
import { ENCHANTMENT_TYPES, PAYLOAD, DURABILITY_LOSS_ON_STRIKE, doItemEnchantmentPayloads } from '../../src/systems/enchantments.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { createEnchantCtx } from '../../src/scenes/hostEnchant.js';
import { stockSheet } from '../../game-server/src/character.js';
import { KILLED_BY_MS } from '../../game-server/src/foes.js';
import { CAST_FLOOR_S } from '../../game-server/src/spells.js';
import { liveTrap, usedItem } from '../../game-server/src/itemSpells.js';
import { BALANCE_LINE, noteVisitEnded } from '../../game-server/src/balanceLog.js';
import * as RL from '../../src/systems/roomLoot.js';
import { skip, room, caster, castOf, clientRig, unit, fx, EYE } from './spellRoom.mjs';
import { seatAt, kill, claimOf, REALM } from './gsLootSeats.mjs';

const LONG_BOW = 130;
const ARROWS = 131;
const DAGGER = 113;
const SHOCK = 8;
const PARALYSIS = 50;
const SOUL_TRAP = 62;
const HEAL = 64;
const VAMPIRIC_TOUCH = 52;
const UID = '0123456789abcdef';

/** A seat on its record whose pack holds `items`, its body at `pos`, its eye 1.6 m up, every frame it is sent kept. */
function recordSeat(pos, items, rid = 'seat0001') {
  const motor = { pos: [...pos], height: 1.8, crouching: false, get eye() { return [this.pos[0], this.pos[1] + 1.6, this.pos[2]]; } };
  const sheet = Object.assign(stockSheet(), { level: 5, magicka: 0, servedPlayer: true, _online: true, items, spells: [] });
  const sent = [];
  return { rid, name: rid, sheet, sheetFrom: 'record', sent, send: (f) => sent.push(f), shadow: { anchored: true, motor } };
}
/** A piece that casts spell `param` on `type`, at `condition`. */
const enchanted = (piece, type, param, condition = 100) => Object.assign(piece, { enchantments: [{ type, param }], currentCondition: condition, maxCondition: 100 });
const ring = (param, uid = UID) => enchanted(Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), uid ? { uid } : {}), ENCHANTMENT_TYPES.CastWhenUsed, param, 25);
const strikesWith = (piece, param) => enchanted(piece, ENCHANTMENT_TYPES.CastWhenStrikes, param);
/** Every blow and shaft rolls `damage`, whatever its dice: the formula's tail, the Strikes payload with it, still runs. */
function rollsAs(t, damage) {
  registerFormulaOverride('calculateAttackDamage', () => damage);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
}
/** A cast frame for an item's spell from the seat's eye at the middle of foe `f`, as readGsCast hands it on. */
function itemCastOf(seat, spell, f, it, n = 1) {
  const p = seat.shadow.motor.pos;
  const eye = [p[0], p[1] + EYE, p[2]];
  const d = [f.ai.feet[0] - eye[0], f.ai.feet[1] + f.ai.height / 2 - eye[1], f.ai.feet[2] - eye[2]];
  return readGsCast({ t: 'cast', n, h: spellKey(spell), e: eye, d: unit(d), it });
}
/** A health report, as readGsVit hands it on. */
const report = (n, h, hm) => ({ n, w: 0, h, hm, m: null, mm: null, f: null, fm: null, u: [], g: [] });
/** The seat's count, enforced: joined at its record's maximum, reported down to `h`, its credit spent. */
function counted(foes, seat, h) {
  foes.vitals.enforce = true;
  foes.vitals.join(seat, { vt: true, signed: 5 }, 0);
  foes.vitals.report(seat, report(1, h, seat.vitals.max), 0);
  seat.vitals.credit = 0;
  return seat.vitals;
}
const cutsOf = (seat) => seat.sent.filter((f) => f.t === 'vit');
/** Health taken to the hundredth, as a verdict tells it. */
const toHundredths = (value) => Math.round(value * 100) / 100;
/** Each landing on the room's foes, in order, as [the blow's kind, whether its foe already lay dead, its damage]. */
function landingsOf(foes) {
  const landings = [];
  const land = foes._land.bind(foes);
  foes._land = (foe, seat, damage, nowMs, how, source) => {
    landings.push([how?.kind ?? null, foe.dead === true, damage]);
    return land(foe, seat, damage, nowMs, how, source);
  };
  return landings;
}
/** Each run of a seat's on-hit powers on the room's count, as [the seat, the foe, the damage, the blow's kind]. */
function onHitPowersOf(foes) {
  const runs = [];
  const weaponLanded = foes.vitals.weaponLanded.bind(foes.vitals);
  foes.vitals.weaponLanded = (seat, nowMs, foe, damage, how) => {
    runs.push([seat, foe, damage, how?.kind ?? null]);
    return weaponLanded(seat, nowMs, foe, damage, how);
  };
  return runs;
}
const logsOf = (foes) => {
  const logs = [];
  foes.log = (line) => logs.push(line);
  return logs;
};
/** The tally of blows of kind `how` in the visit the balance log writes as `seat` leaves, from the lines `logs` kept. */
function dealtOnLeaving(foes, seat, logs, how) {
  noteVisitEnded(foes, seat, 2000);
  const lines = logs.filter((line) => line.startsWith(BALANCE_LINE)).map((line) => JSON.parse(line.slice(BALANCE_LINE.length)));
  return lines.find((line) => line.kind === 'visit')?.dealt.find((tally) => tally.how === how);
}

test('gs wire: an item\'s cast names its piece by id or by place, with its spell, in place of a book place', () => {
  const base = { t: 'cast', n: 2, h: 7, d: [0, 0, 1] };
  assert.deepEqual(readGsCast({ ...base, it: { u: UID, s: SHOCK } }), { n: 2, it: { u: UID, s: SHOCK }, h: 7, e: null, d: [0, 0, 1] });
  assert.deepEqual(readGsCast({ ...base, it: { p: 3, s: SHOCK } }).it, { p: 3, s: SHOCK });
  assert.equal(readGsCast(base), null, 'a cast with no piece names a book place');
  for (const it of [{ u: UID, p: 1, s: 8 }, { s: 8 }, { u: 'ABCDEF0123456789', s: 8 }, { u: UID.slice(1), s: 8 }, { p: -1, s: 8 }, { p: GS_PACK_MAX, s: 8 }, { p: 1.5, s: 8 }, { u: UID }, { u: UID, s: GS_SPELL_INDEX_MAX }, 'x']) {
    assert.equal(readGsCast({ ...base, it }), null, JSON.stringify(it));
  }
  for (const extra of [{ k: 0 }, { s: 8 }, { m: { r: 1, e: 0, f: [[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]] } }]) {
    assert.equal(readGsCast({ ...base, it: { u: UID, s: SHOCK }, ...extra }), null, `an item's cast carries no ${Object.keys(extra)[0]}`);
  }
  const piece = { uid: UID };
  const plain = {};
  assert.deepEqual(usedPart([plain, piece], piece, { index: SHOCK }), { u: UID, s: SHOCK }, 'its id first');
  assert.deepEqual(usedPart([piece, plain], plain, { index: SHOCK }), { p: 1, s: SHOCK }, 'else its place');
  assert.equal(usedPart([piece], plain, { index: SHOCK }), null, 'a piece not in the pack');
  assert.equal(usedPart([plain], plain, { index: -1 }), null, 'a made spell is no item\'s');
  assert.equal(usedPart([plain], null, { index: SHOCK }), null);
});

test('strikes: a melee hit casts the record\'s weapon\'s Cast When Strikes spell on the foe once, and wears the weapon as DFU does', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  foes.rolls = () => 0.99;
  const blade = strikesWith(createWeapon(DAGGER, 0, () => 0.5), SHOCK);
  const seat = recordSeat([0, 0, 0], [blade]);
  equipItem(seat.sheet, blade);
  rollsAs(t, 0);
  assert.equal(foes.hit(seat, { i: f.i, kind: 'melee' }, 1000), 0);
  assert.equal(f.entity.health, 500, 'a miss casts nothing');
  assert.equal(blade.currentCondition, 100, 'and wears nothing');
  rollsAs(t, 4);
  assert.equal(foes.hit(seat, { i: f.i, kind: 'melee' }, 1000), 4);
  assert.ok(f.entity.health < 500 - 4, 'a hit casts the shock on top of the blow');
  assert.equal(blade.currentCondition, 100 - DURABILITY_LOSS_ON_STRIKE, 'and the weapon pays its strike');
  assert.equal(f.by, seat, 'the foe turns on the striker');
  assert.match(foes.spells.summary(seat), /, 1 strike spells$/, 'once, from the server: no cast frame lands it again');
  const [missed, struck] = seat.sent.filter((frame) => frame.t === 'blow');
  assert.equal(missed.ss, undefined, 'a miss\'s verdict tells no strike spell');
  assert.deepEqual(struck.ss, [toHundredths(500 - 4 - f.entity.health)], 'the hit\'s verdict tells what the shock took, for its page\'s number');
});

test('strikes: a hit with no enchanted weapon, or from a seat with no record, casts nothing', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  foes.rolls = () => 0.99;
  rollsAs(t, 4);
  const plain = createWeapon(DAGGER, 0, () => 0.5);
  const seat = recordSeat([0, 0, 0], [plain]);
  equipItem(seat.sheet, plain);
  assert.equal(foes.hit(seat, { i: f.i, kind: 'melee' }, 1000), 4);
  const bare = { rid: 'seat0002', name: 'seat0002', sheet: null, shadow: { anchored: true, motor: { pos: [0, 0, 0.5] } } };
  assert.equal(foes.hit(bare, { i: f.i, kind: 'melee' }, 1000), 4);
  assert.equal(f.entity.health, 500 - 8, 'the two blows and nothing more');
  assert.equal(foes.spells.seats.size, 0, 'no strike spell, so no spell state');
  assert.ok(seat.sent.filter((frame) => frame.t === 'blow').every((frame) => frame.ss === undefined), 'and no verdict tells one');
});

test('strikes: a shaft from the record\'s own bow casts its spell; a bow the record does not hold casts none, logged once', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[0, 0, -6]]);
  const logs = logsOf(foes);
  foes.rolls = () => 0.99;
  rollsAs(t, 4);
  const bow = strikesWith(createWeapon(LONG_BOW, 0, () => 0.5), SHOCK);
  const quiver = Object.assign(createWeapon(ARROWS, 0, () => 0.5), { stackCount: 20 });
  const seat = recordSeat([0, 0, 0], [bow, quiver]);
  const shotAt = (n, w) => {
    const o = seat.shadow.motor.eye;
    const d = [-o[0], 0.9 - o[1], -6 - o[2]];
    const l = Math.hypot(d[0], d[1], d[2]);
    return readGsShot({ t: 'shot', n, o, d: d.map((v) => v / l), dr: 1000, w });
  };
  const fly = () => {
    for (let k = 0; k < 60 && foes.shots.flights.size; k++) foes.shots.step(0.05, [{ seat, feet: seat.shadow.motor.pos, height: 1.8 }]);
  };
  assert.ok(foes.shots.loose(seat, shotAt(1, [LONG_BOW, 2]), 1000), 'a bow of another material is flown at the record\'s');
  fly();
  const shaft = 500 - f.entity.health;
  assert.ok(shaft > 0, 'it landed');
  assert.ok(foes.shots.loose(seat, shotAt(2, [LONG_BOW, 3]), 5000));
  fly();
  assert.equal(f.entity.health, 500 - 2 * shaft, 'each with no strike spell');
  assert.equal(logs.filter((l) => /a bow its record does not hold/.test(l)).length, 1, 'told once');
  assert.equal(foes.spells.seats.size, 0, 'no strike spell, so no spell state');
  const worn = bow.currentCondition;
  assert.ok(foes.shots.loose(seat, shotAt(3, [LONG_BOW, 0]), 9000));
  const healthBeforeShock = f.entity.health;
  fly();
  assert.ok(f.entity.health < 500 - 3 * shaft, 'the record\'s own bow casts its shock');
  const shaftVerdicts = seat.sent.filter((frame) => frame.t === 'blow');
  assert.deepEqual(shaftVerdicts.map((frame) => frame.ss), [undefined, undefined, [toHundredths(healthBeforeShock - shaft - f.entity.health)]], 'only the shaft whose bow cast tells what its shock took');
  assert.equal(bow.currentCondition, worn - DURABILITY_LOSS_ON_STRIKE, 'and pays its strike');
  assert.match(foes.spells.summary(seat), /1 strike spells$/);
});

test('strikes: a hit whose own strike spell fells the foe is told as the hit it rolled, its on-hit powers run, and the balance log counts it', { skip }, async (t) => {
  const { foes, used: [foe] } = await room([[1.5, 0, 0]]);
  foes.rolls = () => 0.99;
  const blade = strikesWith(createWeapon(DAGGER, 0, () => 0.5), SHOCK);
  const seat = recordSeat([0, 0, 0], [blade]);
  equipItem(seat.sheet, blade);
  foe.entity.health = 1;
  const landings = landingsOf(foes);
  const onHitPowers = onHitPowersOf(foes);
  const logs = logsOf(foes);
  rollsAs(t, 4);
  assert.equal(foes.hit(seat, { i: foe.i, kind: 'melee', q: 7 }, 1000), 4, 'the damage the blow rolled');
  assert.deepEqual(landings.map(([kind, wasDead]) => [kind, wasDead]), [['spell', false], ['melee', true]], 'the shock took the last health, and the blow met the body');
  assert.equal(foe.killedBy, seat, 'the kill is the seat\'s');
  const verdict = seat.sent.find((frame) => frame.t === 'blow');
  assert.equal(verdict.d, 4, 'its page plays the hit, never a miss');
  assert.equal(verdict.q, 7, 'for the swing that made it');
  assert.equal(verdict.no, undefined, 'and no refusal');
  assert.deepEqual(verdict.ss, [toHundredths(1 - foe.entity.health)], 'with what the shock took');
  assert.deepEqual(onHitPowers, [[seat, foe, 4, 'melee']], 'the weapon\'s on-hit powers ran once, for the blow it rolled');
  const melee = dealtOnLeaving(foes, seat, logs, 'melee');
  assert.deepEqual([melee?.with, melee?.blows, melee?.hits, melee?.rolled, melee?.steps.felledFirst, melee?.landed, melee?.outcomes], ['Dagger', 1, 1, 4, -4, 0, { felledFirst: 1 }], 'the seat\'s visit counts the blow the shock forestalled');
});

test('strikes: a shaft whose bow\'s strike spell fells the foe is told as the hit it rolled, its on-hit powers run, and the balance log counts it', { skip }, async (t) => {
  const { foes, used: [foe] } = await room([[0, 0, -6]]);
  foes.rolls = () => 0.99;
  const bow = strikesWith(createWeapon(LONG_BOW, 0, () => 0.5), SHOCK);
  const quiver = Object.assign(createWeapon(ARROWS, 0, () => 0.5), { stackCount: 20 });
  const seat = recordSeat([0, 0, 0], [bow, quiver]);
  const eye = seat.shadow.motor.eye;
  const toFoe = [-eye[0], 0.9 - eye[1], -6 - eye[2]];
  const length = Math.hypot(toFoe[0], toFoe[1], toFoe[2]);
  foe.entity.health = 1;
  const landings = landingsOf(foes);
  const onHitPowers = onHitPowersOf(foes);
  const logs = logsOf(foes);
  rollsAs(t, 4);
  assert.ok(foes.shots.loose(seat, readGsShot({ t: 'shot', n: 5, o: eye, d: toFoe.map((v) => v / length), dr: 1000, w: [LONG_BOW, 0] }), 1000));
  for (let step = 0; step < 60 && foes.shots.flights.size; step++) foes.shots.step(0.05, [{ seat, feet: seat.shadow.motor.pos, height: 1.8 }]);
  assert.deepEqual(landings.map(([kind, wasDead]) => [kind, wasDead]), [['spell', false], ['arrow', true]], 'the shock took the last health, and the shaft met the body');
  const [, , shaftDamage] = landings[1];
  assert.ok(shaftDamage > 0, 'the shaft rolled a hit');
  const verdict = seat.sent.find((frame) => frame.t === 'blow' && frame.sh === 5);
  assert.equal(verdict.d, shaftDamage, 'its page plays the hit, never a miss');
  assert.deepEqual(verdict.ss, [toHundredths(1 - foe.entity.health)], 'with what the shock took');
  assert.deepEqual(onHitPowers, [[seat, foe, shaftDamage, 'arrow']], 'the bow\'s on-hit powers ran once, for the shaft it rolled');
  const arrow = dealtOnLeaving(foes, seat, logs, 'arrow');
  assert.deepEqual([arrow?.with, arrow?.blows, arrow?.steps.felledFirst, arrow?.landed, arrow?.outcomes], ['Long Bow', 1, -shaftDamage, 0, { felledFirst: 1 }], 'the seat\'s visit counts the shaft by its bow');
});

test('item casts: the record\'s piece casts its Cast When Used spell free, its uses metered and logged, never refused', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  const logs = logsOf(foes);
  foes.rolls = () => 0.99;
  const shock = book.get(SHOCK);
  const wand = ring(SHOCK);
  const seat = recordSeat([0, 0, 0], [wand]);
  const before = f.entity.health;
  const gap = CAST_FLOOR_S * 1000 + 1;
  for (let k = 0; k < 5; k++) assert.deepEqual(foes.spells.cast(seat, itemCastOf(seat, shock, f, { u: UID, s: SHOCK }, k + 1), 1000 + k * gap), { landed: 1 }, `use ${k + 1}`);
  assert.ok(f.entity.health < before, 'the shock landed');
  assert.equal(wand.currentCondition, 25, 'the record\'s piece is not worn: the meter is apart from it');
  assert.equal(logs.filter((l) => /past its record's condition/.test(l)).length, 1, 'the uses past 25 at 10 a use are told once');
  assert.match(foes.spells.summary(seat), /^5 casts, 5 landed, 0 refused, 2 past an item's condition$/, 'free: none past the record\'s magicka');
  const byPlace = recordSeat([0, 0, 0], [{}, ring(SHOCK, null)], 'seat0002');
  assert.deepEqual(foes.spells.cast(byPlace, itemCastOf(byPlace, shock, f, { p: 1, s: SHOCK }), 1000), { landed: 1 }, 'a piece with no id, by its place');
});

test('item casts: a piece the record does not hold, or one that casts no such spell, casts nothing, logged once', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.5, 0, 0]]);
  const logs = logsOf(foes);
  foes.rolls = () => 0.99;
  const shock = book.get(SHOCK);
  const seat = recordSeat([0, 0, 0], [ring(SHOCK), createWeapon(DAGGER, 0, () => 0.5)]);
  const health = f.entity.health;
  const forged = [{ u: 'ffffffffffffffff', s: SHOCK }, { u: UID, s: PARALYSIS }, { p: 1, s: SHOCK }, { p: 9, s: SHOCK }];
  for (const it of forged) assert.deepEqual(foes.spells.cast(seat, itemCastOf(seat, shock, f, it), 1000), { refused: 'an item its record does not hold' }, JSON.stringify(it));
  const stock = { ...recordSeat([0, 0, 0], []), sheet: stockSheet(), sheetFrom: undefined, rid: 'seat0003', name: 'seat0003' };
  assert.deepEqual(foes.spells.cast(stock, itemCastOf(stock, shock, f, { u: UID, s: SHOCK }), 1000), { refused: 'an item its record does not hold' }, 'a seat with no record');
  assert.equal(f.entity.health, health, 'nothing landed');
  assert.equal(logs.filter((l) => /an item its record does not hold/.test(l)).length, 2, 'once a seat');
  assert.match(foes.spells.summary(seat), /^0 casts, 0 landed, 4 refused, 4 from an item its record does not hold$/, 'nothing spent: no bank, no meter');
  assert.equal(usedItem(seat.sheet, { u: UID, s: SHOCK }), seat.sheet.items[0]);
});

test('item casts: a piece the room granted the character since its record casts its spell, metered from the condition it was granted at', { skip }, async () => {
  const { foes, used: [f, body], book } = await room([[1.5, 0, 0], [0, 0, -1.5]]);
  foes.rolls = () => 0.99;
  foes.loot._admit = () => true;
  const grants = [];
  foes.loot.onGrant = (g) => grants.push(g);
  const shock = book.get(SHOCK);
  const wand = ring(SHOCK, null);
  wand.currentCondition = 15;
  body.entity.items.push(wand);
  /** A seat on its record, with no wand in it, for the realm character `ci`. */
  const seatOf = (ci, rid) => ({ ...seatAt([0, 0, 0], { ci, rid }), ...recordSeat([0, 0, 0], [], rid) });
  const seat = seatOf(REALM.ci, 'seat0001');
  const canon = `corpse:${kill(foes, foes.foes.indexOf(body), seat).i}`;
  const claim = { id: RL.roomClaimId(seat.rid, 'st', 1), sp: 's:0', n: 1, tm: 0 };
  assert.deepEqual(foes.loot.claim(seat, claimOf(foes, canon, { q: [claim] })), [[claim.id, 1]], 'the wand off the body is granted');
  const [{ uid }] = grants;
  seat.shadow.motor.pos = [0, 0, 0];
  const before = f.entity.health;
  const gap = CAST_FLOOR_S * 1000 + 1;
  for (let k = 0; k < 3; k++) assert.deepEqual(foes.spells.cast(seat, itemCastOf(seat, shock, f, { u: uid, s: SHOCK }, k + 1), 2000 + k * gap), { landed: 1 }, `use ${k + 1}`);
  assert.ok(f.entity.health < before, 'the shock landed');
  assert.match(foes.spells.summary(seat), /^3 casts, 3 landed, 0 refused, 1 past an item's condition$/, 'its meter starts at the 15 it was granted at');
  const other = seatOf('r0123456789abcdef0124', 'seat0002');
  assert.deepEqual(foes.spells.cast(other, itemCastOf(other, shock, f, { u: uid, s: SHOCK }), 2000), { refused: 'an item its record does not hold' }, 'another character');
  seat.sheet = { ...seat.sheet, items: [] };
  assert.deepEqual(foes.spells.cast(seat, itemCastOf(seat, shock, f, { u: uid, s: SHOCK }, 4), 2000 + 3 * gap), { refused: 'an item its record does not hold' }, 'a sheet joined again holds what its record saved');
});

test('item casts and the count: a heal wand used on its user is credited as a cast heal is - the count rises with its client, and nothing is cut', { skip }, async () => {
  const { foes, book } = await room([[1.5, 0, 0]]);
  const heal = book.get(HEAL);
  const seat = recordSeat([0, 0, 0], [ring(HEAL)]);
  const bare = recordSeat([0, 0, 0], [], 'seat0002');
  const L = counted(foes, seat, 10);
  counted(foes, bare, 10);
  assert.ok(L.max >= 35, `room for the heal (${L.max})`);
  const p = seat.shadow.motor.pos;
  const cast = readGsCast({ t: 'cast', n: 1, h: spellKey(heal), e: [p[0], p[1] + EYE, p[2]], d: [0, 0, 1], it: { u: UID, s: HEAL } });
  assert.deepEqual(foes.spells.cast(seat, cast, 1000), { landed: 0 }, 'a self spell, which its client lands');
  assert.deepEqual(foes.vitals.report(seat, report(2, 35, L.max), 1100), { hp: 35 }, 'the stock Heal gives 26 at the least at level 5');
  assert.deepEqual(cutsOf(seat), [], 'nothing cut');
  foes.vitals.report(bare, report(2, 35, L.max), 1100);
  assert.equal(cutsOf(bare).length, 1, 'the same rise with no wand is cut');
  assert.match(foes.spells.summary(seat), /^1 casts, 0 landed, 0 refused/, 'free: the wand\'s meter, not the bank\'s magicka');
});

test('strikes and the count: what a weapon\'s strike spell gives its striker rides a gain frame and is credited to the count', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  foes.rolls = () => 0.99;
  const blade = strikesWith(createWeapon(DAGGER, 0, () => 0.5), VAMPIRIC_TOUCH);
  const seat = recordSeat([0, 0, 0], [blade]);
  equipItem(seat.sheet, blade);
  const L = counted(foes, seat, 10);
  rollsAs(t, 4);
  assert.equal(foes.hit(seat, { i: f.i, kind: 'melee' }, 1000), 4);
  const gain = seat.sent.find((frame) => frame.t === 'gain');
  assert.ok(gain?.h > 0, 'the Vampiric Touch gave the striker health');
  assert.deepEqual(foes.vitals.report(seat, report(2, 10 + gain.h, L.max), 1100), { hp: 10 + gain.h });
  assert.deepEqual(cutsOf(seat), [], 'nothing cut');
});

test('soul trap: the seat whose spell laid the trap is named on the dead foe\'s record with its chance, whoever struck, for KILLED_BY_MS', { skip }, async () => {
  const { foes, used: [f, g], book } = await room([[1.5, 0, 0], [0, 0, 1.5]]);
  foes.rolls = () => 0.99;
  const trap = book.get(SOUL_TRAP);
  const trapper = caster([0, 0, 0], [trap], 'trapper1');
  const other = caster([0, 0, 0], [trap], 'striker1');
  assert.deepEqual(foes.spells.cast(trapper, castOf(trapper, trap, f), 1000), { landed: 1 });
  const laid = liveTrap(f.entity);
  assert.ok(laid, 'the trap runs on the server\'s foe');
  assert.deepEqual(foes.spells.cast(other, castOf(other, trap, f), 1000), { landed: 1 });
  assert.equal(liveTrap(f.entity), laid, 'a second trap renews the first');
  foes._land(f, other, 1e9, 2000);
  const r = foes._record(f, 2000, true);
  assert.equal(r.d, 1);
  assert.equal(r.v, 'striker1', 'the striker killed it');
  assert.equal(r.j, 'trapper1', 'the renewal kept its caster: the soul is the trapper\'s');
  assert.equal(r.q, laid.chance > 99 ? 100 : 0, 'the roll settled at the kill: 0.99 takes only a sure trap');
  assert.equal(foes._record(f, 2000 + KILLED_BY_MS + 1, true).j, undefined, 'named as long as the killer is');
  foes._land(g, other, 1e9, 2000);
  assert.equal(foes._record(g, 2000, true).j, undefined, 'a foe with no trap names no one');
});

test('soul trap: a weapon\'s Cast When Strikes trap is its striker\'s, and a trap that ran out names no one', { skip }, async (t) => {
  const { foes, used: [f, g], book } = await room([[1.5, 0, 0], [0, 0, 1.5]]);
  foes.rolls = () => 0.99;
  rollsAs(t, 4);
  const blade = strikesWith(createWeapon(DAGGER, 0, () => 0.5), SOUL_TRAP);
  const seat = recordSeat([0, 0, 0], [blade], 'striker2');
  equipItem(seat.sheet, blade);
  foes.hit(seat, { i: f.i, kind: 'melee' }, 1000);
  foes._land(f, null, 1e9, 1500);
  assert.equal(foes._record(f, 1500, true).j, 'striker2');
  const trapper = caster([0, 0, 0], [book.get(SOUL_TRAP)], 'trapper2');
  foes.spells.cast(trapper, castOf(trapper, book.get(SOUL_TRAP), g), 1000);
  liveTrap(g.entity).ended = true;
  foes._land(g, seat, 1e9, 1500);
  assert.equal(foes._record(g, 1500, true).j, undefined);
});

test('client: an item\'s cast-when-used sends a cast naming its piece; any other free cast sends none, and with no server it lands here', () => {
  const rig = clientRig({ live: () => true });
  try {
    const wand = enchanted({ group: 'Jewellery', name: 'Wand', uid: UID }, ENCHANTMENT_TYPES.CastWhenUsed, SHOCK, 100);
    rig.player.items.push(wand);
    const ctx = createEnchantCtx({ playerEntity: rig.player, spellsByIndex: () => new Map([[SHOCK, rig.touch]]), now: () => 0, sinks: {}, magic: rig.magic });
    doItemEnchantmentPayloads(PAYLOAD.Used, wand, { entity: rig.player, ctx });
    assert.equal(rig.magic.castInput([0, 1.7, 0], unit([0, -0.8, 1.5])), true, 'released');
    assert.equal(rig.sent.length, 1);
    const cast = readGsCast(rig.sent[0]);
    assert.deepEqual(cast.it, { u: UID, s: SHOCK }, 'the piece and its spell');
    assert.equal(rig.sent[0].k, undefined, 'no book place');
    assert.deepEqual(rig.hurt, [], 'nothing lands on the puppet here');
    rig.magic.readySpell(rig.touch, { free: true });
    rig.magic.castInput([0, 1.7, 0], unit([0, -0.8, 1.5]));
    assert.equal(rig.sent.length, 1, 'a free cast with no piece sends nothing');
    rig.magic.readySpell(rig.touch, { free: true, item: wand });
    const taken = [];
    rig.magic.handReadyTo({ takeReady() {}, takeItem: (ready) => taken.push(ready) });
    assert.deepEqual(taken, [{ sp: rig.touch, item: wand }], 'a ready handed to another engine takes its piece along');
  } finally {
    rig.host.stop();
  }
  const local = clientRig({ live: () => false });
  try {
    const wand = enchanted({ group: 'Jewellery', name: 'Wand', uid: UID }, ENCHANTMENT_TYPES.CastWhenUsed, SHOCK, 100);
    local.player.items.push(wand);
    local.magic.readySpell(local.touch, { free: true, item: wand });
    local.magic.castInput([0, 1.7, 0], unit([0, -0.8, 1.5]));
    assert.equal(local.sent.length, 0, 'a room the server does not run hears nothing');
    assert.ok(local.hurt.length > 0, 'the item\'s spell lands here, as it always has');
  } finally {
    local.host.stop();
  }
});

test('client: an item\'s spell on its user sends a cast naming its piece at once, and still lands here; with no server it sends nothing', () => {
  const heal = { name: 'Heal', index: HEAL, element: 4, rangeType: 0, effects: [fx(10, 8)] };
  const use = (rig) => {
    const wand = enchanted({ group: 'Jewellery', name: 'Wand', uid: UID }, ENCHANTMENT_TYPES.CastWhenUsed, HEAL, 100);
    rig.player.items.push(wand);
    rig.player.health = 20;
    const ctx = createEnchantCtx({ playerEntity: rig.player, spellsByIndex: () => new Map([[HEAL, heal]]), now: () => 0, sinks: {}, magic: rig.magic });
    rig.magic.firePending([0, 1.7, 0], [0, 0, 1]);
    doItemEnchantmentPayloads(PAYLOAD.Used, wand, { entity: rig.player, ctx });
  };
  const rig = clientRig({ live: () => true });
  try {
    use(rig);
    assert.equal(rig.sent.length, 1, 'told: nothing is readied for it');
    assert.deepEqual(readGsCast(rig.sent[0]).it, { u: UID, s: HEAL }, 'the piece and its spell');
    assert.deepEqual(rig.given, [['health', 4]], 'the heal lands here, as it always has');
  } finally {
    rig.host.stop();
  }
  const local = clientRig({ live: () => false });
  try {
    use(local);
    assert.equal(local.sent.length, 0, 'a room the server does not run hears nothing');
    assert.deepEqual(local.given, [['health', 4]]);
  } finally {
    local.host.stop();
  }
});

test('client: the dungeon fills a gem for a server foe\'s record that names this player as its trapper, with no trap sent, unless its home fills it', () => {
  const d = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
  assert.match(d, /if \(r\.d === 1 && !f\.dead && r\.j !== undefined && \(f\._trapSent \|\| \(f\._ownFrom \?\? _foesFrom\) === GS_FOE_OWNER\) && r\.j === \(opts\.selfId\?\.\(\) \?\? null\) && !soulLeftToHome\(\(f\._ownFrom \?\? _foesFrom\) === GS_FOE_OWNER\)\) \{\n\s*f\._trapSent = false;\n\s*const res = attemptSoulTrap\(\{ activeEffects: \[\{ kind: 'soulTrap', chance: r\.q \}\] \}/);
});
