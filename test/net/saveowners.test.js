// Who owns each field of a realm save (src/net/realm/saveOwners.js), and how the home's merge keeps the server's: an
// act field never moves at a checkpoint, a `once` flag may be set and never cleared, a `rises` marker only climbs, a
// clock is floored and never falls, a night waits for the held clock, an unknown field is the server's, and the
// career's path mirrors are written from the save's own fields.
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
  holdPageFields,
  serverSetOf,
  withServerSet,
  withActSlots,
  slotsTaken,
  lawfulSet,
  SLOT_FIELDS,
  SERVER_SKILL_SLOTS,
} from '../../src/net/realm/saveOwners.js';
import { SKILLS } from '../../src/systems/skills.js';
import { ACT_KINDS, actValid, actSetOf, BOOT_KIND } from '../../src/net/realm/actKinds.js';
import { OWN_HELD_GROUPS } from '../../src/net/realm/ownedFields.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { realmSaveWithHeld } from '../../src/systems/realmSaves.js';
import { stampedText } from '../../src/systems/realmHome.js';
import { sharedClassicMinutes } from '../../src/net/wire.js';
import { newHeld, heldTicked, heldNight, HELD_NIGHT_MINUTES, HELD_NIGHT_SECONDS } from '../../src/net/realm/heldClock.js';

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

test('saveOwners: a guild list is compared by what it holds: none, an empty book and two empty books are one list, and a join the home does not hold is still kept (mutants: compared as written)', () => {
  const none = [undefined, null, {}, { mortal: {}, vampire: {} }];
  for (const have of none)
    for (const page of none) {
      const r = mergeServerFields({ ...held(), guildMemberships: have }, { ...held(), guildMemberships: page });
      assert.deepEqual([r.kept, r.told], [[], {}], `${JSON.stringify(have)} against ${JSON.stringify(page)}`);
    }
  // a plain book is the mortal book of a store
  const book = { 41: { rank: 2, lastRankChange: 10 } };
  assert.deepEqual(mergeServerFields({ ...held(), guildMemberships: book }, { ...held(), guildMemberships: { mortal: book, vampire: {} } }).kept, []);
  // where the home holds the list, a guild it does not hold, a rank it does not and a book moved to the other life are kept
  holdPageFields(['guildMemberships']);
  try {
    for (const page of [{ mortal: book, vampire: {} }, book, { mortal: {}, vampire: book }])
      assert.deepEqual(mergeServerFields({ ...held(), guildMemberships: {} }, { ...held(), guildMemberships: page }).kept, ['guildMemberships'], JSON.stringify(page));
    const risen = { mortal: { 41: { rank: 9, lastRankChange: 10 } }, vampire: {} };
    const r = mergeServerFields({ ...held(), guildMemberships: { mortal: book, vampire: {} } }, { ...held(), guildMemberships: risen });
    assert.deepEqual([r.kept, r.save.guildMemberships], [['guildMemberships'], { mortal: book, vampire: {} }]);
    for (const have of none) assert.deepEqual(mergeServerFields({ ...held(), guildMemberships: have }, { ...held(), guildMemberships: { mortal: {}, vampire: {} } }).kept, [], 'held, and none still none');
  } finally {
    holdPageFields([]);
  }
});

