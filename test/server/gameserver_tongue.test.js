// The Comprehend Languages a served room's language check reads (game-server/src/spells.js tongueChance): the seat's
// own casts and a mate's as the server judged them, the record's worn items, and an entry the record saved, held to
// what the record's own book casts. Each is read as the page's check reads the page's own entries (effects.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { RoomSpells, ROUND_MS, SPELL_MEMORY_MS } from '../../game-server/src/spells.js';
import { stockSheet, clipCurses, restoredSheet } from '../../game-server/src/character.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { SKILLS, skillValue } from '../../src/systems/skills.js';
import { applySpell, comprehendLanguagesChance, chanceValue } from '../../src/systems/effects.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { castingLevel } from '../../src/systems/mentorMode.js';
import { readGsCast, readGsGift, spellKey } from '../../src/net/gsWire.js';
import { allyCastSpell } from '../../src/systems/allyCast.js';

const ROOM = 'dungeon:4242';
/** A Comprehend Languages effect of `chance` for `rounds`, the same at every level. */
const tongueFx = (chance, rounds) => ({ type: 44, subType: 255, durationBase: rounds, durationMod: 0, durationPerLevel: 1, chanceBase: chance, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 0, magnitudeBaseHigh: 0, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 });
const selfSpell = (name, chance, rounds = 5) => ({ name, element: 4, rangeType: 0, custom: true, effects: [tongueFx(chance, rounds)] });
const sinks = { hurt() {}, heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} };

/** A seat on its record, with a book of `spells`, its relay id `rid`, standing at `pos`. */
function seatOf(spells = [], { rid = 'relay000a', ci = `r${'d'.repeat(20)}`, account = 'acct-ann', pos = [0, 0, 0] } = {}) {
  const sheet = Object.assign(stockSheet(), { level: 5, magicka: 300, maxMagicka: 300, spells: [...spells] });
  return { rid, ci, account, name: rid, sheet, sheetFrom: 'record', send() {}, shadow: { anchored: true, motor: { pos: [...pos] } } };
}
/** A room for the spells: its bodies, and a count whose ally heal finds a body by its relay id. */
function roomOf(bodies = []) {
  return {
    key: ROOM,
    nowMs: 0,
    log() {},
    foes: [],
    rest: new Map(),
    bodies,
    vitals: { allyCast: (seat, _spell, _level, rid) => bodies.some((b) => b.seat !== seat && b.seat.rid === rid), spent() {}, healCast() {}, affords: () => true, castRead: () => null },
  };
}
/** The page's own player with the entries `saved`, after its own casts of `spells` at `level`. */
function pageWith(saved, spells = [], level = 1) {
  const me = Object.assign(stockSheet(), { activeEffects: saved.map((a) => ({ ...a })) });
  for (const spell of spells) applySpell(spell, level, me, sinks, () => 0.5, { entity: me, sinks });
  return me;
}

test("tongue: an entry the record saved holds no more than the record's own book casts, its chance and its rounds; an honest one stands", () => {
  const spells = new RoomSpells(roomOf());
  const forged = seatOf();
  forged.sheet.activeEffects = [{ kind: 'comprehendLanguages', chance: 100000, roundsRemaining: 1e9 }];
  assert.equal(spells.tongueChance(forged, 1000), 0, 'a book that casts none holds none');
  forged.sheet.spells = [selfSpell('Tongues', 40, 5)];
  assert.equal(spells.tongueChance(forged, 1000), 40, "held to the book's chance");
  assert.equal(spells.tongueChance(forged, 1000 + 5 * ROUND_MS), 0, "and to the book's rounds");
  const honest = seatOf([selfSpell('Tongues', 40, 5)], { account: 'acct-ben' });
  honest.sheet.activeEffects = [{ kind: 'comprehendLanguages', chance: 40, roundsRemaining: 3 }];
  assert.equal(spells.tongueChance(honest, 1000), 40, 'a cast before the door counts in the room');
  assert.equal(spells.tongueChance(honest, 1000 + 3 * ROUND_MS), 0, 'for the rounds it had left');
  const worded = seatOf([selfSpell('Tongues', 40, 5)], { account: 'acct-cat' });
  worded.sheet.activeEffects = [{ kind: 'comprehendLanguages', chance: 40, roundsRemaining: 3, heldItem: { name: 'Ring' } }, { kind: 'comprehendLanguages', chance: 40, roundsRemaining: 3, ended: true }];
  assert.equal(spells.tongueChance(worded, 1000), 0, "a worn item's saved entry and an ended one count nothing: the worn item is read off the record");
});

