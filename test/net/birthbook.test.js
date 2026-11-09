// A newborn's spellbook at its first save (src/net/realm/birthBook.js): online, creation hands each career the book
// Roleplay & Realism: Items gives its skills, a stock class and a custom one alike. That book passes, fewer of its
// spells pass, and any spell past it is refused, judged from the save alone with no game files. The first save's law
// (server-account/src/realm.js firstSaveRefusal) asks it, and takes every stock class's newborn whole: a founder, an
// heir, and the headless start's book.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { birthBookRefusal } from '../../src/net/realm/birthBook.js';
import { SPELL_RENAME_MAX } from '../../src/net/realm/actKinds.js';
import * as leaf from '../../src/systems/roleplayRealismItems/rriSpells.js';
import * as kits from '../../src/systems/roleplayRealismItems/rriKits.js';
import { installRoleplayRealismModules } from '../../src/systems/roleplayRealismItems/rriInstall.js';
import { rriModule } from '../../src/systems/roleplayRealismItems/rriItems.js';
import { setModSetting, _resetModSettings } from '../../src/systems/modSettings.js';
import { finishChargen } from '../../src/systems/chargenSession.js';
import {
  HEALER_CAREER_INDEX, healOtherSpell, assignStartingSpells, rollStats, rollSkills, spendPoolLowest, STAT_KEYS_ORDER,
} from '../../src/systems/chargen.js';
import { firstSaveRefusal } from '../../server-account/src/realm.js';
import { STOCK_CAREERS } from '../../src/net/realm/stockClassTable.js';
import { RACE_TEMPLATES } from '../../src/systems/races.js';
import { bornValues, familyRng } from '../../src/systems/legacy/family.js';
import { BLOOD_MAX } from '../../src/systems/legacy/legacyLaw.js';
import { SKILLS, SKILL_COUNT } from '../../src/systems/skills.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { graph } from '../importGraph.mjs';
import { firstSaveFor } from '../../tools/lib/lawfulBirth.mjs';

const { RRI_SPELLS } = leaf;
const S = SKILLS;

/** Runs `fn` on an online page. */
function online(fn) {
  const was = globalThis.location;
  globalThis.location = { search: '?online=1' };
  try {
    return fn();
  } finally {
    globalThis.location = was;
  }
}

/** A stock record for each classic spell creation may hand out, as SPELLS.STD keeps it. */
const STOCK = new Map(
  [1, 2, 8, 37, 38, 44, 94, 97].map((index) => [
    index,
    { index, name: `Stock ${index}`, icon: 1, rangeType: 0, element: 4, cost: 10, effects: [{ type: 10, subType: 8 }] },
  ]),
);

/** Careers creation makes: their primary and major skills are all the book reads. */
const CAREERS = {
  mage: { careerIndex: 0, career: { primarySkills: [S.Destruction, S.Alteration, S.Mysticism], majorSkills: [S.Illusion, S.Thaumaturgy, S.Restoration] } },
  healer: { careerIndex: HEALER_CAREER_INDEX, career: { primarySkills: [S.Restoration, S.Medical, S.Alteration], majorSkills: [S.Etiquette, S.Illusion, S.Dodging] } },
  customSchool: { careerIndex: 5, isCustom: true, career: { primarySkills: [S.Thaumaturgy, S.ShortBlade, S.LongBlade], majorSkills: [S.Stealth, S.Mysticism, S.Archery] } },
  customNoSchool: { careerIndex: 8, isCustom: true, career: { primarySkills: [S.ShortBlade, S.LongBlade, S.Archery], majorSkills: [S.Stealth, S.Dodging, S.Medical] } },
};

installRoleplayRealismModules();

const STATS = { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 };

/** A newborn's first save, as an online page's creation makes it (finishChargen) and the account service reads it. */
function bornSave(key) {
  const { careerIndex, isCustom = false, career } = CAREERS[key];
  const six = [...career.primarySkills, ...career.majorSkills];
  const minorSkills = [S.Medical, S.Etiquette, S.Stealth, S.Dodging, S.ShortBlade, S.LongBlade, S.Archery, S.Climbing].filter((s) => !six.includes(s)).slice(0, 6);
  const full = { ...career, minorSkills, name: key, hitPointsPerLevel: 10, advancementMultiplier: 1, abilityFlagsAndSpellPointsBitfield: 0x1000 };
  const result = { name: 'Pin', gender: 'male', race: 'Breton', raceId: 1, faceIndex: 0, careerIndex, isCustom, career: full, stats: { ...STATS }, skills: new Array(SKILL_COUNT).fill(30), reflexes: 2 };
  online(() => finishChargen(playerEntity, result, STOCK, { rolls: () => 0.5 }));
  return JSON.parse(JSON.stringify(snapshotPlayer(playerEntity, {})));
}

