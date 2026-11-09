// A newborn's spellbook at its first save (src/net/realm/birthBook.js): online, creation hands each career the book
// Roleplay & Realism: Items gives its skills, a stock class and a custom one alike. That book passes, fewer of its
// spells pass, and any spell past it is refused, judged from the save alone with no game files.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { birthBookRefusal } from '../../src/net/realm/birthBook.js';
import * as leaf from '../../src/systems/roleplayRealismItems/rriSpells.js';
import * as kits from '../../src/systems/roleplayRealismItems/rriKits.js';
import { installRoleplayRealismModules } from '../../src/systems/roleplayRealismItems/rriInstall.js';
import { rriModule } from '../../src/systems/roleplayRealismItems/rriItems.js';
import { setModSetting, _resetModSettings } from '../../src/systems/modSettings.js';
import { finishChargen } from '../../src/systems/chargenSession.js';
import { HEALER_CAREER_INDEX, healOtherSpell } from '../../src/systems/chargen.js';
import { SKILLS, SKILL_COUNT } from '../../src/systems/skills.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { graph } from '../importGraph.mjs';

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

test('birth book: a leaf the account service can bundle - the mod\'s spells and its spellbook by skill, the kits\' own exports', () => {
  assert.equal(kits.RRI_SPELLS, leaf.RRI_SPELLS);
  assert.equal(kits.RRI_SPELL_INDEX_BASE, leaf.RRI_SPELL_INDEX_BASE);
  assert.equal(kits.assignSkillSpells, leaf.assignSkillSpells);
  assert.equal(kits.assignSkillSpellbook, leaf.assignSkillSpellbook);
  const account = graph('server-account/src/index.js');
  const added = graph('src/net/realm/birthBook.js').filter((f) => !account.includes(f));
  assert.ok(added.every((f) => ['src/net/realm/birthBook.js', 'src/systems/roleplayRealismItems/rriSpells.js'].includes(f)), added.join(', '));
});