test("tongue: a seat's own live cast and a mate's live gift keep its spell state while it is quiet, so the room's other seats' casts forget neither", () => {
  const late = SPELL_MEMORY_MS + 1000;
  const others = (spells) => {
    for (let n = 0; n < 3; n++) spells._seat(seatOf([], { account: `acct-${n}`, ci: `r${String(n).padStart(20, '0')}` }), late);
  };
  const mine = new RoomSpells(roomOf());
  const own = seatOf([selfSpell('Tongues', 40, 1000)]);
  mine._self(own, mine._seat(own, 0), own.sheet.spells[0], 1, 0);
  others(mine);
  assert.equal(mine.tongueChance(own, late), 40, 'its own cast');
  const theirs = new RoomSpells(roomOf());
  const gifted = seatOf([], { account: 'acct-ben', ci: `r${'e'.repeat(20)}` });
  theirs._seat(gifted, 0).mateTongue = { chance: 30, until: 1000 * ROUND_MS };
  others(theirs);
  assert.equal(theirs.tongueChance(gifted, late), 30, "a mate's gift");
});

test("tongue: a forged curse entry raises the tongue no more than the curse itself: the restore holds its maps to the curse's own table", () => {
  const sheet = stockSheet();
  sheet.skills = new Array(35).fill(20);
  sheet.stats = { ...sheet.stats, personality: 80 };
  sheet.activeEffects = [{ kind: 'racialOverride', racial: 'vampirism', clan: 0, skillMods: { [SKILLS.Orcish]: 1000, [SKILLS.Stealth]: 1000 }, statMods: { personality: 500, intelligence: 9 } }];
  clipCurses(sheet);
  assert.deepEqual(sheet.activeEffects[0].skillMods, { [SKILLS.Stealth]: 30 }, "a vampire's own skills, at its own mod");
  assert.deepEqual(sheet.activeEffects[0].statMods, { personality: 20 }, 'and its own attributes, a quarter of its own 80');
  assert.deepEqual(sheet.activeEffects[0].statMaxMods, { personality: 20 }, 'the cap lifted by what the night raised, no more');
  assert.equal(skillValue(sheet, SKILLS.Orcish), 20, 'no tongue from it');
  const wolf = { activeEffects: [{ kind: 'racialOverride', racial: 'lycanthropy', isTransformed: false, skillMods: { [SKILLS.Stealth]: 30 }, statMods: { strength: 40 } }, { kind: 'racialOverride', racial: 'ghost', skillMods: { [SKILLS.Stealth]: 5 } }] };
  clipCurses(wolf);
  assert.deepEqual([wolf.activeEffects[0].skillMods, wolf.activeEffects[0].statMods, wolf.activeEffects[1].skillMods], [{}, {}, {}], "a werewolf's are the beast's alone, and no other curse has any");
});

test('tongue: a record restored for a seat holds its curse entries to their tables, so a forged one in the save raises no language', () => {
  const saveOf = (/** @type {any[]} */ activeEffects) => {
    const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
    e.activeEffects = activeEffects;
    e.stats = { ...e.stats, personality: 80 };
    return JSON.parse(JSON.stringify(snapshotPlayer(e)));
  };
  const plain = restoredSheet(saveOf([]));
  const forged = restoredSheet(saveOf([{ kind: 'racialOverride', racial: 'vampirism', clan: 0, skillMods: { [SKILLS.Orcish]: 1000 }, statMods: { personality: 500 } }]));
  assert.ok(plain && forged);
  assert.equal(skillValue(forged, SKILLS.Orcish), skillValue(plain, SKILLS.Orcish), 'no tongue from a vampire');
  assert.deepEqual(forged.activeEffects.find((a) => a.kind === 'racialOverride').statMods, { personality: 20 }, "and Personality at the curse's own share of its 80");
});

