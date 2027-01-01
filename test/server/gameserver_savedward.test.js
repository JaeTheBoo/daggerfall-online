// The Spell Reflection and Comprehend Languages a seat's record saved (game-server/src/spells.js savedEntry), held to
// what the record casts on itself: its own book, and the pieces it holds that cast when used, as the page lands
// either. And a mate's gift of either the server judged, at the caster's level, as the gift lands on the mate's page.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { RoomSpells, ROUND_MS, SPELL_MEMORY_MS } from '../../game-server/src/spells.js';
import { stockSheet } from '../../game-server/src/character.js';
import { applySpell, spellReflectionChance } from '../../src/systems/effects.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { castingLevel } from '../../src/systems/mentorMode.js';
import { readGsCast, spellKey } from '../../src/net/gsWire.js';
import { allyCastSpell } from '../../src/systems/allyCast.js';

/** The stock spells the pieces cast: a Spell Reflection and a Comprehend Languages. */
const MIRROR = 46;
const TONGUES = 49;
/** An effect of type `type` of `chance` for `rounds`, the same at every level. */
const fxOf = (type, chance, rounds) => ({ type, subType: 255, durationBase: rounds, durationMod: 0, durationPerLevel: 1, chanceBase: chance, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 0, magnitudeBaseHigh: 0, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 });
const self = (name, type, chance, rounds = 10) => ({ name, element: 4, rangeType: 0, custom: true, effects: [fxOf(type, chance, rounds)] });
const sinks = { hurt() {}, heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} };

/** A seat on its record, with a book of `spells`, its relay id `rid`, standing at `pos`. */
function seatOf(spells = [], { rid = 'relay000a', ci = `r${'d'.repeat(20)}`, account = 'acct-ann', pos = [0, 0, 0] } = {}) {
  const sheet = Object.assign(stockSheet(), { level: 5, magicka: 300, maxMagicka: 300, spells: [...spells] });
  return { rid, ci, account, name: rid, sheet, sheetFrom: 'record', send() {}, shadow: { anchored: true, motor: { pos: [...pos] } } };
}
/** A room's spells over `bodies`, whose ally heal finds a body by its relay id, and SPELLS.STD holding the two pieces' spells. */
function spellsOver(bodies = []) {
  const room = {
    key: 'dungeon:4242',
    nowMs: 0,
    log() {},
    foes: [],
    rest: new Map(),
    bodies,
    vitals: { allyCast: (seat, _spell, _level, rid) => bodies.some((b) => b.seat !== seat && b.seat.rid === rid), spent() {}, ledger: () => ({ m: {} }), healCast() {}, affords: () => true, castRead: () => null },
  };
  const spells = new RoomSpells(room);
  spells.book = new Map([
    [MIRROR, { ...self('Spell Reflection', 21, 35, 6), index: MIRROR }],
    [TONGUES, { ...self('Tongues', 44, 45, 6), index: TONGUES }],
  ]);
  return spells;
}
/** A ring the seat carries, that casts the stock spell `param` when used. */
const ringOf = (param) =>
  Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), { enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenUsed, param }] });
const ward = (spells, seat, nowMs) => spells._wardChance(seat, spells._seat(seat, nowMs), nowMs);

test("saved ward: one the record's own book casts stands, and one past it is held to the book's chance and rounds", () => {
  const spells = spellsOver();
  const honest = seatOf([self('Mirror', 21, 50, 10)]);
  honest.sheet.activeEffects = [{ kind: 'spellReflection', chance: 50, roundsRemaining: 4 }];
  assert.equal(ward(spells, honest, 1000), 50, 'a ward cast before the door reflects in the room');
  assert.equal(ward(spells, honest, 1000 + 4 * ROUND_MS), 0, 'for the rounds it had left');
  const forged = seatOf([self('Mirror', 21, 50, 10)], { account: 'acct-ben' });
  forged.sheet.activeEffects = [{ kind: 'spellReflection', chance: 100, roundsRemaining: 1e9 }];
  assert.equal(ward(spells, forged, 1000), 50, "held to the book's chance");
  assert.equal(ward(spells, forged, 1000 + 10 * ROUND_MS), 0, "and to the book's rounds");
  forged.sheet.spells = [];
  assert.equal(ward(spells, forged, 1000), 0, 'a record that casts none holds none');
});

