// The server's fields written into the live character (src/systems/serverFields.js), each as the save's restore reads
// it (src/systems/save/save.js restorePlayer): every field the table names has a setter, a key it does not name is
// skipped, and a change to the class, a path or a mastery folds the mods.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SERVER_FIELDS } from '../../src/net/realm/saveOwners.js';
import { applyServerFields, FIELD_SETTERS } from '../../src/systems/serverFields.js';
import { PATHS } from '../../src/systems/arcanePaths.js';
import { MARTIAL_PATHS } from '../../src/systems/martialPaths.js';

const ARCANE = PATHS[0].id;
const MARTIAL = MARTIAL_PATHS[0].id;

test('every server field has a setter, and no setter writes a field the table does not name', () => {
  assert.deepEqual(Object.keys(FIELD_SETTERS).sort(), Object.keys(SERVER_FIELDS).sort());
  for (const key of Object.keys(SERVER_FIELDS)) assert.equal(typeof FIELD_SETTERS[key], 'function', key);
});

test("the class lands without the save's path mirrors, a fresh copy; a set with no class keeps the live one", () => {
  const e = { career: { name: 'Old' } };
  const sent = { name: 'Spellsword', primarySkills: [1, 2], martialMirror: { path: MARTIAL }, arcaneMirror: { path: null } };
  assert.deepEqual(applyServerFields(e, { career: sent }), ['career']);
  assert.deepEqual(e.career, { name: 'Spellsword', primarySkills: [1, 2] });
  assert.notEqual(e.career, sent);
  assert.ok(sent.martialMirror, "the answer's own record is left as it came");
  for (const none of [null, 7, 'x', [1]]) {
    applyServerFields(e, { career: none });
    assert.deepEqual(e.career, { name: 'Spellsword', primarySkills: [1, 2] }, String(none));
  }
});

test('masteries keep their whole numbers; a path is a known id or none; the two asks are true or false', () => {
  const e = {};
  applyServerFields(e, { masteredSkills: [3, 'x', 4.5, 7, null], arcanePath: ARCANE, martialPath: MARTIAL });
  assert.deepEqual([e.masteredSkills, e.arcanePath, e.martialPath], [[3, 7], ARCANE, MARTIAL]);
  applyServerFields(e, { masteredSkills: 'all', arcanePath: 'nonsense', martialPath: 12 });
  assert.deepEqual([e.masteredSkills, e.arcanePath, e.martialPath], [[], null, null]);
  applyServerFields(e, { pathPrompted: true, martialPrompted: 'yes' });
  assert.deepEqual([e.pathPrompted, e.martialPrompted], [true, false]);
  applyServerFields(e, { pathPrompted: null, martialPrompted: true });
  assert.deepEqual([e.pathPrompted, e.martialPrompted], [false, true]);
});

test('the amnesty and every gift marker are safe whole numbers, else 0', () => {
  const keys = ['loanAmnesty', 'binderGift', 'walletGift', 'lockpickGift', 'portalGift', 'portalBookGift'];
  const e = {};
  applyServerFields(e, Object.fromEntries(keys.map((k, i) => [k, i + 1])));
  assert.deepEqual(keys.map((k) => e[k]), [1, 2, 3, 4, 5, 6]);
  applyServerFields(e, Object.fromEntries(keys.map((k, i) => [k, [null, '3', 1.5, 2 ** 60, -1, NaN][i]])));
  assert.deepEqual(keys.map((k) => e[k]), [0, 0, 0, 0, -1, 0]);
});

test("the rest are copied as they come, and the character's id only as a name it can play under", () => {
  const e = { characterId: 'c1' };
  const set = {
    race: 'Breton', raceId: 2, careerIndex: 5, reflexes: 1, legacyChoice: { model: 'x' },
    biographyResistDiseaseMod: 1, biographyResistMagicMod: 2, biographyAvoidHitMod: 3,
    biographyResistPoisonMod: 4, biographyFatigueMod: 5, biographyReactionMod: 6,
  };
  applyServerFields(e, set);
  for (const [k, v] of Object.entries(set)) assert.deepEqual(e[k], v, k);
  applyServerFields(e, { characterId: '' });
  applyServerFields(e, { characterId: null });
  assert.equal(e.characterId, 'c1');
  applyServerFields(e, { characterId: 'c2' });
  assert.equal(e.characterId, 'c2');
});

test('a key the table does not name is skipped, and an answer that is not a record writes nothing', () => {
  const e = { goldPieces: 5, skills: [1] };
  assert.deepEqual(applyServerFields(e, { goldPieces: 9e9, skills: [100], raceId: 3 }), ['raceId']);
  assert.deepEqual([e.goldPieces, e.skills, e.raceId], [5, [1], 3]);
  for (const bad of [null, undefined, 'raceId', [['raceId', 1]], 7]) assert.deepEqual(applyServerFields(e, bad), []);
  assert.deepEqual(applyServerFields(null, { raceId: 1 }), []);
});

test('a change to the class, a path or a mastery folds the mods; another field, or the same value again, does not', () => {
  const e = { arcanePath: null, masteredSkills: [3] };
  applyServerFields(e, { loanAmnesty: 2, raceId: 1 });
  assert.equal(e._mods, undefined, 'nothing the folds read');
  applyServerFields(e, { arcanePath: null, masteredSkills: [3] });
  assert.equal(e._mods, undefined, 'the same values: nothing moved');
  assert.deepEqual(applyServerFields(e, { arcanePath: ARCANE }), ['arcanePath']);
  assert.ok(e._mods, 'a path chosen folds at once');
  for (const set of [{ martialPath: MARTIAL }, { masteredSkills: [3, 4] }, { career: { name: 'New' } }]) {
    delete e._mods;
    applyServerFields(e, set);
    assert.ok(e._mods, Object.keys(set)[0]);
  }
});