/** A spell the save writes whole, as JSON. */
const whole = (spell) => JSON.parse(JSON.stringify(spell));

/** A fresh sheet of the page's own, cloned before any creation here writes the shared one. */
const PRISTINE = structuredClone({ ...playerEntity });
const fresh = () => Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone(PRISTINE));
const BLOOD = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, BLOOD_MAX]));
const ID = 'r0123456789abcdef0123';
/** The minute of the own clock a newborn is made at; its first save comes a minute later. */
const BORN_AT = 600_000;
const FOUNDER = { id: ID, origin_id: null, lineage_id: null };
const HEIR = { id: ID, origin_id: null, lineage_id: 'line' };
/** The first save's law over a newborn's text, named as its row (firstSaveFor), an heir's with its realm parent. */
const firstOf = (text, row = FOUNDER) => {
  const save = JSON.parse(text);
  const heir = row === HEIR ? { career: save.career, careerIndex: save.careerIndex, stats: save.stats } : null;
  return firstSaveRefusal(firstSaveFor(text, ID), row, { heir });
};

/**
 * Stock class `i`'s newborn as creation makes one online, its first save's text: the roll with each pool spent
 * lowest-first (an heir's and the headless start's way), the blood on top for an heir, then finishChargen.
 */
function stockBorn(i, rng, { heir = false } = {}) {
  const career = JSON.parse(JSON.stringify(STOCK_CAREERS[i]));
  const { stats, bonusPool } = rollStats(career, rng);
  spendPoolLowest(stats, STAT_KEYS_ORDER, bonusPool);
  const { skills, groupPools } = rollSkills(career, rng);
  spendPoolLowest(skills, career.primarySkills, groupPools.primary);
  spendPoolLowest(skills, career.majorSkills, groupPools.major);
  spendPoolLowest(skills, career.minorSkills, groupPools.minor);
  const values = heir ? bornValues({ blood: BLOOD, hearth: {} }, { stats, skills }) : { stats, skills };
  const race = RACE_TEMPLATES[i % RACE_TEMPLATES.length];
  const result = {
    name: 'Newborn', gender: 'female', race: race.key, raceId: race.id, faceIndex: 0, careerIndex: i, career,
    stats: values.stats, skills: values.skills, isCustom: false, biographyEffects: [], reflexes: 2, backStory: [],
  };
  const entity = fresh();
  online(() => finishChargen(entity, result, STOCK, { rolls: rng }));
  entity.lastSkillCheckTime = BORN_AT; // online the wizard stamps the skill check on the character's own clock
  return JSON.stringify(snapshotPlayer(entity, { classicMinutes: BORN_AT + 1 }));
}

test('birth book: each book creation hands out online passes - the mod\'s by the skills, for a stock class and a custom one', () => {
  const mage = bornSave('mage');
  assert.deepEqual(mage.spells.filter((sp) => typeof sp === 'number'), [38, 1, 94, 2], 'by index: Alteration primary 38, Mysticism primary 1 and 94, Thaumaturgy major 2');
  assert.deepEqual(mage.spells.filter((sp) => typeof sp === 'object').map((sp) => sp.name), ['Arcane Arrow', 'Minor Shock', 'Gentle Fall', 'Knock', 'Knick-Knack', 'Candle', 'Salve Bruise']);
  assert.equal(birthBookRefusal(mage), null);
  const healer = bornSave('healer');
  assert.ok(healer.spells.includes(97), 'Restoration primary: Balyna\'s Balm');
  assert.ok(!healer.spells.some((sp) => sp?.index === -1000), 'online the class set and its touch are never handed out');
  assert.equal(birthBookRefusal(healer), null);
  const custom = bornSave('customSchool');
  assert.deepEqual(custom.spells.map((sp) => (typeof sp === 'number' ? sp : sp.name)), [2, 'Rise', 'Knock', 'Knick-Knack'], 'Thaumaturgy primary, Mysticism major');
  assert.equal(birthBookRefusal(custom), null);
  const none = bornSave('customNoSchool');
  assert.deepEqual(none.spells, [], 'a class with no school among its primary and major skills starts with no spells');
  assert.equal(birthBookRefusal(none), null);
});

