// Who owns each field of a realm save (src/net/realm/saveOwners.js), and how the home's merge keeps the server's: an
// act field never moves at a checkpoint, a `once` flag may be set and never cleared, a `rises` marker only climbs, an
// unknown field is the server's, and the career's path mirrors are written from the save's own fields.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  SERVER_FIELDS,
  CLIENT_FIELDS,
  PAGE_FIELDS,
  FIELD_RULES,
  ownerOf,
  ruleOf,
  canonical,
  sameValue,
  bareCareer,
  careerWithMirrors,
  serverFieldsOf,
  mergeServerFields,
  serverSetOf,
  withServerSet,
} from '../../src/net/realm/saveOwners.js';
import { ACT_KINDS, actValid, actSetOf, BOOT_KIND } from '../../src/net/realm/actKinds.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { realmSaveWithHeld } from '../../src/systems/realmSaves.js';
import { stampedText } from '../../src/systems/realmHome.js';

const BASELINE = JSON.parse(readFileSync(new URL('../../tools/serverFieldsBaseline.json', import.meta.url), 'utf8'));

/** A save as this build writes it, of the player entity as it is born. */
function realSave() {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  entity.characterId = 'r0123456789abcdef0123';
  return snapshotPlayer(entity);
}

/** The server's fields of a small save: a mage with no path, asked nothing yet. */
const held = () => ({
  race: 'breton',
  career: { name: 'Mage', primarySkills: [1, 2, 3], arcaneMirror: { path: null, prompted: false, of: 'c1' } },
  arcanePath: null,
  pathPrompted: false,
  characterId: 'c1',
  masteredSkills: [],
  loanAmnesty: 0,
  binderGift: 1,
});

test('saveOwners: every field a save of this build writes has an owner, no field has two, and each server field a rule', () => {
  // the text a checkpoint sends: the save, the spoils its pack holds and the page's stamp
  const keys = Object.keys(JSON.parse(stampedText(realmSaveWithHeld(realSave(), ['spoils-1']), 'mark', 1)));
  assert.ok(keys.includes('realmHeld') && keys.includes('realmCk'), "the walk read the checkpoint's own fields");
  const placed = new Set([...Object.keys(SERVER_FIELDS), ...CLIENT_FIELDS, ...PAGE_FIELDS]);
  const unplaced = keys.filter((k) => !placed.has(k));
  assert.deepEqual(unplaced, [], 'a field the save writes is in no list: place it in saveOwners.js');
  const lists = [Object.keys(SERVER_FIELDS), CLIENT_FIELDS, PAGE_FIELDS];
  for (let i = 0; i < lists.length; i++)
    for (let j = i + 1; j < lists.length; j++) {
      const both = lists[i].filter((k) => lists[j].includes(k));
      assert.deepEqual(both, [], 'a field in two lists');
    }
  for (const [k, rule] of Object.entries(SERVER_FIELDS)) assert.ok(FIELD_RULES.includes(rule), `${k}: ${rule}`);
  assert.equal(ownerOf('race'), 'server');
  assert.equal(ownerOf('position'), 'client');
  assert.equal(ownerOf('goldPieces'), 'page');
  assert.equal(ownerOf('somethingNew'), 'server', 'a field in no list is the server\'s');
  assert.equal(ruleOf('somethingNew'), 'act');
});

test('saveOwners: every field save.js can write has an owner, the ones a newborn leaves out too', () => {
  const src = readFileSync(new URL('../../src/systems/save/save.js', import.meta.url), 'utf8');
  const found = new Set([...src.matchAll(/\bsnap\.([A-Za-z_]\w*)\s*(?:=(?!=)|\?\?=)/g)].map((x) => x[1]));
  // the lists save.js writes a field at a time (`for (const k of LIST) snap[k] = ...`)
  for (const [, name, body] of src.matchAll(/^const ([A-Z_]+) = \[([\s\S]*?)\];/gm))
    if (src.includes(`of ${name}) snap[k]`)) for (const [, k] of body.matchAll(/'([A-Za-z_]\w*)'/g)) found.add(k);
  assert.ok(found.size > 100, `the walk read the save's fields (${found.size})`);
  const placed = new Set([...Object.keys(SERVER_FIELDS), ...CLIENT_FIELDS, ...PAGE_FIELDS]);
  assert.deepEqual([...found].filter((k) => !placed.has(k)), [], 'a field save.js writes is in no list');
});

test('saveOwners: the page\'s list only shrinks (tools/serverFieldsBaseline.json)', () => {
  assert.ok(PAGE_FIELDS.length <= BASELINE.page, `a field went back to the page's word: ${PAGE_FIELDS.length} > ${BASELINE.page}`);
  assert.equal(PAGE_FIELDS.length, BASELINE.page, `the page's list shrank: lower the baseline to ${PAGE_FIELDS.length}`);
});

