// A FIXTURE'S FIRST SAVE IS A LAWFUL BIRTH. The realm pins' (test/realmSeat.mjs freshSave), the load bots' (tools/
// loadHarness.mjs BIRTH, through tools/lib/fleetBot.mjs freshCharacter and saveOf) and the cheat bots' kit
// (tools/lib/gsCheatScenarios.mjs kitSave) are born through one helper (tools/lib/lawfulBirth.mjs). Each passes the
// class law, the book law and the whole first-save law, so a change to any of them fails here, not on a beta run.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { birthClassRefusal } from '../../src/net/realm/birthClass.js';
import { birthBookRefusal } from '../../src/net/realm/birthBook.js';
import { firstSaveRefusal } from '../../server-account/src/realm.js';
import { lawfulBirth, BIRTH_SKILLS } from '../../tools/lib/lawfulBirth.mjs';
import { BIRTH } from '../../tools/loadHarness.mjs';
import { freshCharacter, saveOf } from '../../tools/lib/fleetBot.mjs';
import { kitSave, KIT_MAGICKA, BOOK_SPELL, UNBOOKED_SPELL } from '../../tools/lib/gsCheatScenarios.mjs';
import { freshSave } from '../realmSeat.mjs';

/** The laws over a first save's text: the class law's and the book law's reasons, and the service's answer for a
 *  newborn's row. */
const judged = (text) => ({
  cls: birthClassRefusal(JSON.parse(text)),
  book: birthBookRefusal(JSON.parse(text)),
  first: firstSaveRefusal(text, {}),
});
const LAWFUL = { cls: null, book: null, first: null };
/** The kit's spell as the cheat bots load it: the record at the kit's index (SPELLS.STD on a run). */
const STAND_IN = Object.freeze({ index: BOOK_SPELL, name: 'Stand-in', effects: [] });
const bot = { n: 1, name: 'Load Bot 1', town: { px: 200, py: 200 }, phase: 0, mover: true, speed: 0.5, radius: 0.2 };

test('the helper: a class the builder makes, with the numbers the fixtures had, each call a fresh object', () => {
  const b = lawfulBirth();
  assert.deepEqual([...b.career.primarySkills, ...b.career.majorSkills, ...b.career.minorSkills], [...BIRTH_SKILLS]);
  assert.deepEqual([b.maxHealth, b.health, b.maxMagicka, b.magicka, b.level], [50, 50, 50, 50, 1]);
  assert.equal(birthClassRefusal(b), null);
  b.career.hitPointsPerLevel = 31;
  b.stats.strength = 99;
  assert.equal(birthClassRefusal(lawfulBirth()), null, 'a caller that changes its copy changes no other');
});

test("the realm pins' first save (freshSave) is lawful, and a pin's extra fields still ride it", () => {
  assert.deepEqual(judged(JSON.stringify(freshSave({ name: 'Pin' }))), LAWFUL);
  assert.equal(freshSave({ goldPieces: 7 }).goldPieces, 7);
});

test("the load bots' first save is lawful: the harness's checkpoint and the fleet bot's own save", () => {
  assert.deepEqual(judged(JSON.stringify({ name: bot.name, level: 1, goldPieces: 100, items: [], ...BIRTH })), LAWFUL);
  assert.deepEqual(judged(saveOf(freshCharacter(bot.name), bot, 1, 1000)), LAWFUL);
});

test("the cheat bots' kit is a lawful first save, its magicka the birth's and its spell the one creation hands", () => {
  const text = kitSave(STAND_IN, 'Kit', 1000);
  assert.deepEqual(judged(text), LAWFUL);
  const save = JSON.parse(text);
  assert.deepEqual([save.maxMagicka, save.magicka], [KIT_MAGICKA, KIT_MAGICKA]);
  assert.equal(KIT_MAGICKA, 50);
  assert.deepEqual(save.spells, [BOOK_SPELL], 'the book holds the kit spell by its index');
  // a spell creation does not hand the class is refused, so the kit's spell stays the class's own
  const other = kitSave({ ...STAND_IN, index: UNBOOKED_SPELL }, 'Kit', 1000);
  assert.deepEqual(judged(other), { cls: null, book: 'book', first: { error: 'realm-birth' } });
});

test('a fixture that lost its class fails here: no class, or a forged one, is refused', () => {
  const save = JSON.parse(kitSave(STAND_IN, 'Kit', 1000));
  assert.equal(birthClassRefusal({ ...save, careerIndex: undefined }), 'class');
  assert.equal(birthClassRefusal({ ...save, maxHealth: 51 }), 'health');
  assert.deepEqual(firstSaveRefusal(JSON.stringify({ ...save, career: null }), {}), { error: 'realm-birth' });
});