test('saved ward: a piece the record holds that casts one when used holds a saved one, at the record\'s level, as the page lands the piece\'s cast on its user', () => {
  const spells = spellsOver();
  const seat = seatOf();
  seat.sheet.activeEffects = [{ kind: 'spellReflection', chance: 35, roundsRemaining: 5 }, { kind: 'comprehendLanguages', chance: 45, roundsRemaining: 5 }];
  assert.equal(ward(spells, seat, 1000), 0, 'no piece, no book: none');
  assert.equal(spells.tongueChance(seat, 1000), 0);
  seat.sheet.items.push(ringOf(MIRROR), ringOf(TONGUES));
  const page = Object.assign(stockSheet(), { level: 5 });
  applySpell(spells.book.get(MIRROR), castingLevel(seat.sheet), page, sinks, () => 0.5, { entity: page, sinks }, { bypassSavingThrows: true, bypassChance: true });
  assert.equal(ward(spells, seat, 1000), spellReflectionChance(page), "the chance the piece's cast lands with");
  assert.equal(ward(spells, seat, 1000), 35);
  assert.equal(spells.tongueChance(seat, 1000), 45, 'and a Comprehend Languages the same way');
  seat.sheet.activeEffects[0].chance = 90;
  assert.equal(ward(spells, seat, 1000), 35, "a saved one past the piece's chance is held to it");
  const worn = seatOf([], { account: 'acct-cat' });
  worn.sheet.items.push(Object.assign(ringOf(MIRROR), { enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenHeld, param: MIRROR }] }));
  worn.sheet.activeEffects = [{ kind: 'spellReflection', chance: 35, roundsRemaining: 5 }];
  assert.equal(ward(spells, worn, 1000), 0, 'a piece that casts only while held, and is not worn, casts no saved one');
});

test("saved ward: a mate's gift saved before the door is held to what the seat itself casts, and one the server judged counts at the caster's level", () => {
  const gift = { name: 'Mirror for a mate', element: 4, rangeType: 1, custom: true, effects: [{ ...fxOf(21, 40, 10), chanceMod: 4 }] };
  const ann = seatOf([gift]);
  const ben = seatOf([self('Small mirror', 21, 20, 10)], { rid: 'relay000m', account: 'acct-ben', ci: `r${'e'.repeat(20)}`, pos: [0, 0, 2] });
  const spells = spellsOver([{ seat: ann, feet: ann.shadow.motor.pos }, { seat: ben, feet: ben.shadow.motor.pos }]);
  ben.sheet.activeEffects = [{ kind: 'spellReflection', chance: 60, roundsRemaining: 10, bundleAlly: true }];
  assert.equal(ward(spells, ben, 1000), 20, "a saved gift reflects at most as the seat's own book does");
  ben.sheet.activeEffects = [];
  const cast = readGsCast({ t: 'cast', n: 1, k: 0, h: spellKey(gift), d: [0, 0, 1], a: 'relay000m' });
  assert.deepEqual(spells.cast(ann, cast, 2000), { landed: 1 });
  const page = Object.assign(stockSheet(), { level: 5 });
  applySpell(allyCastSpell(gift), castingLevel(ann.sheet), page, sinks, () => 0.5, null, { allyCast: true });
  assert.equal(ward(spells, ben, 3000), spellReflectionChance(page), 'a gift the server saw, as it lands on the mate');
  assert.equal(ward(spells, ben, 3000), 60);
  assert.equal(ward(spells, ann, 3000), 0, "a cast on a mate is not its caster's");
  const late = 3000 + SPELL_MEMORY_MS + 1000;
  for (let n = 0; n < 3; n++) spells._seat(seatOf([], { account: `acct-${n}`, ci: `r${String(n).padStart(20, '0')}` }), late);
  assert.equal(ward(spells, ben, late), 60, "a live gift keeps the mate's spell state while it is quiet");
  assert.equal(ward(spells, ben, 2000 + 10 * ROUND_MS), 0, 'for its rounds');
});