test('saveOwners: a checkpoint keeps the server\'s act fields and says them; the page\'s own fields pass', () => {
  const page = { ...held(), race: 'nord', masteredSkills: [5], goldPieces: 900, position: { x: 1 } };
  const r = mergeServerFields(held(), page);
  assert.equal(r.save.race, 'breton');
  assert.deepEqual(r.save.masteredSkills, []);
  assert.equal(r.save.goldPieces, 900, 'gold is still the page\'s word');
  assert.deepEqual(r.save.position, { x: 1 });
  assert.deepEqual(r.kept.sort(), ['masteredSkills', 'race']);
  assert.deepEqual(r.told, { race: 'breton', masteredSkills: [] });
  assert.equal(page.race, 'nord', 'the page\'s object is not written');
});

test('saveOwners: an honest checkpoint moves nothing and is the same object', () => {
  const save = { ...held(), goldPieces: 5 };
  const r = mergeServerFields(held(), save);
  assert.equal(r.save, save);
  assert.deepEqual([r.kept, r.told], [[], {}]);
});

test('saveOwners: a once flag is set and never cleared; a rising marker climbs and never falls', () => {
  const set = mergeServerFields(held(), { ...held(), pathPrompted: true, career: careerWithMirrors(held().career, { ...held(), pathPrompted: true }) });
  assert.equal(set.save.pathPrompted, true);
  assert.deepEqual(set.kept, []);
  const now = { ...held(), pathPrompted: true };
  const cleared = mergeServerFields(now, { ...now, pathPrompted: false });
  assert.equal(cleared.save.pathPrompted, true);
  assert.deepEqual(cleared.told, { pathPrompted: true });
  const id = mergeServerFields(held(), { ...held(), characterId: 'someone-else' });
  assert.equal(id.save.characterId, 'c1', 'an id once set stays');
  assert.equal(mergeServerFields(held(), { ...held(), loanAmnesty: 1 }).save.loanAmnesty, 1);
  const fell = mergeServerFields({ ...held(), binderGift: 2 }, { ...held(), binderGift: 1 });
  assert.equal(fell.save.binderGift, 2);
  const odd = mergeServerFields(held(), { ...held(), loanAmnesty: 1.5 });
  assert.equal(odd.save.loanAmnesty, 0, 'a marker is a whole number');
});

test('saveOwners: a book loses spells and moves them at a checkpoint, and gains or changes none (mutants: the book rule)', () => {
  const bolt = { name: 'Bolt', index: -1, effects: [{ type: 4, subType: 0, magnitudeBaseHigh: 10 }] };
  const have = { ...held(), spells: [30, bolt, 31] };
  const take = (spells) => mergeServerFields(have, { ...held(), spells });
  for (const spells of [[31, 30, bolt], [bolt, 31], [], [{ effects: [{ magnitudeBaseHigh: 10, subType: 0, type: 4 }], index: -1, name: 'Bolt' }]]) {
    const r = take(spells);
    assert.deepEqual([r.save.spells, r.kept], [spells, []], `${JSON.stringify(spells)}: a delete, a swap or a sort`);
  }
  const raised = { ...bolt, effects: [{ ...bolt.effects[0], magnitudeBaseHigh: 100 }] };
  for (const spells of [[30, bolt, 31, 32], [30, bolt, 31, 30], [30, raised, 31], [30, { ...bolt, name: 'Big' }, 31], [30, 30], { 0: 30 }, null]) {
    const r = take(spells);
    assert.deepEqual([r.save.spells, r.kept], [have.spells, ['spells']], `${JSON.stringify(spells)}: an act's work, not the page's`);
    assert.deepEqual(r.told.spells, have.spells);
  }
});

test('saveOwners: a field the server has no value for takes an empty one, never a value', () => {
  const have = { race: 'breton' };
  const r = mergeServerFields(have, { race: 'breton', masteredSkills: [], arcanePath: null, martialPath: 'blademaster' });
  assert.deepEqual(r.save.masteredSkills, []);
  assert.equal(r.save.arcanePath, null);
  assert.equal('martialPath' in r.save, false, 'a path the server never held is not the page\'s to give');
  assert.deepEqual(r.told, { martialPath: null });
});

test('saveOwners: a field in no list is the server\'s: the page adds none, and none it drops is lost', () => {
  const r = mergeServerFields({ ...held(), oldField: 3 }, { ...held(), newField: { gold: 1 } });
  assert.equal('newField' in r.save, false);
  assert.equal(r.save.oldField, 3);
  assert.deepEqual(r.kept, ['newField'], "a field the page's build never writes stays without a word");
  assert.deepEqual(r.told, {}, 'the page is told only the fields it has a setter for');
});