test("tongue: a recast onto a live Comprehend Languages renews its rounds and keeps its chance, as the page's landing keeps it", () => {
  const strong = selfSpell('Tongues', 40);
  const weak = selfSpell('Mumble', 10);
  const spells = new RoomSpells(roomOf());
  const seat = seatOf([strong, weak]);
  const s = spells._seat(seat, 0);
  spells._self(seat, s, strong, 1, 0);
  spells._self(seat, s, weak, 1, 1000);
  assert.equal(spells.tongueChance(seat, 2000), comprehendLanguagesChance(pageWith([], [strong, weak])), 'the live one stands');
  assert.equal(spells.tongueChance(seat, 2000), 40);
  assert.equal(spells.tongueChance(seat, 1e7 - 1000), 0, 'it ends with its rounds');
  spells._self(seat, s, weak, 1, 1e7);
  assert.equal(spells.tongueChance(seat, 1e7 + 1000), comprehendLanguagesChance(pageWith([], [weak])), 'past its rounds a weaker cast is its own');
  const saver = seatOf([strong, weak], { account: 'acct-ben' });
  saver.sheet.activeEffects = [{ kind: 'comprehendLanguages', chance: 40, roundsRemaining: 3 }];
  spells._self(saver, spells._seat(saver, 1000), weak, 1, 1000);
  assert.equal(spells.tongueChance(saver, 1000 + 4 * ROUND_MS), comprehendLanguagesChance(pageWith(saver.sheet.activeEffects, [weak])), "onto the one its record saved, the saved chance stands");
});

test("tongue: a worn item that casts Comprehend Languages while held counts at the record's level, as the page's held cast lands", () => {
  const TONGUES = 77;
  const spells = new RoomSpells(roomOf());
  spells.book = new Map([[TONGUES, { ...selfSpell('Tongues', 35), index: TONGUES }]]);
  const seat = seatOf();
  const ring = Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), {
    enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenHeld, param: TONGUES }],
  });
  assert.equal(spells.tongueChance(seat, 0), 0);
  seat.sheet.items.push(ring);
  equipItem(seat.sheet, ring);
  assert.equal(spells.tongueChance(seat, 0), chanceValue(tongueFx(35, 5), seat.sheet.level));
  assert.equal(spells.tongueChance(seat, 0), 35);
});

test("tongue: a mate's cast or area gift of Comprehend Languages counts on the mate at the caster's level, apart from the mate's own, as the gift lands on the mate's page", () => {
  const gift = { name: 'Tongues', element: 4, rangeType: 1, custom: true, effects: [tongueFx(25, 5)] };
  const area = { ...gift, name: 'Tongues all round', rangeType: 3 };
  const ann = seatOf([gift, area]);
  const ben = seatOf([selfSpell('Mumble', 10)], { rid: 'relay000m', account: 'acct-ben', ci: `r${'e'.repeat(20)}`, pos: [0, 0, 2] });
  const room = roomOf([{ seat: ann, feet: ann.shadow.motor.pos }, { seat: ben, feet: ben.shadow.motor.pos }]);
  const spells = new RoomSpells(room);
  const at = (spell, k, a) => readGsCast({ t: 'cast', n: k + 1, k, h: spellKey(spell), d: [0, 0, 1], ...(a ? { a } : {}) });
  assert.deepEqual(spells.cast(ann, at(gift, 0, 'relay000m'), 1000), { landed: 1 });
  const page = pageWith([]);
  applySpell(allyCastSpell(gift), castingLevel(ann.sheet), page, sinks, () => 0.5, null, { allyCast: true });
  assert.equal(spells.tongueChance(ben, 2000), comprehendLanguagesChance(page));
  assert.equal(spells.tongueChance(ben, 2000), 25);
  assert.equal(spells.tongueChance(ann, 2000), 0, 'a cast on a mate is not its caster\'s');
  spells._self(ben, spells._seat(ben, 2000), ben.sheet.spells[0], 1, 2000);
  applySpell(ben.sheet.spells[0], 1, page, sinks, () => 0.5, { entity: page, sinks });
  assert.equal(spells.tongueChance(ben, 3000), comprehendLanguagesChance(page), "the mate's own weaker cast stands beside the gift, never over it");
  assert.equal(spells.tongueChance(ben, 3000), 25);
  assert.deepEqual(spells.cast(ann, at(gift, 0, 'relay0009'), 3000), { landed: 0 }, 'no mate by that id: nothing');
  const cat = seatOf([], { rid: 'relay000c', account: 'acct-cat', ci: `r${'f'.repeat(20)}`, pos: [0, 0, 3] });
  room.bodies.push({ seat: cat, feet: cat.shadow.motor.pos });
  spells.cast(ann, at(area, 1), 1e7);
  assert.equal(spells.tongueChance(ann, 1e7 + 100), 25, 'an area of gifts lands on its caster as its own cast');
  assert.deepEqual(spells.gift(ann, readGsGift({ t: 'gift', n: 2, as: ['relay000c'] }), 1e7 + 100), { given: 1 });
  assert.equal(spells.tongueChance(cat, 1e7 + 200), 25, 'and on each mate its gift reached');
});