test('saveOwners: an honest checkpoint keeps nothing against the page, and the held clock is written in', () => {
  const save = { ...held(), goldPieces: 5 };
  const r = mergeServerFields(held(), save);
  assert.deepEqual(r.save, { ...save, held: newHeld() });
  assert.deepEqual([r.kept, r.told], [[], {}]);
  const again = { ...save, held: r.held };
  assert.equal(mergeServerFields(r.fields, again).save, again, 'a save that moves nothing is the same object');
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
  assert.equal(mergeServerFields(held(), { ...held(), binderGift: 2 }).save.binderGift, 2);
  const fell = mergeServerFields({ ...held(), binderGift: 2 }, { ...held(), binderGift: 1 });
  assert.equal(fell.save.binderGift, 2);
  const odd = mergeServerFields(held(), { ...held(), binderGift: 1.5 });
  assert.equal(odd.save.binderGift, 1, 'a marker is a whole number');
  // the amnesty is the server's now: the boot runs it, and a checkpoint's word is never taken
  assert.equal(mergeServerFields(held(), { ...held(), loanAmnesty: 1 }).save.loanAmnesty, 0);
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

/** A held group's fields, the server's only while it holds them (heldGroups.js). */
const HELD_KEYS = Object.values(OWN_HELD_GROUPS).flat();
test('actKinds: each act names only server fields; a judge\'s answer past its act, or a page\'s boot, is not believed', () => {
  for (const [k, kind] of Object.entries(ACT_KINDS))
    for (const key of kind.keys)
      assert.ok(Object.hasOwn(SERVER_FIELDS, key) || SLOT_FIELDS.includes(key) || HELD_KEYS.includes(key), `${k} may move ${key}, a field the server does not own`);
  assert.ok(actValid({ k: 'master', a: { id: 34 } }));
  assert.ok(!actValid({ k: 'master', a: { id: 35 } }));
  assert.ok(!actValid({ k: 'master', a: { id: '3' } }));
  assert.ok(actValid({ k: 'arcanePath', a: { id: 'battlemage' } }));
  assert.ok(!actValid({ k: 'arcanePath', a: { id: 'Battle-Mage!' } }));
  // a paid act carries its id, so it is never taken for another asked alike
  const i = '0123456789abcdef';
  assert.ok(actValid({ k: 'specReset', a: { family: 'martial', i } }));
  assert.ok(!actValid({ k: 'specReset', a: { family: 'martial' } }));
  assert.ok(!actValid({ k: 'specReset', a: { family: 'both', i } }));
  assert.ok(actValid({ k: 'skillSwap', a: { out: 3, inn: 4, i } }));
  assert.ok(!actValid({ k: 'skillSwap', a: { out: 3, inn: 3, i } }));
  assert.ok(!actValid({ k: BOOT_KIND }), 'the boot is the home\'s ask, never the page\'s');
  assert.ok(!actValid({ k: 'toString' }));
  assert.deepEqual(actSetOf('master', { masteredSkills: [3] }), { masteredSkills: [3] });
  assert.equal(actSetOf('master', { masteredSkills: [3], race: 'nord' }), null);
  assert.equal(actSetOf('master', { goldPieces: 9 }), null);
  assert.deepEqual(actSetOf(BOOT_KIND, { race: 'nord', career: {} }), { race: 'nord', career: {} });
  // a gift's marker rises with its item, which the page's restore gives: a boot that set it would keep the item away
  const boot = actSetOf(BOOT_KIND, { race: 'nord', binderGift: 1, loanAmnesty: 1, pathPrompted: true, characterId: 'c9' });
  assert.deepEqual(boot, { race: 'nord', loanAmnesty: 1 }, 'a boot keeps the act fields alone, the amnesty it ran among them');
  assert.deepEqual(actSetOf(BOOT_KIND, { race: 'nord', spells: [8] }), { race: 'nord', spells: [8] }, 'and the book, as the server keeps it');
  const row = [4, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
  assert.ok(actValid({ k: 'spellMake', a: { e: [row], r: 2, l: 0, m: 'Ember', c: 68, f: 1, g: 'MagesGuild', i } }));
  for (const a of [{ e: [row.slice(1)] }, { e: [[...row.slice(0, 12), 256]] }, { e: [row, row, row, row] }, { r: 5 }, { m: 'n'.repeat(32) }, { c: 69 }, { f: 2.5 }, { i: 'aa' }, { g: 'Mages Guild' }])
    assert.ok(!actValid({ k: 'spellMake', a: { e: [row], r: 2, l: 0, m: 'Ember', c: 5, f: 1, i, ...a } }), JSON.stringify(a));
  assert.ok(actValid({ k: 'spellBuy', a: { s: 30, q: 255, f: 0.5, i } }));
  assert.ok(!actValid({ k: 'spellBuy', a: { s: 30, q: 256, f: 1, i } }));
  assert.ok(!actValid({ k: 'spellBuy', a: { s: 30, q: 0, f: 1 } }), 'a paid act carries its id');
  assert.ok(!actValid({ k: 'spellBuy', a: { s: 1.5, q: 0, f: 1, i } }));
  assert.equal(actSetOf(BOOT_KIND, { goldPieces: 9 }), null, 'a boot moves only server fields');
  assert.equal(serverSetOf([1]), null);
});

const NOW = Date.UTC(2026, 10, 8, 12, 0, 0);
const REALM = Math.floor(sharedClassicMinutes(NOW));
/** The server's fields of a character with its clocks: its own clock ahead of the realm's, a night slept. */
const clocked = () => ({ ...held(), classicMinutes: REALM + 5000, worldMinutes: REALM - 600, restNightAt: REALM + 4000 });

test('saveOwners: a clock is floored, never refused, and a fraction says nothing', () => {
  const fields = clocked();
  const r = mergeServerFields(fields, { ...fields, classicMinutes: REALM + 5000.75, worldMinutes: REALM - 599.5 }, { now: NOW });
  assert.deepEqual([r.save.classicMinutes, r.save.worldMinutes], [REALM + 5000, REALM - 600]);
  assert.deepEqual([r.kept, r.told], [[], {}], 'a host that saves a fraction is no cheat');
  const on = mergeServerFields(fields, { ...fields, classicMinutes: REALM + 5100.9, worldMinutes: REALM - 1.2 }, { now: NOW });
  assert.deepEqual([on.save.classicMinutes, on.save.worldMinutes], [REALM + 5100, REALM - 2]);
  assert.deepEqual(on.kept, []);
});

test("saveOwners: a clock that falls keeps the home's minute and tells it, as does one that is no clock", () => {
  const fields = clocked();
  const fell = mergeServerFields(fields, { ...fields, classicMinutes: REALM + 4999, worldMinutes: REALM - 700 }, { now: NOW });
  assert.deepEqual([fell.save.classicMinutes, fell.save.worldMinutes], [REALM + 5000, REALM - 600]);
  assert.deepEqual(fell.kept.sort(), ['classicMinutes', 'worldMinutes']);
  assert.deepEqual(fell.told, { classicMinutes: REALM + 5000, worldMinutes: REALM - 600 });
  for (const bad of [-1, 2 ** 31, Infinity, NaN, '600000', null, undefined]) {
    const r = mergeServerFields(fields, { ...fields, classicMinutes: bad }, { now: NOW });
    assert.deepEqual([r.save.classicMinutes, r.told], [REALM + 5000, { classicMinutes: REALM + 5000 }], String(bad));
  }
  const boot = actSetOf(BOOT_KIND, { race: 'nord', classicMinutes: 1, worldMinutes: 2, restNightAt: 3 });
  assert.deepEqual(boot, { race: 'nord' }, 'a boot moves no clock');
});

test("saveOwners: the world's clock never passes the realm's minute at arrival; the character's own has no ceiling yet", () => {
  const fields = clocked();
  const past = mergeServerFields(fields, { ...fields, worldMinutes: REALM + 90 }, { now: NOW });
  assert.equal(past.save.worldMinutes, REALM, "past it, the home writes the realm's minute");
  assert.deepEqual(past.told, { worldMinutes: REALM });
  const later = mergeServerFields(fields, { ...fields, worldMinutes: REALM + 90 }, { now: NOW + 10 * 60_000 });
  assert.deepEqual([later.save.worldMinutes, later.kept], [REALM + 90, []], 'ten real minutes on, the realm has passed it');
  // a journey, jail, a quest or a cure still moves the character's clock on the page's word
  const own = mergeServerFields(fields, { ...fields, classicMinutes: REALM + 99_999 }, { now: NOW });
  assert.deepEqual([own.save.classicMinutes, own.kept], [REALM + 99_999, []]);
});

test("saveOwners: a night is taken at once, then ten live minutes after the last; each adds a night's sleep", () => {
  const fields = clocked();
  const stamp = REALM + 5480;
  const page = { ...fields, classicMinutes: stamp, restNightAt: stamp };
  const first = mergeServerFields(fields, page, { now: NOW, held: newHeld() });
  assert.deepEqual([first.save.restNightAt, first.kept], [stamp, []]);
  assert.deepEqual(first.held, { ...newHeld(), night: 0, minutes: HELD_NIGHT_MINUTES });
  assert.deepEqual(first.save.held, first.held, 'the held clock rides the save');
  const next = { ...page, classicMinutes: stamp + 600, restNightAt: stamp + 600 };
  const soon = heldTicked(first.held, HELD_NIGHT_SECONDS - 30);
  const refused = mergeServerFields(first.fields, next, { now: NOW, held: soon });
  assert.equal(refused.save.restNightAt, stamp, 'nine and a half minutes on, the home keeps its own');
  assert.deepEqual(refused.told, { restNightAt: stamp });
  assert.deepEqual(refused.held, soon, 'and adds no sleep');
  const due = heldTicked(first.held, HELD_NIGHT_SECONDS);
  const taken = mergeServerFields(first.fields, next, { now: NOW, held: due });
  assert.deepEqual([taken.save.restNightAt, taken.kept], [stamp + 600, []]);
  assert.deepEqual([taken.held.minutes, taken.held.night], [due.minutes + HELD_NIGHT_MINUTES, due.seconds]);
});

test("saveOwners: a night stamp that falls, passes the character's clock or is no stamp is kept", () => {
  const fields = clocked();
  const r = (/** @type {unknown} */ restNightAt) => mergeServerFields(fields, { ...fields, restNightAt }, { now: NOW, held: newHeld() });
  for (const bad of [REALM + 3000, REALM + 5001, REALM + 4500.5, -1, '9', null])
    assert.deepEqual(r(bad).told, { restNightAt: REALM + 4000 }, String(bad));
  assert.equal(r(REALM + 4500).save.restNightAt, REALM + 4500);
  assert.deepEqual(r(REALM + 3000).held, newHeld(), 'a night refused adds nothing');
});

test('saveOwners: the held clock is never taken from the page', () => {
  const home = heldNight(newHeld());
  const forged = { minutes: 99_999, seconds: 99_999, raise: null, train: null, night: null };
  const r = mergeServerFields({ ...clocked(), held: home }, { ...clocked(), held: forged }, { now: NOW });
  assert.deepEqual([r.save.held, r.told], [home, { held: home }], "the home's, from its fields when no clock is handed");
  const running = heldTicked(home, 60);
  const left = mergeServerFields({ ...clocked(), held: home }, clocked(), { now: NOW, held: running });
  assert.deepEqual(left.save.held, running, 'the clock the home runs, written in');
  assert.deepEqual([left.kept, left.told], [[], {}], 'a page leaves it out, and is told nothing');
});

test("saveOwners: a clock is never an empty value, and a night needs a clock a save may carry", () => {
  const { classicMinutes: _c, worldMinutes: _w, ...bare } = clocked();
  for (const empty of ['', [], {}, false]) {
    const r = mergeServerFields(bare, { ...bare, classicMinutes: empty, worldMinutes: empty }, { now: NOW });
    assert.deepEqual(['classicMinutes' in r.save, 'worldMinutes' in r.save], [false, false], JSON.stringify(empty));
    assert.deepEqual(r.told, { classicMinutes: null, worldMinutes: null });
  }
  const none = mergeServerFields(bare, { ...bare, restNightAt: REALM + 6000 }, { now: NOW, held: newHeld() });
  assert.deepEqual([none.told, none.held], [{ restNightAt: REALM + 4000 }, newHeld()], 'no clock: no night');
  const wild = { ...bare, classicMinutes: 2 ** 31 };
  const past = mergeServerFields(wild, { ...wild, restNightAt: REALM + 6000 }, { now: NOW, held: newHeld() });
  assert.deepEqual(past.told, { restNightAt: REALM + 4000 }, 'nor with a clock no save may carry');
  const sane = { ...bare, classicMinutes: REALM + 7000 };
  const taken = mergeServerFields(sane, { ...sane, restNightAt: REALM + 6000 }, { now: NOW, held: newHeld() });
  assert.deepEqual([taken.save.restNightAt, taken.kept], [REALM + 6000, []], 'a sane clock: the night is taken');
});

/** A save's three skill lists, 35 slots each: values 30, no uses, no progress. */
const sheet = () => ({ skills: new Array(35).fill(30), skillUses: new Array(35).fill(0), skillProgress: new Array(35).fill(0) });
const RUN = SKILLS.Running;
const LB = SKILLS.LongBlade;

test("saveOwners: the skills' lists have an owner for each slot, and stay the page's field until the last slot moves", () => {
  assert.deepEqual(
    SERVER_SKILL_SLOTS.map((i) => Object.keys(SKILLS).find((k) => SKILLS[k] === i)).sort(),
    ['Climbing', 'Jumping', 'Running', 'Stealth', 'Swimming'],
  );
  for (const key of SLOT_FIELDS) {
    assert.ok(PAGE_FIELDS.includes(key), `${key} keeps its page slots`);
    assert.equal(ownerOf(key), 'page');
    assert.ok(Object.hasOwn(serverFieldsOf(sheet()), key), "the merge reads the server's slots of it");
  }
  assert.ok(!Object.hasOwn(serverFieldsOf(sheet(), { slots: false }), 'skills'), 'the boot asked again leaves the lists out');
});

test("saveOwners: a checkpoint keeps the server's slots of a skill and tells the list; the page's slots pass (mutants: the slot pass)", () => {
  const home = sheet();
  const page = sheet();
  page.skills[RUN] = 99;
  page.skillUses[RUN] = 5000;
  page.skillProgress[RUN] = 0.9;
  page.skills[LB] = 44;
  page.skillUses[LB] = 12;
  const r = mergeServerFields(home, { ...page });
  assert.deepEqual([r.save.skills[RUN], r.save.skillUses[RUN], r.save.skillProgress[RUN]], [30, 0, 0], "the server's slots");
  assert.deepEqual([r.save.skills[LB], r.save.skillUses[LB]], [44, 12], "the page's slots pass");
  assert.deepEqual(r.kept.sort(), ['skillProgress', 'skillUses', 'skills']);
  assert.deepEqual(r.told.skills, r.save.skills, 'the list is told whole; the page writes its server slots');
  assert.equal(page.skills[RUN], 99, "the page's object is not written");
  const honest = sheet();
  honest.skills[LB] = 50;
  const quiet = mergeServerFields(home, honest);
  assert.deepEqual(quiet.kept, [], "a page that moves only its own slots keeps nothing against it");
  assert.equal(quiet.save.skills, honest.skills);
});

test("saveOwners: a slot the server never wrote holds 0, and a slot that holds no value of its field is set", () => {
  assert.equal(slotsTaken('skillProgress', undefined, undefined), null, 'no list on either side agrees');
  const forged = new Array(35).fill(0);
  forged[RUN] = 0.5;
  assert.deepEqual(slotsTaken('skillProgress', undefined, forged)?.[RUN], 0, 'progress the server never banked');
  const odd = new Array(35).fill(0);
  odd[RUN] = '7';
  assert.equal(slotsTaken('skillUses', new Array(35).fill(0), odd)?.[RUN], 0, 'a count that is no count');
  const held = new Array(35).fill(0);
  held[RUN] = 5;
  assert.deepEqual(slotsTaken('skillUses', held, [1, 2])?.slice(0, 3), [1, 2, 0], 'a short list grows to the slots');
  assert.equal(slotsTaken('skillUses', held, [1, 2])?.[RUN], 5);
  const holes = new Array(35).fill(0);
  holes[RUN] = null;
  assert.equal(slotsTaken('skillUses', new Array(35).fill(0), holes), null, 'an empty slot reads as 0');
});

test("saveOwners: an act's slots are written as it moved them, the uses as a shift, the rest as the set (mutants: whole lists)", () => {
  const judged = sheet();
  judged.skillUses[RUN] = 40;
  judged.skillUses[LB] = 9;
  const now = structuredClone(judged);
  // the save moved while the judge ran: a use heard, a page slot's checkpoint
  now.skillUses[RUN] = 43;
  now.skills[LB] = 31;
  const set = { ...structuredClone(judged), level: 3 };
  set.skills[RUN] = 31;
  set.skillUses[RUN] = 0;
  set.skillUses[LB] = 19;
  delete set.skillProgress;
  const w = withActSlots(now, judged, set);
  assert.equal(w.save.skills[RUN], 31, 'the slot the act moved');
  assert.equal(w.save.skills[LB], 31, 'a slot it did not move stays as the save now holds it');
  assert.deepEqual(w.d, { [RUN]: -40, [LB]: 10 }, 'the uses as a shift from what the judge read');
  assert.equal(w.save.skillUses[RUN], 43, 'the shift is not placed here');
  assert.deepEqual(w.rest, { level: 3 });
  assert.deepEqual(Object.keys(w.told), ['skills']);
  assert.equal(now.skills[RUN], 30, 'the save given is not written');
});

test("saveOwners: a judge's skill lists keep their bounds", () => {
  const s = sheet();
  assert.ok(lawfulSet(s));
  for (const [key, bad] of [['skills', 201], ['skills', 1.5], ['skillUses', -1], ['skillUses', 0.5], ['skillProgress', -0.1]]) {
    const set = sheet();
    set[key][RUN] = bad;
    assert.ok(!lawfulSet(set), `${key} ${bad}`);
  }
  assert.ok(!lawfulSet({ skills: new Array(36).fill(1) }), 'no more slots than a save has');
  assert.ok(!lawfulSet({ skillUses: 'x' }));
  assert.equal(serverSetOf({ skills: [], level: 2 })?.level, 2, 'a judge may answer the lists');
});