test('saveOwners: the career\'s path mirrors are written from the save\'s own fields, never taken from the page', () => {
  const page = { ...held(), career: { ...held().career, arcaneMirror: { path: 'battlemage', prompted: true, of: 'c1' } } };
  const r = mergeServerFields(held(), page);
  assert.deepEqual(r.save.career.arcaneMirror, { path: null, prompted: false, of: 'c1' });
  assert.deepEqual(r.kept, [], 'a mirror is no field of its own');
  const chosen = withServerSet(held(), { arcanePath: 'battlemage' });
  assert.deepEqual(chosen.career.arcaneMirror, { path: 'battlemage', prompted: false, of: 'c1' });
  const martial = withServerSet(held(), { martialPath: 'blademaster' });
  assert.deepEqual(martial.career.martialMirror, { path: 'blademaster', of: 'c1' });
  assert.deepEqual(Object.keys(bareCareer(martial.career)).sort(), ['name', 'primarySkills']);
  const s = realSave();
  assert.deepEqual(s.career, careerWithMirrors(s.career, s), 'save.js writes the mirrors the same way');
});

test('saveOwners: values compare by content, keys in any order; a missing field equals null', () => {
  assert.equal(canonical({ b: 1, a: [1, { d: 2, c: 3 }] }), canonical({ a: [1, { c: 3, d: 2 }], b: 1 }));
  assert.ok(sameValue(undefined, null));
  assert.ok(!sameValue(0, null));
  assert.deepEqual(Object.keys(serverFieldsOf({ race: 'x', goldPieces: 1, position: 2, zz: 3 })).sort(), ['race', 'zz']);
});

test('actKinds: each act names only server fields; a judge\'s answer past its act, or a page\'s boot, is not believed', () => {
  for (const [k, kind] of Object.entries(ACT_KINDS))
    for (const key of kind.keys) assert.ok(Object.hasOwn(SERVER_FIELDS, key), `${k} may move ${key}, a field the server does not own`);
  assert.ok(actValid({ k: 'master', a: { id: 34 } }));
  assert.ok(!actValid({ k: 'master', a: { id: 35 } }));
  assert.ok(!actValid({ k: 'master', a: { id: '3' } }));
  assert.ok(actValid({ k: 'arcanePath', a: { id: 'battlemage' } }));
  assert.ok(!actValid({ k: 'arcanePath', a: { id: 'Battle-Mage!' } }));
  assert.ok(actValid({ k: 'specReset', a: { family: 'martial' } }));
  assert.ok(!actValid({ k: 'specReset', a: { family: 'both' } }));
  assert.ok(actValid({ k: 'skillSwap', a: { out: 3, inn: 4 } }));
  assert.ok(!actValid({ k: 'skillSwap', a: { out: 3, inn: 3 } }));
  assert.ok(!actValid({ k: BOOT_KIND }), 'the boot is the home\'s ask, never the page\'s');
  assert.ok(!actValid({ k: 'toString' }));
  assert.deepEqual(actSetOf('master', { masteredSkills: [3] }), { masteredSkills: [3] });
  assert.equal(actSetOf('master', { masteredSkills: [3], race: 'nord' }), null);
  assert.equal(actSetOf('master', { goldPieces: 9 }), null);
  assert.deepEqual(actSetOf(BOOT_KIND, { race: 'nord', career: {} }), { race: 'nord', career: {} });
  // a gift's marker rises with its item, which the page's restore gives: a boot that set it would keep the item away
  const boot = actSetOf(BOOT_KIND, { race: 'nord', binderGift: 1, loanAmnesty: 1, pathPrompted: true, characterId: 'c9' });
  assert.deepEqual(boot, { race: 'nord' }, 'a boot keeps the act fields alone');
  assert.deepEqual(actSetOf(BOOT_KIND, { race: 'nord', spells: [8] }), { race: 'nord', spells: [8] }, 'and the book, as the server keeps it');
  const row = [4, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
  assert.ok(actValid({ k: 'spellMake', a: { e: [row], r: 2, l: 0, m: 'Ember', i: 68, f: 1 } }));
  for (const a of [{ e: [row.slice(1)] }, { e: [[...row.slice(0, 12), 256]] }, { e: [row, row, row, row] }, { r: 5 }, { m: 'n'.repeat(32) }, { i: 69 }, { f: 2.5 }])
    assert.ok(!actValid({ k: 'spellMake', a: { e: [row], r: 2, l: 0, m: 'Ember', i: 5, f: 1, ...a } }), JSON.stringify(a));
  assert.ok(actValid({ k: 'spellBuy', a: { i: 30, q: 255, f: 0.5 } }));
  assert.ok(!actValid({ k: 'spellBuy', a: { i: 30, q: 256, f: 1 } }));
  assert.ok(!actValid({ k: 'spellBuy', a: { i: 1.5, q: 0, f: 1 } }));
  assert.equal(actSetOf(BOOT_KIND, { goldPieces: 9 }), null, 'a boot moves only server fields');
  assert.equal(serverSetOf([1]), null);
});