test('birth book: fewer of creation\'s spells pass, in any order, and so do no book and a renamed copy of the mod\'s spell', () => {
  const save = bornSave('mage');
  assert.equal(birthBookRefusal({ ...save, spells: [...save.spells].reverse() }), null);
  assert.equal(birthBookRefusal({ ...save, spells: save.spells.slice(2, 5) }), null, 'a classic record the page did not load is left out');
  assert.equal(birthBookRefusal({ ...save, spells: [] }), null);
  const { spells, ...noBook } = save;
  assert.ok(spells.length > 0);
  assert.equal(birthBookRefusal(noBook), null, 'a save with no book holds none');
  const renamed = { ...whole(RRI_SPELLS.candle), name: 'Night Lamp', icon: 40, custom: true };
  assert.equal(birthBookRefusal({ ...save, spells: [renamed] }), null, 'a name and an icon are not what a spell does');
});

test('birth book: a spell past creation\'s is refused - another classic one, a second copy, a raised number, the mod\'s spell for another skill, a made one, the class set, the touch', () => {
  const mage = bornSave('mage');
  const refused = (spells, why) => assert.equal(birthBookRefusal({ ...mage, spells }), 'book', why);
  refused([...mage.spells, 97], 'Balyna\'s Balm comes with a Restoration primary, and the mage\'s is a major');
  refused([...mage.spells, 1], 'a second copy of a spell creation hands out once');
  refused([...mage.spells, whole(RRI_SPELLS.arcaneArrow)], 'a second copy of the mod\'s spell');
  const raised = whole(RRI_SPELLS.arcaneArrow);
  raised.effects[0].magnitudeBaseHigh += 100;
  refused([raised], 'the mod\'s spell with a number raised');
  refused([{ ...whole(RRI_SPELLS.arcaneArrow), rangeType: 4 }], 'the mod\'s spell at another range');
  refused([whole(RRI_SPELLS.rise)], 'Rise comes with a Thaumaturgy primary');
  refused([{ ...whole(RRI_SPELLS.minorShock), index: -1, custom: true, rri: undefined }], 'a made spell, though it does what Minor Shock does');
  refused([{ ...STOCK.get(1), custom: true }], 'a classic spell is saved by its index, so one written whole is none creation made');
  refused([8, 37], 'the class set the mage starts with offline');
  refused(['1'], 'an index as text');
  refused([null]);
  assert.equal(birthBookRefusal({ ...mage, spells: {} }), 'book', 'a book that is no list');
  const healer = bornSave('healer');
  const touch = whole(healOtherSpell(STOCK));
  assert.equal(birthBookRefusal({ ...healer, spells: [...healer.spells, touch] }), 'book', 'online a healer is born without the touch');
  assert.equal(birthBookRefusal({ ...mage, career: { primarySkills: 'x', majorSkills: null }, spells: [1] }), 'book', 'a career with no skill lists hands out nothing');
});

test('birth book: a copy of the mod\'s spell holds the record\'s own fields and no other - no curse\'s tag, price or mark - and a name and an icon a book may hold', () => {
  const mage = bornSave('mage');
  const at = mage.spells.findIndex((sp) => sp?.rri);
  const copy = (over) => ({ ...mage, spells: mage.spells.map((sp, i) => (i === at ? { ...sp, ...over } : sp)) });
  assert.equal(birthBookRefusal(copy({ tag: 'vampire' })), 'book', 'a curse\'s tag, which a boot would read as a curse');
  const wrong = [
    { tag: 'lycanthrope' }, { pvpKitCost: 1 }, { minimumCastingCost: true }, { junk: 'x' }, { custom: 1 }, { noIcon: 'yes' },
    { name: 'n'.repeat(SPELL_RENAME_MAX + 1) }, { name: { x: 1 } }, { name: '' }, { name: 'a\u0007b' }, { icon: 69 }, { icon: -1 }, { icon: '3' },
  ];
  for (const over of wrong) assert.equal(birthBookRefusal(copy(over)), 'book', JSON.stringify(over).slice(0, 60));
  const effects = structuredClone(mage.spells[at].effects);
  effects[0].junk = 1;
  assert.equal(birthBookRefusal(copy({ effects })), 'book', 'a field of its own in an effect');
  for (const over of [{ custom: true }, { custom: false, noIcon: true }, { noIcon: false }, { name: 'n'.repeat(SPELL_RENAME_MAX), icon: 0 }])
    assert.equal(birthBookRefusal(copy(over)), null, JSON.stringify(over).slice(0, 60));
});

test('birth book: online the starting book is the mod\'s whatever the player\'s switches say, and offline it is their choice', () => {
  try {
    setModSetting('roleplay-realism-items', 'skillBasedStartingSpells', false);
    assert.equal(rriModule('skillBasedStartingSpells'), false, 'offline the switch is the player\'s');
    assert.equal(online(() => rriModule('skillBasedStartingSpells')), true, 'online the mod is the room\'s whole, at its shipped default');
    setModSetting('roleplay-realism-items', 'Enabled', false);
    assert.equal(online(() => rriModule('skillBasedStartingSpells')), true, 'and so is the mod being on');
    _resetModSettings();
    const save = bornSave('mage');
    assert.equal(birthBookRefusal(save), null);
  } finally {
    _resetModSettings();
  }
});

test('birth book: the first save\'s law takes each stock class\'s newborn whole as creation makes it online - a founder, an heir, and the headless start\'s book', () => {
  const rng = familyRng(21);
  let books = 0;
  for (let i = 0; i < STOCK_CAREERS.length; i++) {
    const name = STOCK_CAREERS[i].name;
    const text = stockBorn(i, rng);
    assert.equal(firstOf(text), null, name);
    if (JSON.parse(text).spells.length) books++;
    assert.equal(firstOf(stockBorn(i, rng, { heir: true }), HEIR), null, `${name}, an heir`);
    // the ?class= start hands a stock class its book through the same assigner (chargenSession.js applyHeadlessChargen)
    const headless = Object.assign(fresh(), { career: STOCK_CAREERS[i] });
    headless.spells = online(() => assignStartingSpells(i, STOCK, STOCK_CAREERS[i]));
    assert.equal(birthBookRefusal(JSON.parse(JSON.stringify(snapshotPlayer(headless, {})))), null, `${name}, headless`);
  }
  assert.equal(books, 7, 'the seven classes with a school among their six start with a book');
});

test('birth book: the first save\'s law asks it - a newborn holding a spell past creation\'s is refused, a founder and an heir alike', () => {
  const rng = familyRng(22);
  const mage = JSON.parse(stockBorn(0, rng));
  assert.ok(!mage.spells.includes(97), 'the mage\'s Restoration is a major skill, so no Balyna\'s Balm');
  assert.deepEqual(firstOf(JSON.stringify({ ...mage, spells: [...mage.spells, 97] })), { error: 'realm-birth' });
  assert.equal(firstOf(JSON.stringify({ ...mage, spells: mage.spells.slice(2) })), null, 'fewer pass');
  const heir = JSON.parse(stockBorn(0, rng, { heir: true }));
  assert.equal(firstOf(JSON.stringify(heir), HEIR), null, 'the heir as born');
  assert.deepEqual(firstOf(JSON.stringify({ ...heir, spells: [...heir.spells, 97] }), HEIR), { error: 'realm-birth' });
  assert.deepEqual(firstOf(JSON.stringify({ ...mage, spells: [...mage.spells, mage.spells[0]] })), { error: 'realm-birth' }, 'a second copy');
});

test('birth book: a leaf the account service bundles - the mod\'s spells and its spellbook by skill, the kits\' own exports', () => {
  assert.equal(kits.RRI_SPELLS, leaf.RRI_SPELLS);
  assert.equal(kits.RRI_SPELL_INDEX_BASE, leaf.RRI_SPELL_INDEX_BASE);
  assert.equal(kits.assignSkillSpells, leaf.assignSkillSpells);
  assert.equal(kits.assignSkillSpellbook, leaf.assignSkillSpellbook);
  const account = graph('server-account/src/index.js');
  const law = graph('src/net/realm/birthBook.js');
  assert.deepEqual(law.slice(0, 2), ['src/net/realm/birthBook.js', 'src/systems/roleplayRealismItems/rriSpells.js']);
  assert.deepEqual(law.filter((f) => !account.includes(f)), [], 'the account service bundles the law and all it reads');
});
